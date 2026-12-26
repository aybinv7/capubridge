package com.capubridge.companion.network

import java.io.Closeable
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledFuture
import java.util.concurrent.TimeUnit

/**
 * Calls [onStall] when nothing moved for [patienceMs]. Writing to a connection has no timeout of
 * its own: when the Wi-Fi drops, a write can hang for many minutes.
 */
internal class StallGuard(private val patienceMs: Long, private val onStall: () -> Unit) :
    Closeable {
    private val clock =
        Executors.newSingleThreadScheduledExecutor { work ->
            Thread(work, "stall-guard").apply { isDaemon = true }
        }

    @Volatile private var movedAt = System.nanoTime()
    private var watching: ScheduledFuture<*>? = null

    fun begin() {
        moved()
        watching = clock.scheduleWithFixedDelay(::check, CHECK_MS, CHECK_MS, TimeUnit.MILLISECONDS)
    }

    fun moved() {
        movedAt = System.nanoTime()
    }

    fun end() {
        watching?.cancel(false)
        watching = null
    }

    override fun close() {
        clock.shutdownNow()
    }

    private fun check() {
        if (System.nanoTime() - movedAt > TimeUnit.MILLISECONDS.toNanos(patienceMs)) onStall()
    }

    private companion object {
        const val CHECK_MS = 1000L
    }
}
