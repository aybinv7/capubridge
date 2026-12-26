package com.capubridge.companion.receive

import com.capubridge.companion.network.AllowedComputers
import com.capubridge.companion.network.DeviceIdentity
import com.capubridge.companion.network.ThisPhone
import com.capubridge.companion.network.Wire
import com.capubridge.companion.network.allowedSockets
import com.capubridge.companion.network.fingerprintOf
import com.capubridge.companion.network.isLocal
import java.io.BufferedInputStream
import java.io.Closeable
import java.io.IOException
import java.net.BindException
import java.net.InetSocketAddress
import java.security.cert.X509Certificate
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Semaphore
import java.util.concurrent.atomic.AtomicBoolean
import java.util.logging.Level
import java.util.logging.Logger
import javax.net.ssl.SSLSocket
import kotlin.concurrent.thread

/** Waits for allowed computers and lets each talk on a thread of its own. */
class ReceivingServer(
    identity: DeviceIdentity,
    private val phone: ThisPhone,
    private val allowed: AllowedComputers,
    private val inbox: Inbox,
    private val desk: ReceivingDesk,
    preferredPort: Int = Wire.STANDARD_PORT,
) : Closeable {
    private val listening =
        allowedSockets(identity) { allowed.find(it) != null }
            .apply {
                reuseAddress = true
                try {
                    bind(InetSocketAddress(preferredPort))
                } catch (_: BindException) {
                    bind(InetSocketAddress(0))
                }
            }
    private val open: MutableSet<SSLSocket> = ConcurrentHashMap.newKeySet()
    private val slots = Semaphore(MAX_CONNECTIONS)
    private val busy = AtomicBoolean()

    @Volatile private var closed = false

    /** The usual port, or another one while an app such as LocalSend holds it. */
    val port: Int = listening.localPort

    fun start() {
        thread(name = "receiving", isDaemon = true, block = ::accept)
    }

    /** Hangs up on everyone, for example because a computer is no longer allowed. */
    fun hangUp() {
        open.forEach(::closeQuietly)
    }

    override fun close() {
        closed = true
        closeQuietly(listening)
        hangUp()
    }

    private fun accept() {
        while (!closed) {
            val socket =
                try {
                    listening.accept() as SSLSocket
                } catch (cause: IOException) {
                    if (!closed) log.log(Level.WARNING, "a connection was lost at the door", cause)
                    if (listening.isClosed) return
                    continue
                }
            if (!isLocal(socket.inetAddress) || !slots.tryAcquire()) {
                closeQuietly(socket)
                continue
            }
            open += socket
            thread(name = "computer", isDaemon = true) {
                try {
                    socket.use(::talk)
                } catch (cause: IOException) {
                    if (!closed) log.log(Level.INFO, "a computer hung up: ${cause.message}")
                } catch (cause: RuntimeException) {
                    log.log(Level.SEVERE, "a conversation broke", cause)
                } finally {
                    open -= socket
                    slots.release()
                }
            }
        }
    }

    private fun talk(socket: SSLSocket) {
        socket.tcpNoDelay = true
        socket.soTimeout = HANDSHAKE_MS
        socket.startHandshake()
        val certificate = socket.session.peerCertificates.first() as X509Certificate
        val computer = allowed.find(fingerprintOf(certificate)) ?: return
        socket.soTimeout = SILENCE_MS
        val input = BufferedInputStream(socket.inputStream, INPUT_BYTES)
        val output = socket.outputStream
        Conversation(computer, phone, inbox, desk, busy).use { conversation ->
            try {
                while (true) {
                    val request = Http.read(input) ?: return
                    val reply = conversation.answer(request)
                    val last = request.body.left > 0
                    Http.write(output, reply, last)
                    if (last) return
                }
            } catch (_: BadRequestException) {
                Http.write(output, Reply(400), last = true)
            }
        }
    }

    private fun closeQuietly(socket: Closeable) {
        try {
            socket.close()
        } catch (_: IOException) {
            return
        }
    }

    private companion object {
        const val MAX_CONNECTIONS = 6
        const val HANDSHAKE_MS = 10_000
        const val SILENCE_MS = 45_000
        const val INPUT_BYTES = 64 * 1024
        val log: Logger = Logger.getLogger("Capubridge")
    }
}
