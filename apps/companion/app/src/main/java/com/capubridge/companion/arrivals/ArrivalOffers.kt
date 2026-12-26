package com.capubridge.companion.arrivals

import android.app.Activity
import com.capubridge.companion.R
import com.capubridge.companion.cable.Introduction
import com.capubridge.companion.receive.Autostart
import com.capubridge.companion.receive.PreferencesAllowedComputers
import com.capubridge.companion.sheet.ReceivingInvitation

/**
 * What it takes to receive without a cable from now on, asked where something just arrived. One
 * thing at a time, and never again after "not now".
 */
class ArrivalOffers(private val activity: Activity, private val row: OfferRow) {
    private val autostart = Autostart(activity)
    private var invitation: ReceivingInvitation? = null
    private var justAllowed: String? = null

    /** [introduction] comes along when a computer opened the card over the cable. */
    fun show(introduction: String?) {
        val computer = introduction?.let { Introduction.read(activity, it) }
        if (computer != null) invitation = ReceivingInvitation.of(activity, computer)
        render()
    }

    fun render() {
        val open = invitation?.takeIf(ReceivingInvitation::isNew)
        val allowed = justAllowed
        when {
            open != null -> {
                val question = activity.getString(R.string.allow_over_wifi, open.computer.name)
                row.ask(question, R.string.allow, { allow(open) }, { decline(open) })
            }
            receives() && autostart.isMissing ->
                row.ask(
                    activity.getString(R.string.autostart_detail),
                    R.string.turn_on_autostart,
                    autostart::openSettings,
                    ::leaveAutostart,
                )
            allowed != null -> row.confirm(activity.getString(R.string.allowed, allowed))
            else -> row.hide()
        }
    }

    fun answered(permission: Int) {
        if (permission == ASK_NOTIFICATIONS) invitation?.let(::startReceiving)
    }

    private fun receives() = PreferencesAllowedComputers(activity).all().isNotEmpty()

    private fun allow(open: ReceivingInvitation) {
        if (open.needsNotifications()) {
            activity.requestPermissions(arrayOf(ReceivingInvitation.NOTIFICATIONS), ASK_NOTIFICATIONS)
        } else {
            startReceiving(open)
        }
    }

    private fun startReceiving(open: ReceivingInvitation) {
        invitation = null
        justAllowed = open.computer.name
        open.accept()
        render()
    }

    private fun decline(open: ReceivingInvitation) {
        invitation = null
        open.decline()
        render()
    }

    private fun leaveAutostart() {
        autostart.leave()
        render()
    }

    private companion object {
        const val ASK_NOTIFICATIONS = 1
    }
}
