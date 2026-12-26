package com.capubridge.companion.arrivals

import android.app.Activity
import android.app.DownloadManager
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Environment
import android.provider.DocumentsContract

/** Opens what arrived in the app that shows it. Every function says whether one was found. */
class Opener(private val activity: Activity) {
    /** App packages go through Downloads: only a file manager may install them. */
    fun open(file: StoredFile): Boolean {
        if (file.mime == APP_PACKAGE) return openDownloads()
        val view =
            Intent(Intent.ACTION_VIEW)
                .setDataAndType(file.uri, file.mime)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        return start(view)
    }

    fun openFolder(name: String): Boolean {
        val id = "primary:${Environment.DIRECTORY_DOWNLOADS}/$name"
        val folder = DocumentsContract.buildDocumentUri(STORAGE_AUTHORITY, id)
        val view = Intent(Intent.ACTION_VIEW)
        view.setDataAndType(folder, DocumentsContract.Document.MIME_TYPE_DIR)
        return start(view) || openDownloads()
    }

    fun openDownloads(): Boolean = start(Intent(DownloadManager.ACTION_VIEW_DOWNLOADS))

    fun openLink(link: Uri): Boolean = start(Intent(Intent.ACTION_VIEW, link))

    private fun start(intent: Intent): Boolean =
        try {
            activity.startActivity(intent)
            true
        } catch (_: ActivityNotFoundException) {
            false
        } catch (_: SecurityException) {
            false
        }

    private companion object {
        const val APP_PACKAGE = "application/vnd.android.package-archive"
        const val STORAGE_AUTHORITY = "com.android.externalstorage.documents"
    }
}
