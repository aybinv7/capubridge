package com.capubridge.companion.receive

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import com.capubridge.companion.arrivals.Arrival
import com.capubridge.companion.arrivals.ArrivalNotification

/** Keeps the phone awake while files arrive, then says what came. */
class PhoneDesk(
    private val context: Context,
    private val onMoving: (Moving?) -> Unit,
) : ReceivingDesk {
    /** Files on their way, as the notification shows them. */
    class Moving(val computer: String, val received: Long, val total: Long, val stop: () -> Unit)

    private val main = Handler(Looper.getMainLooper())
    private val awake =
        context
            .getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "capubridge:receiving")
            .apply { setReferenceCounted(false) }

    @Volatile private var stopSharing: () -> Unit = {}

    override fun started(computer: String, stop: () -> Unit) {
        stopSharing = stop
        progress(computer, 0, 0)
    }

    override fun progress(computer: String, received: Long, total: Long) {
        awake.acquire(AWAKE_MS)
        val moving = Moving(computer, received, total, stopSharing)
        main.post { onMoving(moving) }
    }

    override fun finished(arrival: Arrival?) {
        if (awake.isHeld) awake.release()
        main.post { onMoving(null) }
        if (arrival != null) ArrivalNotification.show(context, arrival)
    }

    override fun text(arrival: Arrival) {
        main.post {
            val clip = ClipData.newPlainText(arrival.computer, arrival.text)
            context.getSystemService(ClipboardManager::class.java).setPrimaryClip(clip)
        }
        ArrivalNotification.show(context, arrival)
    }

    private companion object {
        const val AWAKE_MS = 60_000L
    }
}
