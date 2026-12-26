package com.capubridge.companion.network

import java.io.ByteArrayInputStream
import java.io.File
import java.io.IOException
import java.net.InetAddress
import kotlin.concurrent.thread
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/**
 * Talks to Capubridge's own receiver. Runs only while the `open_house` Rust test is open, which
 * checks the same steps from the computer's side; see the README.
 */
class RealReceiverTest {
    @get:Rule val folder = TemporaryFolder()

    private lateinit var identity: DeviceIdentity
    private lateinit var phone: ThisPhone
    private lateinit var computer: Computer

    @Before
    fun visit() {
        val invitation = System.getenv("CAPUBRIDGE_OPEN_HOUSE")?.let(::File)
        assumeTrue("no receiver is open", invitation?.exists() == true)
        val discoveryPort = invitation!!.readText().trim().toInt()
        identity = testIdentity(folder.root)
        phone = ThisPhone("Test phone", "Pixel", identity.fingerprint)
        val found = mutableListOf<Computer>()
        ComputerFinder(phone, discoveryPort) { emptyList() }
            .run(
                listOf(InetAddress.getLoopbackAddress()),
                keepLooking = { found.isEmpty() },
                onFound = found::add,
            )
        computer = found.first()
    }

    private fun link(to: Computer = computer) = HttpsComputerLink(identity, phone, to)

    private fun item(id: String, name: String, bytes: ByteArray, mime: String) =
        OfferedItem(id, name, bytes.size.toLong(), mime)

    @Test(timeout = 60_000)
    fun `shares with the real receiver`() {
        val text = "Salut ✓ https://example.com"
        val message = OfferedItem("0", "text.txt", 1, "text/plain", preview = text)

        val impostor = computer.copy(fingerprint = "0".repeat(64))
        val refused = assertThrows(IOException::class.java) { link(impostor).offer(listOf(message)) }
        assertTrue(generateSequence<Throwable>(refused) { it.cause }.any { it is OtherComputerException })

        link().use { assertEquals(Answer.Delivered, it.offer(listOf(message))) }

        val small = "été".encodeToByteArray()
        val large = ByteArray(24 * 1024 * 1024) { (it % 251).toByte() }
        val files =
            listOf(
                item("0", "note été.txt", small, "text/plain"),
                item("1", "large.bin", large, "application/octet-stream"),
                item("2", "empty.bin", ByteArray(0), "application/octet-stream"),
            )
        link().use { link ->
            val accepted = link.offer(files) as Answer.Accepted
            var sent = 0L
            for ((file, bytes) in files.zip(listOf(small, large, ByteArray(0)))) {
                assertTrue(link.upload(accepted, file, ByteArrayInputStream(bytes)) { sent += it })
            }
            assertEquals((small.size + large.size).toLong(), sent)
        }

        link().use { assertEquals(Answer.Declined, it.offer(files.take(1))) }

        link().use { link ->
            thread {
                Thread.sleep(700)
                link.hangUp()
            }
            assertThrows(IOException::class.java) { link.offer(files.take(1)) }
        }

        link().use { link ->
            val accepted = link.offer(files.take(2)) as Answer.Accepted
            assertTrue(link.upload(accepted, files[0], ByteArrayInputStream(small)) {})
            assertThrows(UnreadableFileException::class.java) {
                link.upload(accepted, files[1], ByteArrayInputStream(small)) {}
            }
            link.finishEarly(accepted.session)
        }
    }
}
