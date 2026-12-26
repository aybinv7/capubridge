package com.capubridge.companion.network

import java.io.IOException
import java.net.DatagramPacket
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.MulticastSocket
import java.net.NetworkInterface
import java.net.SocketTimeoutException

/** Looks for computers on the local network. */
fun interface ComputerSearch {
    /**
     * Asks again and again until [keepLooking] says stop, and reports every answer. [lastSeenAt]
     * are asked directly, which also works on networks that do not pass group messages on.
     */
    @Throws(IOException::class)
    fun run(lastSeenAt: List<InetAddress>, keepLooking: () -> Boolean, onFound: (Computer) -> Unit)
}

/**
 * Asks over UDP who is there. Computers answer straight to this socket, so the phone needs no
 * open port and no permission to receive group messages.
 */
class ComputerFinder(
    private val phone: ThisPhone,
    private val port: Int = Wire.STANDARD_PORT,
    private val interfaces: () -> List<NetworkInterface>,
) : ComputerSearch {

    override fun run(
        lastSeenAt: List<InetAddress>,
        keepLooking: () -> Boolean,
        onFound: (Computer) -> Unit,
    ) {
        val question = Wire.question(phone)
        MulticastSocket(0).use { socket ->
            socket.broadcast = true
            socket.soTimeout = LISTEN_MS
            val buffer = DatagramPacket(ByteArray(MAX_ANSWER_BYTES), MAX_ANSWER_BYTES)
            var round = 0
            var nextQuestion = System.nanoTime()
            while (keepLooking()) {
                if (System.nanoTime() - nextQuestion >= 0) {
                    ask(socket, question, lastSeenAt)
                    nextQuestion = System.nanoTime() + pauseAfter(round) * NANOS_PER_MS
                    round += 1
                }
                receive(socket, buffer)?.let(onFound)
            }
        }
    }

    private fun ask(socket: MulticastSocket, question: ByteArray, lastSeenAt: List<InetAddress>) {
        for (network in interfaces()) {
            attempt { socket.networkInterface = network }
            attempt { send(socket, question, GROUP) }
            network.interfaceAddresses.mapNotNull { it.broadcast }.forEach { everyone ->
                attempt { send(socket, question, everyone) }
            }
        }
        for (address in lastSeenAt) attempt { send(socket, question, address) }
    }

    private fun send(socket: MulticastSocket, question: ByteArray, to: InetAddress) =
        socket.send(DatagramPacket(question, question.size, InetSocketAddress(to, port)))

    private fun receive(socket: MulticastSocket, buffer: DatagramPacket): Computer? {
        buffer.length = MAX_ANSWER_BYTES
        try {
            socket.receive(buffer)
        } catch (_: SocketTimeoutException) {
            return null
        }
        if (!isLocal(buffer.address)) return null
        return Wire.readAnswer(String(buffer.data, 0, buffer.length), buffer.address)
    }

    /** One network that refuses a question must not keep the others from being asked. */
    private inline fun attempt(send: () -> Unit) {
        try {
            send()
        } catch (_: IOException) {
            return
        }
    }

    private fun pauseAfter(round: Int): Long = PAUSES_MS.getOrElse(round) { PAUSES_MS.last() }

    private companion object {
        val GROUP: InetAddress = InetAddress.getByAddress(byteArrayOf(224.toByte(), 0, 0, 167.toByte()))
        val PAUSES_MS = listOf(250L, 500L, 1000L, 2000L)
        const val LISTEN_MS = 100
        const val MAX_ANSWER_BYTES = 16 * 1024
        const val NANOS_PER_MS = 1_000_000L
    }
}
