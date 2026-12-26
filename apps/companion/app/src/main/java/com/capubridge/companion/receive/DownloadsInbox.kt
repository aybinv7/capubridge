package com.capubridge.companion.receive

import android.annotation.TargetApi
import android.content.ContentResolver
import android.content.ContentValues
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.os.StatFs
import android.provider.MediaStore
import android.webkit.MimeTypeMap
import java.io.File
import java.io.IOException

/** The phone's Downloads folder. Android itself picks a free name for a file that needs one. */
@TargetApi(Build.VERSION_CODES.Q)
class DownloadsInbox(private val resolver: ContentResolver) : Inbox {
    @Suppress("DEPRECATION")
    private val folder =
        Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS)

    override fun freeBytes(): Long =
        try {
            StatFs(Environment.getExternalStorageDirectory().path).availableBytes
        } catch (_: IllegalArgumentException) {
            Long.MAX_VALUE
        }

    override fun freeFolder(name: String): String =
        (sequenceOf(name) + generateSequence(1) { it + 1 }.map { "$name ($it)" })
            .first { !File(folder, it).exists() }

    override fun create(folder: String, name: String): IncomingFile {
        val place = listOf(Environment.DIRECTORY_DOWNLOADS, folder).filter(String::isNotEmpty)
        val details =
            ContentValues().apply {
                put(MediaStore.MediaColumns.DISPLAY_NAME, name)
                put(MediaStore.MediaColumns.MIME_TYPE, mimeOf(name))
                put(MediaStore.MediaColumns.RELATIVE_PATH, place.joinToString("/", postfix = "/"))
                put(MediaStore.MediaColumns.IS_PENDING, 1)
            }
        val uri =
            attempt("create a file") {
                resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, details)
            } ?: throw IOException("Android did not create the file")
        return Pending(uri)
    }

    /** Named by its ending alone, so that Android does not add a second one. */
    private fun mimeOf(name: String): String =
        MimeTypeMap.getSingleton()
            .getMimeTypeFromExtension(name.substringAfterLast('.', "").lowercase())
            ?: "application/octet-stream"

    private inline fun <T> attempt(what: String, action: () -> T): T =
        try {
            action()
        } catch (cause: RuntimeException) {
            throw IOException("Android did not let this app $what", cause)
        }

    private inner class Pending(private val uri: Uri) : IncomingFile {
        override val content =
            try {
                attempt("write the file") { resolver.openOutputStream(uri, "w") }
                    ?: throw IOException("Android did not open the file")
            } catch (cause: IOException) {
                discard()
                throw cause
            }

        override fun keep(): String {
            val shown = ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }
            return attempt("finish the file") {
                resolver.update(uri, shown, null, null)
                val name = arrayOf(MediaStore.MediaColumns.DISPLAY_NAME)
                resolver.query(uri, name, null, null, null)?.use { row ->
                    if (row.moveToFirst()) row.getString(0) else null
                }
            } ?: throw IOException("the file is gone")
        }

        override fun discard() {
            try {
                resolver.delete(uri, null, null)
            } catch (_: RuntimeException) {
                return
            }
        }
    }
}
