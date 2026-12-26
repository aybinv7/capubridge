package com.capubridge.companion.receive

import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import com.capubridge.companion.identity.PhoneIdentity
import com.capubridge.companion.network.Computer
import com.capubridge.companion.network.ComputerFinder
import com.capubridge.companion.network.ComputerSearch
import com.capubridge.companion.network.DeviceIdentity
import com.capubridge.companion.network.HttpsComputerLink
import com.capubridge.companion.network.LocalNetwork
import com.capubridge.companion.network.ThisPhone
import java.io.IOException
import java.util.logging.Level
import java.util.logging.Logger
import kotlin.concurrent.thread

/** Lets the allowed computers reach this phone while nobody is using the app. */
class ReceivingService : Service() {
    private val main = Handler(Looper.getMainLooper())
    private lateinit var allowed: PreferencesAllowedComputers
    private var running: Running? = null
    private var opening = false
    private var moving: PhoneDesk.Moving? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        allowed = PreferencesAllowedComputers(this)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (!showInForeground()) return START_NOT_STICKY
        when (intent?.action) {
            ACTION_TURN_OFF -> return turnOff()
            ACTION_STOP_SHARE -> moving?.stop?.invoke()
        }
        if (allowed.all().isEmpty()) {
            stopSelf()
            return START_NOT_STICKY
        }
        running?.introductions?.soon() ?: open()
        return START_STICKY
    }

    override fun onDestroy() {
        running?.close()
        running = null
        main.removeCallbacksAndMessages(null)
        super.onDestroy()
    }

    private fun open() {
        if (opening) return
        opening = true
        thread(name = "open-receiving") {
            val opened =
                try {
                    Running(this, allowed, PhoneDesk(applicationContext, ::follow))
                } catch (cause: Exception) {
                    log.log(Level.SEVERE, "receiving could not start", cause)
                    null
                }
            main.post { opened(opened) }
        }
    }

    private fun opened(next: Running?) {
        opening = false
        running = next
        if (next == null) stopSelf() else next.introductions.soon()
    }

    /** The computers are told, so that they no longer offer to send here. */
    private fun turnOff(): Int {
        val computers = allowed.all()
        allowed.clear()
        val open = running
        running = null
        thread(name = "turn-off") {
            open?.sayGoodbye(computers)
            open?.close()
            main.post(::stopSelf)
        }
        return START_NOT_STICKY
    }

    private fun follow(next: PhoneDesk.Moving?) {
        moving = next
        if (running == null) return
        getSystemService(NotificationManager::class.java).notify(ReceivingNotification.ID, notification())
    }

    private fun notification() =
        ReceivingNotification.build(this, allowed.all().map(Computer::name), moving)

    /** `false` when Android does not allow it now; it is tried again at the next start. */
    private fun showInForeground(): Boolean =
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                val type = ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE
                startForeground(ReceivingNotification.ID, notification(), type)
            } else {
                startForeground(ReceivingNotification.ID, notification())
            }
            true
        } catch (cause: RuntimeException) {
            log.log(Level.WARNING, "receiving may not start now", cause)
            stopSelf()
            false
        }

    /** The parts that work together while receiving is on. */
    private class Running(
        context: Context,
        allowed: PreferencesAllowedComputers,
        desk: PhoneDesk,
    ) {
        private val network = LocalNetwork(context)
        private val identity: DeviceIdentity = PhoneIdentity.load()
        private val phone: ThisPhone = PhoneIdentity.describe(context, identity)
        private val server =
            network.onEveryNetwork {
                ReceivingServer(identity, phone, allowed, DownloadsInbox(context.contentResolver), desk)
            }
        private val here = phone.copy(receivesAt = server.port)
        private val search = ComputerSearch { lastSeenAt, keepLooking, onFound ->
            network.use()
            ComputerFinder(here, interfaces = network::interfaces).run(lastSeenAt, keepLooking, onFound)
        }
        val introductions =
            Introductions(search, allowed, { HttpsComputerLink(identity, here, it).use(::introduce) })
        private val changes =
            PhoneChanges(context, { introductions.soon(NETWORK_SETTLES_MS) }, introductions::ifStale)

        init {
            server.start()
        }

        fun sayGoodbye(computers: List<Computer>) {
            for (computer in computers) {
                try {
                    HttpsComputerLink(identity, phone, computer).use(::introduce)
                } catch (cause: IOException) {
                    log.log(Level.INFO, "a computer could not be told: ${cause.message}")
                }
            }
        }

        fun close() {
            changes.close()
            introductions.close()
            server.close()
        }

        private fun introduce(link: HttpsComputerLink) = link.introduce()
    }

    companion object {
        const val ACTION_TURN_OFF = "com.capubridge.companion.TURN_OFF"
        const val ACTION_STOP_SHARE = "com.capubridge.companion.STOP_SHARE"
        private const val NETWORK_SETTLES_MS = 1_500L
        private val log: Logger = Logger.getLogger("Capubridge")

        /** Saving files for other apps to see needs no permission from Android 10 on. */
        val isSupported: Boolean
            get() = Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q

        fun start(context: Context) {
            context.startForegroundService(Intent(context, ReceivingService::class.java))
        }
    }
}
