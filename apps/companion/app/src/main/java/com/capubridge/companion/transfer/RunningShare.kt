package com.capubridge.companion.transfer

import android.os.Handler
import android.os.Looper
import com.capubridge.companion.share.ShareState
import com.capubridge.companion.share.ShareTask

/** A share at work, seen from the main thread by the sheet and by the notification. */
class RunningShare(create: (publish: (ShareState) -> Unit) -> ShareTask) {
    private val main = Handler(Looper.getMainLooper())
    private val watchers = LinkedHashSet<(ShareState) -> Unit>()

    var state: ShareState = ShareState.Reading
        private set

    val watched: Boolean
        get() = watchers.isNotEmpty()

    val task: ShareTask = create { next -> main.post { show(next) } }

    fun start() {
        current = this
        Thread(task, "share").start()
    }

    /** Reports the state now and after every change, until [unwatch]. */
    fun watch(watcher: (ShareState) -> Unit) {
        watchers += watcher
        watcher(state)
    }

    fun unwatch(watcher: (ShareState) -> Unit) {
        watchers -= watcher
    }

    private fun show(next: ShareState) {
        state = next
        watchers.toList().forEach { it(next) }
    }

    companion object {
        /** The latest share. It outlives the sheet, which people close while files are moving. */
        var current: RunningShare? = null
            private set
    }
}
