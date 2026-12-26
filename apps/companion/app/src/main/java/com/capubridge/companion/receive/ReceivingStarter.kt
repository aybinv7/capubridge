package com.capubridge.companion.receive

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import java.util.logging.Level
import java.util.logging.Logger

/** Goes on receiving after the phone was restarted or this app was updated. */
class ReceivingStarter : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val expected =
            intent.action == Intent.ACTION_BOOT_COMPLETED ||
                intent.action == Intent.ACTION_MY_PACKAGE_REPLACED
        if (!expected || !ReceivingService.isSupported) return
        if (PreferencesAllowedComputers(context).all().isEmpty()) return
        try {
            ReceivingService.start(context)
        } catch (cause: IllegalStateException) {
            Logger.getLogger("Capubridge").log(Level.WARNING, "receiving may not start now", cause)
        }
    }
}
