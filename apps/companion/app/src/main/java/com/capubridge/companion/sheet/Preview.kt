package com.capubridge.companion.sheet

import android.content.ContentResolver
import android.graphics.Bitmap
import android.net.Uri
import android.os.Build
import android.util.Size

/** A small picture of a photo or video, or `null` when its app has none to give. */
fun previewOf(resolver: ContentResolver, file: Uri, sizePx: Int = 256): Bitmap? {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return null
    return try {
        resolver.loadThumbnail(file, Size(sizePx, sizePx), null)
    } catch (_: Exception) {
        null
    }
}
