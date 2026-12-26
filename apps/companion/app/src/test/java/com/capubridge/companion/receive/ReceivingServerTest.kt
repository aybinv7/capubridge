package com.capubridge.companion.receive

import com.capubridge.companion.arrivals.Arrival
import com.capubridge.companion.network.Answer
import com.capubridge.companion.network.Computer
import com.capubridge.companion.network.DeviceIdentity
import com.capubridge.companion.network.HttpsComputerLink
import com.capubridge.companion.network.OfferedItem
import com.capubridge.companion.network.ThisPhone
import com.capubridge.companion.network.testIdentity
import java.io.ByteArrayInputStream
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.net.InetAddress
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.ClassRule
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The computer is played by the class the phone sends with: both sides speak the same words. */
class ReceivingServerTest {
    @get:Rule val folder = TemporaryFolder()

    private val here = InetAddress.getLoopbackAddress()
    private val desk = NotedDesk()
    private val allowed = MemoryAllowedComputers(Computer("Desk", here, 1, computer.fingerprint))
    private lateinit var inbox: FolderInbox
    private lateinit var server: ReceivingServer

    @Before
    fun open() {
        inbox = FolderInbox(folder.newFolder("Download"))
        val described = ThisPhone("Phone", "Pixel", phone.fingerprint)
        server = ReceivingServer(phone, described, allowed, inbox, desk, preferredPort = 0)
        server.start()
    }

    @After fun close() = server.close()

    private fun link(from: DeviceIdentity = computer): HttpsComputerLink {
        val described = ThisPhone("Desk", "Capubridge", from.fingerprint)
        return HttpsComputerLink(from, described, Computer("Phone", here, server.port, phone.fingerprint))
    }

    private fun item(id: String, name: String, size: Int, preview: String? = null) =
        OfferedItem(id, name, size.toLong(), if (preview == null) "" else "text/plain", preview)

    private fun HttpsComputerLink.send(vararg files: Pair<String, ByteArray>) {
        val items = files.mapIndexed { index, (name, bytes) -> item("$index", name, bytes.size) }
        val accepted = offer(items) as Answer.Accepted
        for ((item, file) in items.zip(files)) {
            assertTrue(upload(accepted, item, ByteArrayInputStream(file.second)) {})
        }
    }

    @Test(timeout = 30_000)
    fun `files and folders arrive whole and are reported by what was dropped`() {
        File(folder.root, "Download/Trip").mkdir()
        val large = ByteArray(3_000_000) { (it % 251).toByte() }
        link().use {
            it.send(
                "note été.txt" to "salut".encodeToByteArray(),
                "Trip/day 1/a.bin" to large,
                "Trip/b.bin" to ByteArray(0),
            )
        }
        assertEquals(Arrival("Desk", listOf("note été.txt"), listOf("Trip (1)")), desk.next())
        val expected = listOf("Trip (1)/b.bin", "Trip (1)/day 1/a.bin", "note été.txt")
        assertEquals(expected, inbox.paths())
        assertArrayEquals(large, File(folder.root, "Download/Trip (1)/day 1/a.bin").readBytes())
    }

    @Test(timeout = 30_000)
    fun `a file never replaces another and is reported under its new name`() {
        link().use { it.send("a.txt" to byteArrayOf(1)) }
        link().use { it.send("a.txt" to byteArrayOf(2)) }
        assertEquals(listOf("a.txt"), desk.next()?.files)
        assertEquals(listOf("a (1).txt"), desk.next()?.files)
    }

    @Test(timeout = 30_000)
    fun `a text is delivered at once`() {
        link().use { assertEquals(Answer.Delivered, it.offer(listOf(item("0", "t", 2, "hi")))) }
        assertEquals(Arrival("Desk", text = "hi"), desk.next())
    }

    @Test(timeout = 30_000)
    fun `a computer that was not allowed gets nowhere`() {
        assertThrows(IOException::class.java) {
            link(stranger).use { it.offer(listOf(item("0", "a.txt", 1))) }
        }
        allowed.clear()
        assertThrows(IOException::class.java) {
            link().use { it.offer(listOf(item("0", "a.txt", 1))) }
        }
        assertEquals(emptyList<String>(), inbox.paths())
    }

    @Test(timeout = 30_000)
    fun `a phone without room says so before anything is sent`() {
        inbox.free = 1_000
        link().use { assertEquals(Answer.Refused(507), it.offer(listOf(item("0", "a", 5_000)))) }
    }

    @Test(timeout = 30_000)
    fun `stopping on the phone keeps what arrived and leaves no half file`() {
        val endless =
            object : InputStream() {
                override fun read() = 0

                override fun read(buffer: ByteArray, offset: Int, length: Int): Int {
                    if (desk.received > 0) desk.stop()
                    return length
                }
            }
        val items = listOf(item("0", "a.txt", 1), item("1", "endless.bin", Int.MAX_VALUE))
        link().use {
            val accepted = it.offer(items) as Answer.Accepted
            it.upload(accepted, items[0], ByteArrayInputStream(byteArrayOf(1))) {}
            assertThrows(IOException::class.java) { it.upload(accepted, items[1], endless) {} }
        }
        assertEquals(Arrival("Desk", listOf("a.txt")), desk.next())
        assertEquals(listOf("a.txt"), inbox.paths())
    }

    @Test(timeout = 30_000)
    fun `a share that brought nothing ends without a word`() {
        inbox.full = true
        link().use {
            val offered = item("0", "a.txt", 1)
            val accepted = it.offer(listOf(offered)) as Answer.Accepted
            assertEquals(false, it.upload(accepted, offered, ByteArrayInputStream(byteArrayOf(1))) {})
        }
        assertNull(desk.next())
    }

    companion object {
        @ClassRule @JvmField val keys = TemporaryFolder()
        private val phone by lazy { testIdentity(keys.root, "phone") }
        private val computer by lazy { testIdentity(keys.root, "computer") }
        private val stranger by lazy { testIdentity(keys.root, "stranger") }
    }
}
