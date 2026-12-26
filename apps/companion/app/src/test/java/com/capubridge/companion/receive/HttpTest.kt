package com.capubridge.companion.receive

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test

class HttpTest {
    private fun input(text: String) = text.replace("\n", "\r\n").byteInputStream()

    @Test
    fun `reads two requests that follow each other`() {
        val input = input("POST /a?x=1%202&y= HTTP/1.1\nContent-Length: 3\n\nabcGET /b HTTP/1.1\n\n")
        val first = Http.read(input)!!
        assertEquals("POST", first.method)
        assertEquals("/a", first.path)
        assertEquals(mapOf("x" to "1 2", "y" to ""), first.query)
        assertEquals("abc", first.body.text(10))
        assertEquals("/b", Http.read(input)!!.path)
        assertNull(Http.read(input))
    }

    @Test
    fun `refuses what it cannot follow`() {
        val refused =
            listOf(
                "hello\n\n",
                "POST /a HTTP/1.1\nContent-Length: -1\n\n",
                "POST /a HTTP/1.1\nTransfer-Encoding: chunked\n\n",
                "GET /a?x=%zz HTTP/1.1\n\n",
                "GET /" + "a".repeat(20_000),
            )
        for (request in refused) {
            assertThrows(BadRequestException::class.java) { Http.read(input(request)) }
        }
    }

    @Test
    fun `does not read a body larger than it may be`() {
        val request = Http.read(input("POST /a HTTP/1.1\nContent-Length: 11\n\n"))!!
        assertThrows(BadRequestException::class.java) { request.body.text(10) }
    }
}
