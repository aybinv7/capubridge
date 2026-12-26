package com.capubridge.companion.share

import com.capubridge.companion.network.Answer
import com.capubridge.companion.network.Computer
import com.capubridge.companion.network.ComputerLink
import com.capubridge.companion.network.ComputerSearch
import com.capubridge.companion.network.OfferedItem
import com.capubridge.companion.network.OtherComputerException
import com.capubridge.companion.network.UnreadableFileException
import java.io.IOException
import java.io.InputStream
import java.net.InetAddress
import java.util.concurrent.CountDownLatch
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ShareTaskTest {
    private val desk = Computer("Desk", InetAddress.getLoopbackAddress(), 1, "A".repeat(64))
    private val laptop = desk.copy(name = "Laptop", fingerprint = "B".repeat(64))
    private val states = LinkedBlockingQueue<ShareState>()
    private val memory = FakeMemory()
    private var task: ShareTask? = null
    private var worker: Thread? = null

    private class FakeMemory(var kept: Computer? = null) : ComputerMemory {
        override fun last() = kept

        override fun keep(computer: Computer) {
            kept = computer
        }
    }

    private open class FakeLink(private val answer: () -> Answer) : ComputerLink {
        val uploaded = mutableListOf<String>()
        var finishedEarly = false
        val hungUp = CountDownLatch(1)

        override fun offer(items: List<OfferedItem>) = answer()

        override fun upload(
            accepted: Answer.Accepted,
            item: OfferedItem,
            content: InputStream,
            onSent: (Int) -> Unit,
        ): Boolean {
            onSent(content.readBytes().size)
            uploaded += item.name
            return true
        }

        override fun finishEarly(session: String) {
            finishedEarly = true
        }

        override fun hangUp() = hungUp.countDown()

        override fun close() = Unit
    }

    private fun seeing(vararg computers: Computer) =
        ComputerSearch { _, keepLooking, onFound ->
            var told = false
            while (keepLooking()) {
                if (!told) computers.forEach(onFound)
                told = true
                Thread.sleep(2)
            }
        }

    private fun start(
        link: ComputerLink,
        search: ComputerSearch = seeing(desk),
        share: () -> Share = { Share.Text("hi") },
    ): ShareTask {
        val started =
            ShareTask(share, search, { link }, memory, patienceMs = 50, publish = states::add)
        task = started
        worker = thread(isDaemon = true) { started.run() }
        return started
    }

    private inline fun <reified T : ShareState> next(matching: (T) -> Boolean = { true }): T {
        while (true) {
            val state = states.poll(5, TimeUnit.SECONDS) ?: error("nothing happened")
            if (state is T && matching(state)) return state
        }
    }

    private fun file(name: String, readable: Boolean = true) =
        SharedFile(name, 3, "image/png") {
            if (readable) "abc".byteInputStream() else throw SecurityException("taken back")
        }

    @After
    fun end() {
        task?.close()
        worker?.join(5_000)
        assertFalse("the share never ended", worker?.isAlive == true)
    }

    @Test
    fun `a new computer is picked by hand and remembered once it accepted`() {
        val sharing = start(FakeLink { Answer.Delivered })
        next<ShareState.Looking> { it.found == listOf(desk) }
        assertNull(memory.kept)
        sharing.choose(desk)
        assertEquals(ShareState.Sent(desk, 1, 1), next<ShareState.Sent>())
        assertEquals(desk, memory.kept)
    }

    @Test
    fun `the last computer gets it by itself, whoever else is there`() {
        memory.kept = desk
        start(FakeLink { Answer.Delivered }, seeing(laptop, desk))
        assertEquals(desk, next<ShareState.Sent>().computer)
    }

    @Test
    fun `changing the computer stops sending and lets the person pick`() {
        memory.kept = desk
        val waiting =
            object : FakeLink({ error("unused") }) {
                override fun offer(items: List<OfferedItem>): Answer {
                    if (hungUp.count == 0L) return Answer.Delivered
                    hungUp.await()
                    throw IOException("hung up")
                }
            }
        val sharing = start(waiting, seeing(desk, laptop))
        next<ShareState.Waiting>()
        sharing.change()
        next<ShareState.Looking> { it.found.size == 2 }
        sharing.choose(laptop)
        assertEquals(laptop, next<ShareState.Sent>().computer)
    }

    @Test
    fun `asks for patience when nobody answers, and keeps looking`() {
        start(FakeLink { Answer.Delivered }, seeing())
        assertTrue(next<ShareState.Looking> { it.patient }.found.isEmpty())
    }

    @Test
    fun `one unreadable file does not stop the others`() {
        memory.kept = desk
        val link = FakeLink { Answer.Accepted("s", mapOf("0" to "a", "1" to "b", "2" to "c")) }
        var closed = false
        val files = listOf(file("a.png"), file("b.png", readable = false), file("c.png"))
        start(link) { Share.Files(files) { closed = true } }
        assertEquals(ShareState.Sent(desk, 2, 3), next<ShareState.Sent>())
        worker?.join(5_000)
        assertEquals(listOf("a.png", "c.png"), link.uploaded)
        assertTrue(link.finishedEarly)
        assertTrue(closed)
    }

    @Test
    fun `a refusal can be tried again`() {
        memory.kept = desk
        val answers = ArrayDeque(listOf(Answer.Declined, Answer.Delivered))
        val sharing = start(FakeLink { answers.removeFirst() })
        assertEquals(Trouble.DECLINED, next<ShareState.Stopped>().trouble)
        sharing.retry()
        next<ShareState.Sent>()
    }

    @Test
    fun `says when another computer answers in its place`() {
        memory.kept = desk
        start(FakeLink { throw IOException(OtherComputerException()) })
        assertEquals(Trouble.OTHER_COMPUTER, next<ShareState.Stopped>().trouble)
    }

    @Test
    fun `a lost connection is told apart from an unreadable file`() {
        memory.kept = desk
        val lost =
            object : FakeLink({ Answer.Accepted("s", mapOf("0" to "a")) }) {
                override fun upload(
                    accepted: Answer.Accepted,
                    item: OfferedItem,
                    content: InputStream,
                    onSent: (Int) -> Unit,
                ): Boolean = throw IOException("connection reset")
            }
        start(lost) { Share.Files(listOf(file("a.png"))) }
        assertEquals(Trouble.LOST, next<ShareState.Stopped>().trouble)
        assertTrue(lost.finishedEarly)
    }

    @Test
    fun `stopping while sending ends it for good, so the next share can start`() {
        memory.kept = desk
        val waiting =
            object : FakeLink({ error("unused") }) {
                override fun offer(items: List<OfferedItem>): Answer {
                    hungUp.await()
                    throw IOException("hung up")
                }
            }
        val sharing = start(waiting)
        next<ShareState.Waiting>()
        sharing.close()
        assertFalse(next<ShareState.Closed>().inFlight)
    }

    @Test
    fun `a phone whose key store fails says so instead of crashing`() {
        start(FakeLink { error("unused") }, { _, _, _ -> throw IllegalStateException("no key") })
        assertEquals(Trouble.BROKEN, next<ShareState.Stopped>().trouble)
    }

    @Test
    fun `what cannot be shared never reaches the network`() {
        start(FakeLink { error("unused") }, { _, _, _ -> error("unused") }) {
            throw ShareProblem(Trouble.UNREADABLE, UnreadableFileException())
        }
        assertEquals(Trouble.UNREADABLE, next<ShareState.Stopped>().trouble)
    }
}
