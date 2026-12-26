package com.capubridge.companion.receive

import com.capubridge.companion.arrivals.Arrival

/** Who hears about what arrives. Called from the connection's own thread. */
interface ReceivingDesk {
    /** [computer] is about to send files; [stop] breaks it off. */
    fun started(computer: String, stop: () -> Unit)

    fun progress(computer: String, received: Long, total: Long)

    /** Nothing is moving any more. [arrival] is `null` when nothing arrived whole. */
    fun finished(arrival: Arrival?)

    fun text(arrival: Arrival)
}
