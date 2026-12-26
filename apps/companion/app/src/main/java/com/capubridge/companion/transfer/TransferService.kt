package com.capubridge.companion.transfer

import android.app.Service
import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.Uri
import android.os.Build
import android.os.IBinder
import android.widget.Toast
import com.capubridge.companion.sheet.ShareCopy
import com.capubridge.companion.share.ShareState

/**
 * Keeps a share going after its sheet is closed. Without it Android freezes the app a few seconds
 * after it leaves the screen, and takes back the right to read the shared files.
 */
class TransferService : Service() {
    private var share: RunningShare? = null
    private var notified = 0L
    private val watcher: (ShareState) -> Unit = ::follow

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            RunningShare.current?.task?.close()
            stop()
            return START_NOT_STICKY
        }
        val running = RunningShare.current
        showInForeground(running?.state ?: ShareState.Reading)
        if (running == null) {
            stop()
        } else if (share !== running) {
            share?.unwatch(watcher)
            share = running
            running.watch(watcher)
        }
        return START_NOT_STICKY
    }

    override fun onTimeout(startId: Int, fgsType: Int) {
        share?.task?.close()
        stop()
    }

    override fun onDestroy() {
        share?.unwatch(watcher)
        share = null
    }

    private fun follow(state: ShareState) {
        if (state.inFlight) {
            val now = System.nanoTime()
            if (now - notified < NOTIFY_EVERY_NANOS) return
            notified = now
            TransferNotification.update(this, state)
            return
        }
        val running = share
        running?.unwatch(watcher)
        val onlyWatcher = running?.watched == false
        val worthSaying = state is ShareState.Sent || state is ShareState.Stopped
        if (onlyWatcher && worthSaying) {
            Toast.makeText(this, ShareCopy.title(this, state), Toast.LENGTH_LONG).show()
            running.task.close()
        }
        stop()
    }

    private fun showInForeground(state: ShareState) {
        val notification = TransferNotification.build(this, state)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            val type = ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC
            startForeground(TransferNotification.ID, notification, type)
        } else {
            startForeground(TransferNotification.ID, notification)
        }
    }

    private fun stop() {
        share?.unwatch(watcher)
        share = null
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    companion object {
        const val ACTION_STOP = "com.capubridge.companion.STOP"
        private const val NOTIFY_EVERY_NANOS = 700_000_000L

        /** Call while the sheet is on screen. The service takes over the right to read [files]. */
        fun start(context: Context, files: List<Uri>) {
            val intent = Intent(context, TransferService::class.java)
            if (files.isNotEmpty()) {
                val clip = ClipData.newRawUri(null, files.first())
                files.drop(1).forEach { clip.addItem(ClipData.Item(it)) }
                intent.clipData = clip
                intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            context.startForegroundService(intent)
        }
    }
}
