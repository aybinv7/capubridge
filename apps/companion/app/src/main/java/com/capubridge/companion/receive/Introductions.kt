package com.capubridge.companion.receive

import com.capubridge.companion.network.AllowedComputers
import com.capubridge.companion.network.Computer
import com.capubridge.companion.network.ComputerSearch
import java.io.Closeable
import java.io.IOException
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException
import java.util.concurrent.ScheduledFuture
import java.util.concurrent.TimeUnit
import java.util.logging.Level
import java.util.logging.Logger

/**
 * Tells the allowed computers where this phone is. It speaks up when something changed, such as
 * the Wi-Fi or the screen coming on, and is silent otherwise, which costs no battery.
 */
class Introductions(
    private val search: ComputerSearch,
    private val allowed: AllowedComputers,
    private val introduce: (Computer) -> Boolean,
    private val patienceMs: Long = 4_000,
) : Closeable {
    private val worker = Executors.newSingleThreadScheduledExecutor()
    private var planned: ScheduledFuture<*>? = null

    @Volatile private var closed = false
    @Volatile private var saidAt: Long? = null

    /** Something changed: every computer hears from this phone again. */
    @Synchronized
    fun soon(delayMs: Long = 0) {
        planned?.cancel(false)
        try {
            planned = worker.schedule(::makeRound, delayMs, TimeUnit.MILLISECONDS)
        } catch (_: RejectedExecutionException) {
            return
        }
    }

    /** Nothing may have changed: only speaks up when the last time is long ago or failed. */
    fun ifStale() {
        val said = saidAt
        if (said == null || System.nanoTime() - said > FRESH_NANOS) soon()
    }

    override fun close() {
        closed = true
        worker.shutdownNow()
    }

    private fun makeRound() {
        val missing = allowed.all().associateByTo(HashMap(), Computer::fingerprint)
        if (missing.isEmpty()) return
        val until = System.nanoTime() + patienceMs * NANOS_PER_MS
        try {
            search.run(
                lastSeenAt = missing.values.map(Computer::address),
                keepLooking = { !closed && missing.isNotEmpty() && System.nanoTime() - until < 0 },
                onFound = { found -> if (missing.remove(found.fingerprint) != null) visit(found) },
            )
            saidAt = if (missing.isEmpty()) System.nanoTime() else null
        } catch (cause: IOException) {
            log.log(Level.INFO, "no network to introduce this phone on: ${cause.message}")
            saidAt = null
        } catch (cause: RuntimeException) {
            log.log(Level.WARNING, "an introduction broke", cause)
            saidAt = null
        }
    }

    private fun visit(computer: Computer) {
        try {
            if (introduce(computer)) allowed.keep(computer)
        } catch (cause: IOException) {
            log.log(Level.INFO, "a computer could not be told: ${cause.message}")
        }
    }

    private companion object {
        const val NANOS_PER_MS = 1_000_000L
        const val FRESH_NANOS = 10L * 60 * 1_000 * NANOS_PER_MS
        val log: Logger = Logger.getLogger("Capubridge")
    }
}
