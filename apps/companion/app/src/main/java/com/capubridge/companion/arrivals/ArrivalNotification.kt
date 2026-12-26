package com.capubridge.companion.arrivals

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.graphics.Bitmap
import com.capubridge.companion.R
import com.capubridge.companion.sheet.previewOf
import java.util.concurrent.atomic.AtomicInteger

/**
 * Says what arrived over Wi-Fi. Android does not let an app open its own screen from the
 * background, so this is the way to the card.
 */
object ArrivalNotification {
    private const val CHANNEL = "arrivals"
    private const val FIRST_ID = 100
    private const val KEPT = 50
    private const val PICTURE_PX = 1024
    private val shown = AtomicInteger()

    fun show(context: Context, arrival: Arrival) {
        val manager = context.getSystemService(NotificationManager::class.java)
        val name = context.getString(R.string.arrivals_channel)
        manager.createNotificationChannel(
            NotificationChannel(CHANNEL, name, NotificationManager.IMPORTANCE_HIGH)
        )
        val id = FIRST_ID + shown.getAndIncrement() % KEPT
        val open =
            PendingIntent.getActivity(
                context,
                id,
                ArrivalIntent.of(context, arrival),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
        val builder =
            Notification.Builder(context, CHANNEL)
                .setSmallIcon(R.drawable.ic_computer)
                .setContentTitle(ArrivalCopy.title(context, arrival))
                .setContentText(arrival.text ?: ArrivalCopy.names(arrival))
                .setContentIntent(open)
                .setAutoCancel(true)
        val picture = pictureOf(context, arrival)
        if (picture != null) {
            builder.setLargeIcon(picture)
            builder.setStyle(
                Notification.BigPictureStyle().bigPicture(picture).bigLargeIcon(null as Bitmap?)
            )
        } else if (arrival.text != null) {
            builder.setStyle(Notification.BigTextStyle().bigText(arrival.text))
        }
        manager.notify(id, builder.build())
    }

    private fun pictureOf(context: Context, arrival: Arrival): Bitmap? {
        val only = arrival.files.singleOrNull()?.takeIf { arrival.count == 1 } ?: return null
        val stored = Downloads(context.contentResolver).find(listOf(only))[only]
        return stored
            ?.takeIf(StoredFile::hasPicture)
            ?.let { previewOf(context.contentResolver, it.uri, PICTURE_PX) }
    }
}
