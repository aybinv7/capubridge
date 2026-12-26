package com.capubridge.companion.network

import java.net.InetAddress
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test

class WireTest {
    private val here = InetAddress.getByAddress(byteArrayOf(192.toByte(), 168.toByte(), 1, 20))
    private val phone = ThisPhone("Test phone", "Pixel", "AB".repeat(32))

    private fun answer(change: JSONObject.() -> Unit = {}) =
        JSONObject()
            .put("alias", "Desk")
            .put("deviceModel", "Capubridge")
            .put("fingerprint", "0f".repeat(32))
            .put("port", 53318)
            .put("announce", false)
            .apply(change)
            .toString()

    @Test
    fun `reads a computer's answer`() {
        val expected = Computer("Desk", here, 53318, "0F".repeat(32))
        assertEquals(expected, Wire.readAnswer(answer(), here))
    }

    @Test
    fun `ignores everything that is not a usable answer`() {
        val others =
            listOf(
                "not json",
                answer { put("announce", true) },
                answer { put("deviceModel", "Another app") },
                answer { put("fingerprint", "short") },
                answer { put("port", 0) },
                answer { put("alias", "\n ") },
            )
        for (other in others) assertNull(other, Wire.readAnswer(other, here))
    }

    @Test
    fun `offers a text whole and a file without a preview`() {
        val items =
            listOf(
                OfferedItem("0", "text.txt", 2, "text/plain", preview = "hi"),
                OfferedItem("1", "notes.txt", 9, "text/plain"),
            )
        val offer = JSONObject(Wire.offer(phone, items).decodeToString())
        assertEquals("Pixel", offer.getJSONObject("info").getString("deviceModel"))
        val files = offer.getJSONObject("files")
        assertEquals("hi", files.getJSONObject("0").getString("preview"))
        assertFalse(files.getJSONObject("1").has("preview"))
    }

    @Test
    fun `an acceptance without a session is not one`() {
        val accepted = Wire.readAccepted("""{"sessionId":"s","files":{"0":"token"}}""")
        assertEquals(Answer.Accepted("s", mapOf("0" to "token")), accepted)
        assertNull(Wire.readAccepted("""{"files":{}}"""))
        assertNull(Wire.readAccepted(""))
    }
}
