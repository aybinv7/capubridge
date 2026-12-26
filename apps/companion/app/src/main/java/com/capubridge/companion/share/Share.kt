package com.capubridge.companion.share

import com.capubridge.companion.network.UnreadableFileException
import java.io.Closeable
import java.io.InputStream

/** What another app handed over. Closing it removes any copy made on the way. */
sealed interface Share : Closeable {
    data class Text(val text: String) : Share {
        override fun close() = Unit
    }

    class Files(val files: List<SharedFile>, private val onClose: () -> Unit = {}) : Share {
        val totalBytes: Long = files.sumOf(SharedFile::size)

        override fun close() = onClose()
    }
}

/** A file whose [size] is exact, because the computer checks it. */
class SharedFile(
    val name: String,
    val size: Long,
    val mime: String,
    private val source: () -> InputStream,
) {
    @Throws(UnreadableFileException::class)
    fun open(): InputStream =
        try {
            source()
        } catch (cause: Exception) {
            throw UnreadableFileException(cause)
        }
}
