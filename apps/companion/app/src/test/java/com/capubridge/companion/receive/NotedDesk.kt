package com.capubridge.companion.receive

import com.capubridge.companion.arrivals.Arrival
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertTrue

/** Writes down what the phone would show. */
class NotedDesk : ReceivingDesk {
    private val ended = LinkedBlockingQueue<List<Arrival>>()
    @Volatile var stop: () -> Unit = {}
    @Volatile var received = 0L

    override fun started(computer: String, stop: () -> Unit) {
        this.stop = stop
    }

    override fun progress(computer: String, received: Long, total: Long) {
        this.received = received
    }

    override fun finished(arrival: Arrival?) {
        ended += listOfNotNull(arrival)
    }

    override fun text(arrival: Arrival) {
        ended += listOf(arrival)
    }

    /** What was shown next, or `null` when the share ended with nothing to show. */
    fun next(): Arrival? {
        val shown = ended.poll(10, TimeUnit.SECONDS)
        assertTrue("nothing was reported", shown != null)
        return shown?.firstOrNull()
    }
}
