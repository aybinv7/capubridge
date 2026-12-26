package com.capubridge.companion.arrivals

import android.content.ContentResolver
import android.content.ContentUris
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore

/** Finds arrived files in the phone's Downloads folder. */
class Downloads(private val resolver: ContentResolver) {
    /** Those of [names] this app may read. A file sent by cable is handed over a moment later. */
    fun find(names: List<String>): Map<String, StoredFile> {
        if (names.isEmpty() || Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return emptyMap()
        val wanted = names.joinToString(",") { "?" }
        val where = "$FOLDER_COLUMN = ? AND $NAME_COLUMN IN ($wanted)"
        val values = arrayOf("${Environment.DIRECTORY_DOWNLOADS}/") + names
        val found = HashMap<String, StoredFile>()
        resolver.query(EVERYTHING, COLUMNS, where, values, null)?.use { rows ->
            while (rows.moveToNext()) {
                val name = rows.getString(1)
                val mime = rows.getString(2) ?: "application/octet-stream"
                val uri = ContentUris.withAppendedId(collectionOf(mime), rows.getLong(0))
                found[name] = StoredFile(uri, name, mime, rows.getLong(3))
            }
        }
        return found
    }

    /** Viewers only take pictures, videos and sound from the collection made for them. */
    private fun collectionOf(mime: String): Uri =
        when (mime.substringBefore('/')) {
            "image" -> MediaStore.Images.Media.EXTERNAL_CONTENT_URI
            "video" -> MediaStore.Video.Media.EXTERNAL_CONTENT_URI
            "audio" -> MediaStore.Audio.Media.EXTERNAL_CONTENT_URI
            else -> EVERYTHING
        }

    companion object {
        val EVERYTHING: Uri = MediaStore.Files.getContentUri("external")
        private const val NAME_COLUMN = MediaStore.MediaColumns.DISPLAY_NAME
        private const val FOLDER_COLUMN = "relative_path"
        private val COLUMNS =
            arrayOf(
                MediaStore.MediaColumns._ID,
                NAME_COLUMN,
                MediaStore.MediaColumns.MIME_TYPE,
                MediaStore.MediaColumns.SIZE,
            )
    }
}
