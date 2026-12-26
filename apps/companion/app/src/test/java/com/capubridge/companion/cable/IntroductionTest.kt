package com.capubridge.companion.cable

import java.net.InetAddress
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class IntroductionTest {
    private val home = LocalRange(InetAddress.getByName("192.168.1.77"), 24)

    private fun introduction(vararg addresses: String) =
        JSONObject()
            .put("alias", "Ay's desk")
            .put("deviceModel", "Capubridge")
            .put("fingerprint", "AB".repeat(32))
            .put("port", 53317)
            .put("addresses", JSONArray(addresses))
            .toString()

    private fun addressIn(json: String) =
        Introduction.read(json, listOf(home))?.address?.hostAddress

    @Test
    fun `takes the address on the phone's own network`() {
        val read = Introduction.read(introduction("10.8.0.2", "192.168.1.20"), listOf(home))
        assertEquals("192.168.1.20", read?.address?.hostAddress)
        assertEquals("Ay's desk", read?.name)
        assertEquals(53317, read?.port)
    }

    @Test
    fun `takes the first address when none is on that network`() {
        assertEquals("10.8.0.2", addressIn(introduction("10.8.0.2", "192.168.7.20")))
    }

    @Test
    fun `takes nothing that is not an address of a local network`() {
        assertNull(addressIn(introduction("example.com", "8.8.8.8", "300.1.1.1")))
        assertNull(addressIn(introduction()))
        assertNull(addressIn("not json"))
    }
}
