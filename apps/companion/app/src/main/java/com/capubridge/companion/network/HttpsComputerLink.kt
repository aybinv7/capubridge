package com.capubridge.companion.network

import java.io.IOException
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder
import javax.net.ssl.HttpsURLConnection
import kotlin.concurrent.thread

class LinkTiming(
    val connectMs: Int = 6_000,
    /** Longer than the two minutes the computer gives its person to answer. */
    val answerMs: Int = 130_000,
    val replyMs: Int = 30_000,
    val stallMs: Long = 30_000,
)

/** Talks to one computer over HTTPS. */
class HttpsComputerLink(
    identity: DeviceIdentity,
    private val phone: ThisPhone,
    private val computer: Computer,
    private val timing: LinkTiming = LinkTiming(),
) : ComputerLink {
    private val sockets = pinnedSockets(identity, computer.fingerprint)
    private val stallGuard = StallGuard(timing.stallMs) { connection?.disconnect() }

    @Volatile private var connection: HttpsURLConnection? = null
    @Volatile private var hungUp = false

    override fun offer(items: List<OfferedItem>): Answer {
        val body = Wire.offer(phone, items)
        return post(Wire.PREPARE_PATH, body.size.toLong(), timing.answerMs) { request ->
            request.setRequestProperty("Content-Type", "application/json")
            request.outputStream.use { it.write(body) }
            when (val status = request.responseCode) {
                HttpURLConnection.HTTP_OK ->
                    Wire.readAccepted(request.inputStream.use { it.readBytes().decodeToString() })
                        ?: throw IOException("the computer's answer made no sense")
                HttpURLConnection.HTTP_NO_CONTENT -> Answer.Delivered
                HttpURLConnection.HTTP_FORBIDDEN -> Answer.Declined
                HttpURLConnection.HTTP_CONFLICT -> Answer.Busy
                else -> Answer.Refused(status)
            }
        }
    }

    override fun upload(
        accepted: Answer.Accepted,
        item: OfferedItem,
        content: InputStream,
        onSent: (Int) -> Unit,
    ): Boolean {
        val token = accepted.tokens[item.id] ?: return false
        val query =
            "?sessionId=${encode(accepted.session)}&fileId=${encode(item.id)}&token=${encode(token)}"
        return post(Wire.UPLOAD_PATH + query, item.size, timing.replyMs) { request ->
            request.setRequestProperty("Content-Type", "application/octet-stream")
            stallGuard.begin()
            try {
                send(content, item.size, request, onSent)
            } finally {
                stallGuard.end()
            }
            request.responseCode == HttpURLConnection.HTTP_OK
        }
    }

    private fun send(
        content: InputStream,
        size: Long,
        request: HttpsURLConnection,
        onSent: (Int) -> Unit,
    ) {
        val buffer = ByteArray(CHUNK_BYTES)
        val output = request.outputStream
        var left = size
        while (left > 0) {
            val length = read(content, buffer, minOf(left, buffer.size.toLong()).toInt())
            if (length < 0) throw UnreadableFileException()
            output.write(buffer, 0, length)
            left -= length
            stallGuard.moved()
            onSent(length)
        }
        if (read(content, buffer, 1) >= 0) throw UnreadableFileException()
        output.close()
    }

    private fun read(content: InputStream, buffer: ByteArray, length: Int): Int =
        try {
            content.read(buffer, 0, length)
        } catch (cause: IOException) {
            throw UnreadableFileException(cause)
        }

    /** Tells the computer whether, and at which port, it may send to this phone. */
    fun introduce(): Boolean {
        val body = Wire.describe(phone).toString().encodeToByteArray()
        return post(Wire.REGISTER_PATH, body.size.toLong(), timing.connectMs) { request ->
            request.setRequestProperty("Content-Type", "application/json")
            request.outputStream.use { it.write(body) }
            request.responseCode == HttpURLConnection.HTTP_OK
        }
    }

    override fun finishEarly(session: String) {
        hungUp = false
        try {
            post("${Wire.CANCEL_PATH}?sessionId=${encode(session)}", 0, timing.connectMs) {
                it.outputStream.close()
                it.responseCode
            }
        } catch (_: IOException) {
            return
        }
    }

    override fun hangUp() {
        hungUp = true
        thread(name = "hang-up", isDaemon = true) { connection?.disconnect() }
    }

    override fun close() {
        stallGuard.close()
        connection?.disconnect()
    }

    private inline fun <T> post(
        path: String,
        length: Long,
        replyMs: Int,
        talk: (HttpsURLConnection) -> T,
    ): T {
        val url = URL("https", computer.address.hostAddress, computer.port, path)
        val request = url.openConnection() as HttpsURLConnection
        request.sslSocketFactory = sockets
        request.setHostnameVerifier { _, _ -> true }
        request.requestMethod = "POST"
        request.doOutput = true
        request.instanceFollowRedirects = false
        request.useCaches = false
        request.connectTimeout = timing.connectMs
        request.readTimeout = replyMs
        request.setFixedLengthStreamingMode(length)
        connection = request
        var finished = false
        try {
            if (hungUp) throw IOException("hung up")
            return talk(request).also { finished = true }
        } finally {
            if (!finished) request.disconnect()
        }
    }

    private fun encode(value: String): String = URLEncoder.encode(value, "UTF-8")

    private companion object {
        const val CHUNK_BYTES = 128 * 1024
    }
}
