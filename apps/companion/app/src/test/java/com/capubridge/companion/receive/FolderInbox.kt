package com.capubridge.companion.receive

import java.io.File
import java.io.IOException

/** An inbox in a plain folder, standing in for the phone's Downloads. */
class FolderInbox(private val root: File, var free: Long = Long.MAX_VALUE) : Inbox {
    var full = false

    override fun freeBytes() = free

    override fun freeFolder(name: String) = freeName(root, name, "")

    override fun create(folder: String, name: String): IncomingFile {
        if (full) throw IOException("no room")
        val place = File(root, folder).apply { mkdirs() }
        val hidden = File.createTempFile(".pending", null, place)
        return object : IncomingFile {
            override val content = hidden.outputStream()

            override fun keep(): String {
                val stem = name.substringBeforeLast('.', name)
                val free = freeName(place, stem, name.removePrefix(stem))
                check(hidden.renameTo(File(place, free)))
                return free
            }

            override fun discard() {
                hidden.delete()
            }
        }
    }

    private fun freeName(place: File, stem: String, ending: String): String =
        (sequenceOf(stem) + generateSequence(1) { it + 1 }.map { "$stem ($it)" })
            .map { it + ending }
            .first { !File(place, it).exists() }

    fun paths(): List<String> =
        root.walkTopDown().filter(File::isFile).map { it.relativeTo(root).invariantSeparatorsPath }
            .sorted().toList()
}
