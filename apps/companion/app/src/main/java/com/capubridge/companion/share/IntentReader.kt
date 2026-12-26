package com.capubridge.companion.share

import android.content.ContentResolver
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.OpenableColumns
import android.webkit.MimeTypeMap
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import java.util.UUID

/** Turns what another app shared into a [Share]. Reads files, so not for the main thread. */
class IntentReader(private val resolver: ContentResolver, private val spool: File) {

    fun read(intent: Intent): Share {
        val uris = uris(intent)
        if (uris.isEmpty()) {
            val text = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString()
            if (text.isNullOrBlank()) throw ShareProblem(Trouble.NOTHING_SHARED)
            return Share.Text(text)
        }
        if (uris.size > MAX_FILES) throw ShareProblem(Trouble.TOO_MANY)
        spool.deleteRecursively()
        return try {
            Share.Files(uris.map { file(it, intent.type) }) { spool.deleteRecursively() }
        } catch (cause: Exception) {
            spool.deleteRecursively()
            throw ShareProblem(Trouble.UNREADABLE, cause)
        }
    }

    private fun file(uri: Uri, sharedType: String?): SharedFile {
        val mime = resolver.getType(uri) ?: sharedType?.takeUnless { '*' in it } ?: UNKNOWN_TYPE
        val name = nameOf(uri, mime)
        val size = sizeOf(uri)
        if (size != null) {
            return SharedFile(name, size, mime) {
                resolver.openInputStream(uri) ?: throw FileNotFoundException()
            }
        }
        val copy = copyOf(uri)
        return SharedFile(name, copy.length(), mime, copy::inputStream)
    }

    /** The real length, or `null` for content that is made while it is read. */
    private fun sizeOf(uri: Uri): Long? =
        resolver.openAssetFileDescriptor(uri, "r")?.use { it.length.takeIf { size -> size >= 0 } }

    private fun copyOf(uri: Uri): File {
        if (!spool.isDirectory && !spool.mkdirs()) throw IOException("no room for a copy")
        val copy = File(spool, UUID.randomUUID().toString())
        val source = resolver.openInputStream(uri) ?: throw FileNotFoundException()
        source.use { input -> copy.outputStream().use(input::copyTo) }
        return copy
    }

    private fun nameOf(uri: Uri, mime: String): String {
        val given =
            resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
                if (it.moveToFirst()) it.getString(0) else null
            }
        val name = given?.ifBlank { null } ?: "Shared file"
        val extension = MimeTypeMap.getSingleton().getExtensionFromMimeType(mime)
        return if ('.' in name || extension == null) name else "$name.$extension"
    }

    companion object {
        private const val MAX_FILES = 2000
        private const val UNKNOWN_TYPE = "application/octet-stream"

        /**
         * The shared files. Only `content` addresses count: a `file` address would be opened with
         * this app's own rights, so another app could have it send its private files.
         */
        fun uris(intent: Intent): List<Uri> {
            val shared =
                when (intent.action) {
                    Intent.ACTION_SEND_MULTIPLE -> streams(intent)
                    else -> listOfNotNull(stream(intent))
                }
            return shared.filter { it.scheme == ContentResolver.SCHEME_CONTENT }.distinct()
        }

        @Suppress("DEPRECATION")
        private fun stream(intent: Intent): Uri? =
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java)
            } else {
                intent.getParcelableExtra(Intent.EXTRA_STREAM)
            }

        @Suppress("DEPRECATION")
        private fun streams(intent: Intent): List<Uri> =
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM, Uri::class.java)
            } else {
                intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM)
            }.orEmpty()
    }
}
