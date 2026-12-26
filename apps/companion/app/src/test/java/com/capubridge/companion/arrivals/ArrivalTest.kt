package com.capubridge.companion.arrivals

import org.junit.Assert.assertEquals
import org.junit.Test

class ArrivalTest {
    @Test
    fun `joins an earlier arrival, newest first and without repeats`() {
        val earlier = Arrival("Desk", listOf("a", "b"), listOf("Trip"), more = 1)
        val next = Arrival("Desk", listOf("c", "a"))
        val both = next.over(earlier)
        assertEquals(Arrival("Desk", listOf("c", "a", "b"), listOf("Trip"), more = 1), both)
        assertEquals(5, both.count)
    }

    @Test
    fun `lists only so many and counts the rest`() {
        val many = Arrival("Desk", List(50) { "new $it" })
        val both = many.over(Arrival("Desk", List(20) { "old $it" }, listOf("Trip")))
        assertEquals(50, both.files.size + both.folders.size)
        assertEquals(71, both.count)
    }

    @Test
    fun `a text stands on its own`() {
        val text = Arrival("Desk", text = "hi")
        assertEquals(text, text.over(Arrival("Desk", listOf("a"))))
    }
}
