package com.capubridge.companion.arrivals

import android.content.ContentResolver
import android.graphics.Bitmap
import android.os.Handler
import android.os.Looper
import android.widget.ImageView
import com.capubridge.companion.R
import com.capubridge.companion.sheet.previewOf
import java.io.Closeable
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException

/** Loads small pictures off the main thread, for views that are reused while scrolling. */
class Thumbnails(private val resolver: ContentResolver) : Closeable {
    private val workers = Executors.newFixedThreadPool(THREADS)
    private val main = Handler(Looper.getMainLooper())
    private val known = HashMap<Wanted, Bitmap?>()

    /** Calls [show] now or later, unless [view] was given another file by then. */
    fun load(view: ImageView, file: StoredFile, sizePx: Int, show: (Bitmap) -> Unit) {
        val wanted = Wanted(file, sizePx)
        view.setTag(R.id.preview, wanted)
        if (known.containsKey(wanted)) {
            known[wanted]?.let(show)
            return
        }
        try {
            workers.execute {
                val picture = previewOf(resolver, file.uri, sizePx)
                main.post {
                    known[wanted] = picture
                    if (picture != null && view.getTag(R.id.preview) == wanted) show(picture)
                }
            }
        } catch (_: RejectedExecutionException) {
            return
        }
    }

    override fun close() {
        workers.shutdownNow()
    }

    private data class Wanted(val file: StoredFile, val sizePx: Int)

    private companion object {
        const val THREADS = 3
    }
}
