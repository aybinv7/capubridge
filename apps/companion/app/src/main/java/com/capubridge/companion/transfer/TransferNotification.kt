package com.capubridge.companion.transfer

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.drawable.Icon
import com.capubridge.companion.R
import com.capubridge.companion.sheet.ShareCopy
import com.capubridge.companion.share.ShareState

/** What the notification shade says while files are moving. */
internal object TransferNotification {
    const val ID = 1
    private const val CHANNEL = "transfer"
    private const val STEPS = 1000

    fun build(context: Context, state: ShareState): Notification {
        val manager = context.getSystemService(NotificationManager::class.java)
        val name = context.getString(R.string.transfer_channel)
        manager.createNotificationChannel(
            NotificationChannel(CHANNEL, name, NotificationManager.IMPORTANCE_LOW)
        )
        val stopIntent =
            Intent(context, TransferService::class.java).setAction(TransferService.ACTION_STOP)
        val stop =
            PendingIntent.getService(context, 0, stopIntent, PendingIntent.FLAG_IMMUTABLE)
        val stopIcon = Icon.createWithResource(context, R.drawable.ic_close)
        val label = context.getString(R.string.stop)
        val builder =
            Notification.Builder(context, CHANNEL)
                .setSmallIcon(R.drawable.ic_computer)
                .setContentTitle(ShareCopy.title(context, state))
                .setContentText(ShareCopy.detail(context, state))
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .setCategory(Notification.CATEGORY_PROGRESS)
                .addAction(Notification.Action.Builder(stopIcon, label, stop).build())
        if (state is ShareState.Sending && state.total > 0) {
            builder.setProgress(STEPS, (state.sent * STEPS / state.total).toInt(), false)
        }
        return builder.build()
    }

    fun update(context: Context, state: ShareState) {
        context.getSystemService(NotificationManager::class.java).notify(ID, build(context, state))
    }
}
