package com.capubridge.companion.sheet

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import com.capubridge.companion.network.Computer
import com.capubridge.companion.receive.PreferencesAllowedComputers
import com.capubridge.companion.receive.ReceivingService

/** The question whether [computer], which this phone just shared with, may send to it freely. */
class ReceivingInvitation
private constructor(private val context: Context, val computer: Computer) {
    private val answers = answersOf(context)

    /** `false` once the person said "not now" about this computer. */
    val isNew: Boolean = !answers.getBoolean(computer.fingerprint, false)

    fun needsNotifications(): Boolean =
        Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            context.checkSelfPermission(NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED

    fun accept() {
        PreferencesAllowedComputers(context).keep(computer)
        ReceivingService.start(context)
    }

    fun decline() {
        answers.edit().putBoolean(computer.fingerprint, true).apply()
    }

    companion object {
        const val NOTIFICATIONS = Manifest.permission.POST_NOTIFICATIONS

        /** `null` when there is nothing to ask, for example because it is allowed already. */
        fun of(context: Context, computer: Computer): ReceivingInvitation? {
            val known = PreferencesAllowedComputers(context).find(computer.fingerprint) != null
            if (known || !ReceivingService.isSupported) return null
            return ReceivingInvitation(context, computer)
        }

        private fun answersOf(context: Context) =
            context.getSharedPreferences("invitations", Context.MODE_PRIVATE)
    }
}
