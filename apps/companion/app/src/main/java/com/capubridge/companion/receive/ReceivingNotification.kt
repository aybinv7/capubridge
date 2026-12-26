package com.capubridge.companion.receive

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.drawable.Icon
import android.text.format.Formatter
import com.capubridge.companion.R

/** The quiet line that says computers can send here, which turns into progress when one does. */
internal object ReceivingNotification {
    const val ID = 2
    private const val CHANNEL = "receiving"
    private const val STEPS = 1000

    fun build(context: Context, computers: List<String>, moving: PhoneDesk.Moving?): Notification {
        val manager = context.getSystemService(NotificationManager::class.java)
        val name = context.getString(R.string.receiving_channel)
        val channel = NotificationChannel(CHANNEL, name, NotificationManager.IMPORTANCE_LOW)
        channel.setShowBadge(false)
        manager.createNotificationChannel(channel)
        val builder =
            Notification.Builder(context, CHANNEL)
                .setSmallIcon(R.drawable.ic_computer)
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .setShowWhen(false)
        if (moving == null) {
            builder
                .setContentTitle(context.getString(R.string.can_send_here))
                .setContentText(computers.joinToString(", "))
                .addAction(action(context, R.string.turn_off, ReceivingService.ACTION_TURN_OFF))
        } else {
            showMoving(context, builder, moving)
        }
        return builder.build()
    }

    private fun showMoving(
        context: Context,
        builder: Notification.Builder,
        moving: PhoneDesk.Moving,
    ) {
        builder
            .setContentTitle(context.getString(R.string.receiving_from, moving.computer))
            .addAction(action(context, R.string.stop, ReceivingService.ACTION_STOP_SHARE))
        if (moving.total <= 0) return
        builder.setProgress(STEPS, (moving.received * STEPS / moving.total).toInt(), false)
        builder.setContentText(
            context.getString(
                R.string.sending_detail,
                Formatter.formatShortFileSize(context, moving.received),
                Formatter.formatShortFileSize(context, moving.total),
            )
        )
    }

    private fun action(context: Context, label: Int, action: String): Notification.Action {
        val intent = Intent(context, ReceivingService::class.java).setAction(action)
        val pending = PendingIntent.getService(context, 0, intent, PendingIntent.FLAG_IMMUTABLE)
        val icon = Icon.createWithResource(context, R.drawable.ic_close)
        return Notification.Action.Builder(icon, context.getString(label), pending).build()
    }
}
