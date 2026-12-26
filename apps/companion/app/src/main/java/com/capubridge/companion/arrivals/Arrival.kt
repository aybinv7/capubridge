package com.capubridge.companion.arrivals

/**
 * What a computer just put on this phone. Only what was dropped is named, by its name in
 * Downloads: [files], and [folders] whose contents came along. A [text] travels on its own.
 */
data class Arrival(
    val computer: String?,
    val files: List<String> = emptyList(),
    val folders: List<String> = emptyList(),
    val more: Int = 0,
    val text: String? = null,
) {
    val count: Int
        get() = files.size + folders.size + more

    val isEmpty: Boolean
        get() = count == 0 && text == null

    /** This arrival and an [earlier] one whose card is still open, the newest first. */
    fun over(earlier: Arrival): Arrival {
        if (text != null || earlier.text != null) return this
        val allFiles = (files + earlier.files).distinct()
        val allFolders = (folders + earlier.folders).distinct()
        val shownFolders = allFolders.take(MAX_LISTED)
        val shownFiles = allFiles.take(MAX_LISTED - shownFolders.size)
        val hidden = allFiles.size - shownFiles.size + allFolders.size - shownFolders.size
        return Arrival(computer, shownFiles, shownFolders, more + earlier.more + hidden)
    }

    companion object {
        /** Enough to find something in; the rest is in Downloads. */
        const val MAX_LISTED = 50
    }
}
