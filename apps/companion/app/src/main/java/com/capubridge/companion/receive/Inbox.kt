package com.capubridge.companion.receive

import java.io.IOException
import java.io.OutputStream

/** Where received files go. Nothing already there is ever overwritten. */
interface Inbox {
    fun freeBytes(): Long

    /** A name no folder in the inbox has yet, as close to [name] as possible. */
    fun freeFolder(name: String): String

    /** Starts a file in [folder], a path inside the inbox that is empty for the inbox itself. */
    @Throws(IOException::class)
    fun create(folder: String, name: String): IncomingFile
}

/** A file that stays hidden from other apps until it is whole. */
interface IncomingFile {
    val content: OutputStream

    /** Shows the finished file, and returns the name it got. */
    @Throws(IOException::class)
    fun keep(): String

    fun discard()
}
