package com.capubridge.companion.share

import com.capubridge.companion.network.Computer

/** Adds up what was sent and reports it no more often than a screen can show. */
internal class SendProgress(
    private val computer: Computer,
    private val total: Long,
    private val publish: (ShareState) -> Unit,
) {
    private var sent = 0L
    private var reportedAt = System.nanoTime()

    init {
        publish(ShareState.Sending(computer, 0, total))
    }

    fun add(bytes: Int) {
        sent += bytes
        val now = System.nanoTime()
        if (now - reportedAt < REPORT_EVERY_NANOS) return
        reportedAt = now
        publish(ShareState.Sending(computer, sent, total))
    }

    private companion object {
        const val REPORT_EVERY_NANOS = 50_000_000L
    }
}
