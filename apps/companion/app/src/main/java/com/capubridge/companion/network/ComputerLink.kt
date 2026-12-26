package com.capubridge.companion.network

import java.io.Closeable
import java.io.IOException
import java.io.InputStream

/** What a computer says to an offer. */
sealed interface Answer {
    /** Files may be sent, each with its token. */
    data class Accepted(val session: String, val tokens: Map<String, String>) : Answer

    /** The offer was a text and has arrived. */
    data object Delivered : Answer

    data object Declined : Answer

    data object Busy : Answer

    data class Refused(val status: Int) : Answer
}

/** The shared file could not be read here; the connection is fine. */
class UnreadableFileException(cause: Throwable? = null) :
    IOException("the shared file could not be read", cause)

/** A conversation with one computer. */
interface ComputerLink : Closeable {
    /** Waits for as long as the person at the computer may take to answer. */
    @Throws(IOException::class)
    fun offer(items: List<OfferedItem>): Answer

    /** Sends one accepted file. `false` when the computer no longer wants it. */
    @Throws(IOException::class)
    fun upload(
        accepted: Answer.Accepted,
        item: OfferedItem,
        content: InputStream,
        onSent: (Int) -> Unit,
    ): Boolean

    /** Tells the computer that nothing more is coming, so it can show what arrived. */
    fun finishEarly(session: String)

    /** Breaks off what is going on, from any thread. */
    fun hangUp()
}
