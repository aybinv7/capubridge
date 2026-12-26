package com.capubridge.companion.arrivals

import android.net.Uri

/** One line of the card. */
sealed interface ArrivedItem {
    val name: String

    data class Folder(override val name: String) : ArrivedItem

    /** [stored] is missing until Android lets this app see the file. */
    data class File(override val name: String, val stored: StoredFile?) : ArrivedItem
}

/** A file in Downloads that this app may read and hand to others. */
data class StoredFile(val uri: Uri, val name: String, val mime: String, val size: Long) {
    val hasPicture: Boolean
        get() = mime.startsWith("image/") || mime.startsWith("video/")
}
