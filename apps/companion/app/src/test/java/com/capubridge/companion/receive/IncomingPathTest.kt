package com.capubridge.companion.receive

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class IncomingPathTest {
    private fun path(wish: String) = IncomingPath.of(wish).run { (folders + name).joinToString("/") }

    @Test
    fun `keeps folders and ordinary names`() {
        assertEquals("Trip/day 1/été.jpg", path("Trip/day 1/été.jpg"))
        assertEquals("Trip/a.jpg", path("Trip\\a.jpg"))
    }

    @Test
    fun `never leaves the inbox and never hides a file`() {
        assertEquals("etc/passwd", path("../../etc/passwd"))
        assertEquals("a", path("/./a"))
        assertEquals("_.nomedia", path(".nomedia"))
        assertEquals("a_b_", path("a:b?"))
        assertEquals("file", path("../"))
    }

    @Test
    fun `shortens long names without losing the ending or half a letter`() {
        val name = IncomingPath.of("😀".repeat(100) + ".jpeg").name
        assertTrue(name.encodeToByteArray().size <= 200)
        assertTrue(name.endsWith("😀.jpeg"))
    }
}
