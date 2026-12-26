package com.capubridge.companion.receive

import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.net.URLDecoder

/** The computer sent something that is not a request this phone understands. */
internal class BadRequestException(reason: String) : IOException(reason)

internal class HttpRequest(
    val method: String,
    val path: String,
    val query: Map<String, String>,
    val body: RequestBody,
)

/** Exactly the bytes that belong to one request, so the next one can follow on the same line. */
internal class RequestBody(private val source: InputStream, val length: Long) : InputStream() {
    var left = length
        private set

    override fun read(): Int {
        val single = ByteArray(1)
        return if (read(single, 0, 1) < 0) -1 else single[0].toInt() and 0xFF
    }

    override fun read(buffer: ByteArray, offset: Int, length: Int): Int {
        if (left == 0L) return -1
        val count = source.read(buffer, offset, minOf(left, length.toLong()).toInt())
        if (count < 0) throw IOException("the computer stopped in the middle")
        left -= count
        return count
    }

    /** Reads on without keeping anything, so that the next request can still follow. */
    fun skipRest() {
        val buffer = ByteArray(64 * 1024)
        while (left > 0) read(buffer, 0, buffer.size)
    }

    fun text(limit: Int): String {
        if (length > limit) throw BadRequestException("the request is too large")
        return readBytes().decodeToString()
    }
}

internal class Reply(val status: Int, val json: String? = null)

/** The small part of HTTP/1.1 that Capubridge uses to send. */
internal object Http {
    private const val MAX_HEAD_BYTES = 16 * 1024
    private val REASONS =
        mapOf(
            200 to "OK",
            204 to "No Content",
            400 to "Bad Request",
            403 to "Forbidden",
            404 to "Not Found",
            409 to "Conflict",
            500 to "Internal Server Error",
            507 to "Insufficient Storage",
        )

    /** The next request, or `null` once the computer hung up. */
    fun read(input: InputStream): HttpRequest? {
        val head = readHead(input) ?: return null
        val lines = head.split("\r\n")
        val (method, target) =
            lines.first().split(' ').takeIf { it.size == 3 }
                ?: throw BadRequestException("the first line made no sense")
        val headers =
            lines.drop(1).associate {
                it.substringBefore(':').trim().lowercase() to it.substringAfter(':', "").trim()
            }
        if ("transfer-encoding" in headers) throw BadRequestException("the length is unknown")
        val length = headers["content-length"]?.let(::lengthOf) ?: 0L
        return HttpRequest(
            method,
            target.substringBefore('?'),
            queryOf(target.substringAfter('?', "")),
            RequestBody(input, length),
        )
    }

    fun write(output: OutputStream, reply: Reply, last: Boolean) {
        val body = reply.json?.encodeToByteArray() ?: ByteArray(0)
        val head = StringBuilder("HTTP/1.1 ${reply.status} ${REASONS[reply.status].orEmpty()}\r\n")
        if (reply.status != 204) head.append("Content-Length: ${body.size}\r\n")
        if (reply.json != null) head.append("Content-Type: application/json\r\n")
        if (last) head.append("Connection: close\r\n")
        output.write(head.append("\r\n").toString().encodeToByteArray() + body)
        output.flush()
    }

    private fun readHead(input: InputStream): String? {
        val head = StringBuilder()
        while (true) {
            val next = input.read()
            if (next < 0) {
                if (head.isEmpty()) return null
                throw IOException("the computer stopped in the middle")
            }
            head.append(next.toChar())
            if (head.endsWith("\r\n\r\n")) return head.dropLast(4).toString()
            if (head.length > MAX_HEAD_BYTES) throw BadRequestException("the head is too long")
        }
    }

    private fun lengthOf(value: String): Long =
        value.toLongOrNull()?.takeIf { it >= 0 } ?: throw BadRequestException("a strange length")

    private fun queryOf(query: String): Map<String, String> =
        query.split('&').filter(String::isNotEmpty).associate {
            decode(it.substringBefore('=')) to decode(it.substringAfter('=', ""))
        }

    private fun decode(value: String): String =
        try {
            URLDecoder.decode(value, "UTF-8")
        } catch (_: IllegalArgumentException) {
            throw BadRequestException("a strange address")
        }
}
