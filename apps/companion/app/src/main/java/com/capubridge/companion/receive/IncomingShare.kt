package com.capubridge.companion.receive

import com.capubridge.companion.arrivals.Arrival
import com.capubridge.companion.network.OfferedItem
import java.io.IOException
import java.io.OutputStream
import java.util.UUID

/** The phone could not keep a file, for example because it is full. The connection is fine. */
internal class StorageException(cause: IOException) : IOException(cause)

/** Files on their way from one computer. Lives as long as the connection that brings them. */
internal class IncomingShare(
    private val computer: String,
    offered: List<OfferedItem>,
    private val inbox: Inbox,
    private val desk: ReceivingDesk,
) {
    val session: String = UUID.randomUUID().toString()
    val tokens: Map<String, String> = offered.associate { it.id to UUID.randomUUID().toString() }

    private val waiting = offered.associateByTo(HashMap(), OfferedItem::id)
    private val total = offered.sumOf(OfferedItem::size)
    private val folderNames = HashMap<String, String>()
    private val files = mutableListOf<String>()
    private val folders = LinkedHashSet<String>()
    private var received = 0L
    private var toldAt = 0L

    @Volatile private var stopped = false

    val isComplete: Boolean
        get() = waiting.isEmpty()

    fun claim(id: String, token: String): OfferedItem? =
        if (tokens[id] == token) waiting.remove(id) else null

    /** Ends the share at the next bytes that come in. Callable from any thread. */
    fun stop() {
        stopped = true
    }

    /** Saves one file. `false` when it is not the size that was offered. */
    @Throws(IOException::class)
    fun save(item: OfferedItem, body: RequestBody): Boolean {
        if (body.length != item.size) return false
        val path = IncomingPath.of(item.name)
        val top = path.folders.firstOrNull()?.let { folderNames.getOrPut(it) { inbox.freeFolder(it) } }
        val folder = (listOfNotNull(top) + path.folders.drop(1)).joinToString("/")
        val file = storing { inbox.create(folder, path.name) }
        var name: String? = null
        try {
            fill(file.content, body)
            name = storing(file::keep)
        } finally {
            if (name == null) file.discard()
        }
        if (top == null) files += name else folders += top
        return true
    }

    private fun fill(output: OutputStream, body: RequestBody) {
        output.use {
            val buffer = ByteArray(CHUNK_BYTES)
            while (body.left > 0) {
                val length = body.read(buffer, 0, buffer.size)
                if (stopped) throw IOException("stopped on the phone")
                storing { output.write(buffer, 0, length) }
                count(length)
            }
        }
    }

    private inline fun <T> storing(action: () -> T): T =
        try {
            action()
        } catch (cause: IOException) {
            throw StorageException(cause)
        }

    fun arrival(): Arrival? {
        val shownFolders = folders.take(Arrival.MAX_LISTED)
        val shownFiles = files.take(Arrival.MAX_LISTED - shownFolders.size)
        val more = folders.size - shownFolders.size + files.size - shownFiles.size
        return Arrival(computer, shownFiles, shownFolders, more).takeUnless(Arrival::isEmpty)
    }

    private fun count(bytes: Int) {
        received += bytes
        val now = System.nanoTime()
        if (now - toldAt < TELL_EVERY_NANOS) return
        toldAt = now
        desk.progress(computer, received, total)
    }

    private companion object {
        const val CHUNK_BYTES = 256 * 1024
        const val TELL_EVERY_NANOS = 500_000_000L
    }
}
