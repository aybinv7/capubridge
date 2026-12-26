package com.capubridge.companion.share

import com.capubridge.companion.network.Computer

/** Where a share is on its way to the computer. */
sealed interface ShareState {
    data object Reading : ShareState

    /** [patient] once it takes long enough that the person may need to do something. */
    data class Looking(val found: List<Computer>, val patient: Boolean) : ShareState

    data class Waiting(val computer: Computer) : ShareState

    data class Sending(val computer: Computer, val sent: Long, val total: Long) : ShareState

    data class Sent(val computer: Computer, val delivered: Int, val offered: Int) : ShareState

    data class Stopped(val trouble: Trouble, val computer: Computer? = null) : ShareState

    /** Ended by the person. There is nothing left to say. */
    data object Closed : ShareState

    /** The computer is involved, so this goes on when the sheet is closed. */
    val inFlight: Boolean
        get() = this is Waiting || this is Sending
}

enum class Trouble(val canRetry: Boolean) {
    NOTHING_SHARED(false),
    TOO_MANY(false),
    UNREADABLE(false),
    NO_NETWORK(true),
    DECLINED(true),
    BUSY(true),
    LOST(true),
    OTHER_COMPUTER(true),
    BROKEN(true),
}
