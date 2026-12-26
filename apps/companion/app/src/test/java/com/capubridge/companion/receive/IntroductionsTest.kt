package com.capubridge.companion.receive

import com.capubridge.companion.network.Computer
import com.capubridge.companion.network.ComputerSearch
import java.net.InetAddress
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class IntroductionsTest {
    private val here = InetAddress.getLoopbackAddress()
    private val desk = Computer("Desk", here, 1, "A")
    private val visited = LinkedBlockingQueue<Computer>()

    private fun introductions(allowed: MemoryAllowedComputers, vararg around: Computer) =
        Introductions(
            search = ComputerSearch { _, keepLooking, onFound ->
                for (computer in around) if (keepLooking()) onFound(computer)
                while (keepLooking()) Thread.sleep(5)
            },
            allowed = allowed,
            introduce = { visited.add(it) },
            patienceMs = 150,
        )

    @Test(timeout = 10_000)
    fun `tells allowed computers only, and remembers where they are now`() {
        val allowed = MemoryAllowedComputers(desk)
        val moved = desk.copy(port = 2)
        introductions(allowed, desk.copy(name = "Other", fingerprint = "B"), moved).use {
            it.soon()
            assertEquals(moved, visited.poll(5, TimeUnit.SECONDS))
            assertNull(visited.poll(200, TimeUnit.MILLISECONDS))
        }
        assertEquals(listOf(moved), allowed.all())
    }

    @Test(timeout = 10_000)
    fun `stays quiet while the last time is recent, and tries again after a miss`() {
        introductions(MemoryAllowedComputers(desk), desk).use {
            it.ifStale()
            assertEquals(desk, visited.poll(5, TimeUnit.SECONDS))
            Thread.sleep(100)
            it.ifStale()
            assertNull(visited.poll(300, TimeUnit.MILLISECONDS))
        }
        introductions(MemoryAllowedComputers(desk, desk.copy(fingerprint = "C")), desk).use {
            it.ifStale()
            assertEquals(desk, visited.poll(5, TimeUnit.SECONDS))
            Thread.sleep(400)
            it.ifStale()
            assertEquals(desk, visited.poll(5, TimeUnit.SECONDS))
        }
    }
}
