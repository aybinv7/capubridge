package com.capubridge.companion.share

import com.capubridge.companion.network.Answer
import com.capubridge.companion.network.Computer
import com.capubridge.companion.network.ComputerLink
import com.capubridge.companion.network.ComputerSearch
import com.capubridge.companion.network.OfferedItem
import com.capubridge.companion.network.OtherComputerException
import com.capubridge.companion.network.UnreadableFileException
import java.io.IOException
import java.util.concurrent.LinkedBlockingQueue
import java.util.logging.Level
import java.util.logging.Logger

/** Why a share cannot start. */
class ShareProblem(val trouble: Trouble, cause: Throwable? = null) : Exception(cause)

/**
 * Takes one share from the other app to the computer. [run] does the work on a thread of its own;
 * the other functions steer it from the screen.
 */
class ShareTask(
    private val read: () -> Share,
    private val search: ComputerSearch,
    private val connect: (Computer) -> ComputerLink,
    private val memory: ComputerMemory,
    private val patienceMs: Long = 7_000,
    private val publish: (ShareState) -> Unit,
) : Runnable {
    private enum class Decision { RETRY, CLOSE }

    private val decisions = LinkedBlockingQueue<Decision>()

    @Volatile private var chosen: Computer? = null
    @Volatile private var link: ComputerLink? = null
    @Volatile private var changing = false
    @Volatile private var closed = false

    /** Sends to [computer], one of those reported as found. */
    fun choose(computer: Computer) {
        chosen = computer
    }

    /** Stops sending and goes back to choosing a computer. */
    fun change() {
        changing = true
        link?.hangUp()
    }

    fun retry() {
        decisions.offer(Decision.RETRY)
    }

    /** Ends the share, whatever it is doing. */
    fun close() {
        closed = true
        link?.hangUp()
        decisions.offer(Decision.CLOSE)
    }

    override fun run() {
        publish(ShareState.Reading)
        val share =
            try {
                read()
            } catch (problem: ShareProblem) {
                log.log(Level.WARNING, "the share cannot start: ${problem.trouble}", problem.cause)
                publish(if (closed) ShareState.Closed else ShareState.Stopped(problem.trouble))
                return
            }
        share.use(::deliver)
        if (closed) publish(ShareState.Closed)
    }

    private fun deliver(share: Share) {
        var automatic = true
        while (!closed) {
            val outcome =
                try {
                    val computer = look(automatic) ?: return
                    send(share, computer)
                } catch (cause: IOException) {
                    log.log(Level.WARNING, "the network cannot be used", cause)
                    ShareState.Stopped(Trouble.NO_NETWORK)
                } catch (cause: Exception) {
                    log.log(Level.SEVERE, "the share broke", cause)
                    ShareState.Stopped(Trouble.BROKEN)
                }
            if (closed) return
            if (changing) {
                changing = false
                automatic = false
                continue
            }
            publish(outcome)
            val canRetry = outcome is ShareState.Stopped && outcome.trouble.canRetry
            if (!canRetry || decisions.take() == Decision.CLOSE) return
            automatic = true
        }
    }

    /** Waits for the last computer to show up, or for the person to pick one of those found. */
    private fun look(automatic: Boolean): Computer? {
        chosen = null
        val last = memory.last()
        val found = LinkedHashMap<String, Computer>()
        val patientFrom = System.nanoTime() + patienceMs * NANOS_PER_MS
        var shown: ShareState? = null
        search.run(
            lastSeenAt = listOfNotNull(last?.address),
            keepLooking = {
                val patient = found.isEmpty() && System.nanoTime() - patientFrom >= 0
                val state = ShareState.Looking(found.values.toList(), patient)
                if (chosen == null && state != shown) publish(state)
                shown = state
                !closed && chosen == null
            },
            onFound = { computer ->
                found[computer.fingerprint] = computer
                if (automatic && computer.fingerprint == last?.fingerprint) chosen = computer
            },
        )
        return if (closed) null else chosen
    }

    private fun send(share: Share, computer: Computer): ShareState {
        publish(ShareState.Waiting(computer))
        return connect(computer).use { opened ->
            link = opened
            if (closed || changing) opened.hangUp()
            try {
                when (val answer = opened.offer(offerOf(share))) {
                    is Answer.Accepted -> {
                        memory.keep(computer)
                        upload(share as Share.Files, computer, opened, answer)
                    }
                    Answer.Delivered -> {
                        memory.keep(computer)
                        ShareState.Sent(computer, delivered = 1, offered = 1)
                    }
                    Answer.Declined -> ShareState.Stopped(Trouble.DECLINED, computer)
                    Answer.Busy -> ShareState.Stopped(Trouble.BUSY, computer)
                    is Answer.Refused -> ShareState.Stopped(Trouble.LOST, computer)
                }
            } catch (cause: IOException) {
                if (!closed && !changing) log.log(Level.WARNING, "the computer was lost", cause)
                ShareState.Stopped(troubleOf(cause), computer)
            } finally {
                link = null
            }
        }
    }

    private fun upload(
        share: Share.Files,
        computer: Computer,
        opened: ComputerLink,
        accepted: Answer.Accepted,
    ): ShareState {
        val progress = SendProgress(computer, share.totalBytes, publish)
        var delivered = 0
        try {
            share.files.forEachIndexed { index, file ->
                val arrived =
                    try {
                        file.open().use { opened.upload(accepted, itemOf(index, file), it, progress::add) }
                    } catch (_: UnreadableFileException) {
                        false
                    }
                if (arrived) delivered += 1
                if (closed || changing) throw IOException("stopped here")
            }
        } catch (cause: IOException) {
            opened.finishEarly(accepted.session)
            throw cause
        }
        if (delivered < share.files.size) opened.finishEarly(accepted.session)
        return when (delivered) {
            0 -> ShareState.Stopped(Trouble.LOST, computer)
            else -> ShareState.Sent(computer, delivered, share.files.size)
        }
    }

    private fun offerOf(share: Share): List<OfferedItem> =
        when (share) {
            is Share.Files -> share.files.mapIndexed(::itemOf)
            is Share.Text -> {
                val size = share.text.encodeToByteArray().size.toLong()
                listOf(OfferedItem("0", "text.txt", size, "text/plain", preview = share.text))
            }
        }

    private fun itemOf(index: Int, file: SharedFile) =
        OfferedItem(index.toString(), file.name, file.size, file.mime)

    private fun troubleOf(cause: Throwable): Trouble {
        val impostor = generateSequence(cause) { it.cause }.take(8).any { it is OtherComputerException }
        return if (impostor) Trouble.OTHER_COMPUTER else Trouble.LOST
    }

    private companion object {
        const val NANOS_PER_MS = 1_000_000L
        val log: Logger = Logger.getLogger("Capubridge")
    }
}
