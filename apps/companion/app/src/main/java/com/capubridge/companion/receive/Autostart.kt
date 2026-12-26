package com.capubridge.companion.receive

import android.app.AppOpsManager
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Process
import android.provider.Settings
import java.util.logging.Level
import java.util.logging.Logger

/**
 * Xiaomi phones do not let an app start by itself, not after a restart and not after the phone
 * was tidied up, until its owner switches that on. No other app can switch it on for them.
 */
class Autostart(private val context: Context) {
    private val answers = context.getSharedPreferences("autostart", Context.MODE_PRIVATE)

    /** Whether receiving ends with the next restart, and its owner has not said to leave it so. */
    val isMissing: Boolean
        get() =
            Build.MANUFACTURER.equals("Xiaomi", ignoreCase = true) &&
                !answers.getBoolean(LEFT, false) &&
                isOn() != true

    fun leave() {
        answers.edit().putBoolean(LEFT, true).apply()
    }

    fun openSettings() {
        val list = Intent().setComponent(ComponentName(SECURITY_APP, AUTOSTART_LIST))
        val thisApp =
            Intent(
                Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                Uri.fromParts("package", context.packageName, null),
            )
        if (!open(list)) open(thisApp)
        if (isOn() == null) leave()
    }

    private fun open(page: Intent): Boolean =
        try {
            context.startActivity(page)
            true
        } catch (_: ActivityNotFoundException) {
            false
        } catch (cause: SecurityException) {
            log.log(Level.INFO, "a settings page is closed to apps", cause)
            false
        }

    /** `null` when this version of the system does not say. */
    private fun isOn(): Boolean? =
        try {
            val number = Int::class.javaPrimitiveType
            val check =
                AppOpsManager::class.java.getMethod("checkOpNoThrow", number, number, String::class.java)
            val answer =
                check.invoke(
                    context.getSystemService(AppOpsManager::class.java),
                    START_BY_ITSELF,
                    Process.myUid(),
                    context.packageName,
                )
            answer == AppOpsManager.MODE_ALLOWED
        } catch (cause: ReflectiveOperationException) {
            log.log(Level.INFO, "the phone does not say whether apps may start", cause)
            null
        }

    private companion object {
        const val LEFT = "left"
        const val START_BY_ITSELF = 10008
        const val SECURITY_APP = "com.miui.securitycenter"
        const val AUTOSTART_LIST =
            "com.miui.permcenter.autostart.AutoStartManagementActivity"
        val log: Logger = Logger.getLogger("Capubridge")
    }
}
