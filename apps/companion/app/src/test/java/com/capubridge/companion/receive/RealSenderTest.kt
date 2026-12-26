package com.capubridge.companion.receive

import com.capubridge.companion.arrivals.Arrival
import com.capubridge.companion.network.Computer
import com.capubridge.companion.network.ThisPhone
import com.capubridge.companion.network.testIdentity
import java.io.File
import java.net.InetAddress
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/**
 * Receives from Capubridge's own sender. Runs only when `CAPUBRIDGE_VISIT` names a folder, where
 * the `visit` Rust test introduces itself; see the README.
 */
class RealSenderTest {
    @get:Rule val folder = TemporaryFolder()

    private fun File.waitFor(): File {
        repeat(600) {
            if (exists() && length() > 0) return this
            Thread.sleep(100)
        }
        error("$name did not appear")
    }

    @Test(timeout = 120_000)
    fun `receives from the real sender`() {
        val meeting = System.getenv("CAPUBRIDGE_VISIT")?.let(::File)
        assumeTrue("nobody visits", meeting?.isDirectory == true)
        val fingerprint = File(meeting, "computer").waitFor().readText()
        val here = InetAddress.getLoopbackAddress()
        val identity = testIdentity(folder.root)
        val inbox = FolderInbox(folder.newFolder("Download"))
        val desk = NotedDesk()
        val allowed = MemoryAllowedComputers(Computer("Desk", here, 1, fingerprint))
        val phone = ThisPhone("Test phone", "Pixel", identity.fingerprint)
        ReceivingServer(identity, phone, allowed, inbox, desk, preferredPort = 0).use { server ->
            server.start()
            val invitation = File(meeting, "phone.new")
            invitation.writeText("""{"port":${server.port},"fingerprint":"${identity.fingerprint}"}""")
            assertTrue(invitation.renameTo(File(meeting, "phone")))

            assertEquals("Salut ✓ https://example.com", desk.next()?.text)
            assertEquals(Arrival("Desk", listOf("large & 100%.bin"), listOf("Trip")), desk.next())
            val read = { path: String -> File(folder.root, "Download/$path").readBytes() }
            assertEquals("مرحبا", read("Trip/صور/رحلة.txt").decodeToString())
            assertEquals(0, read("Trip/empty.txt").size)
            val large = read("large & 100%.bin")
            assertEquals(40_000_000, large.size)
            assertTrue(large.indices.all { large[it] == (it % 251).toByte() })
            assertNull(desk.next())
            assertEquals(3, inbox.paths().size)
        }
    }
}
