package com.capubridge.companion.sheet

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.widget.Toast
import com.capubridge.companion.R
import com.capubridge.companion.receive.Autostart
import com.capubridge.companion.receive.PreferencesAllowedComputers
import com.capubridge.companion.share.IntentReader
import com.capubridge.companion.share.ShareState
import com.capubridge.companion.transfer.RunningShare
import com.capubridge.companion.transfer.TransferService
import com.capubridge.companion.transfer.runningShare
import kotlin.concurrent.thread

/**
 * What opens when Capubridge is picked in the share menu. The app has no other screen. Closing
 * the sheet while files are moving leaves them to [TransferService].
 */
class ShareActivity : Activity() {
    private lateinit var sheet: ShareSheet
    private var share: RunningShare? = null
    private var handedToService = false
    private var celebrated = false
    private var invitation: ReceivingInvitation? = null
    private var autostart: Autostart? = null
    private val watcher: (ShareState) -> Unit = ::follow

    private val farewell = Runnable(::finish)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) {
            if (!begin()) finish()
            return
        }
        val earlier = RunningShare.current
        if (earlier == null) finish() else show(earlier)
    }

    /** Another share picked while this sheet is still open takes its place. */
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        val shown = getIntent()
        setIntent(intent)
        if (begin()) share?.watch(watcher) else setIntent(shown)
    }

    /** Starts sharing what [getIntent] holds. `false` while an earlier share is being sent. */
    private fun begin(): Boolean {
        val earlier = RunningShare.current
        if (earlier?.state?.inFlight == true) {
            Toast.makeText(this, R.string.still_sending, Toast.LENGTH_LONG).show()
            return false
        }
        earlier?.unwatch(watcher)
        earlier?.task?.close()
        val running = runningShare(this, intent)
        show(running)
        sheet.rise()
        running.start()
        return true
    }

    private fun show(running: RunningShare) {
        window.decorView.removeCallbacks(farewell)
        handedToService = false
        celebrated = false
        invitation = null
        autostart = null
        share = running
        sheet =
            ShareSheet(
                activity = this,
                onChoose = running.task::choose,
                onAction = ::act,
                onDecline = ::decline,
                onOutside = ::finish,
            )
        showPreview()
    }

    override fun onStart() {
        super.onStart()
        share?.watch(watcher)
    }

    override fun onStop() {
        share?.unwatch(watcher)
        super.onStop()
    }

    override fun onDestroy() {
        val running = share
        if (isFinishing && running != null && !running.state.inFlight) running.task.close()
        super.onDestroy()
    }

    private fun follow(state: ShareState) {
        if (state is ShareState.Closed) {
            finish()
            return
        }
        sheet.render(state)
        if (state.inFlight && !handedToService) {
            handedToService = true
            TransferService.start(this, IntentReader.uris(intent))
        }
        if (!state.inFlight) handedToService = false
        if (state is ShareState.Sent && state.delivered == state.offered && !celebrated) {
            celebrated = true
            sheet.handOff()
            invitation = ReceivingInvitation.of(this, state.computer)
            if (invitation == null) autostart = missingAutostart()
        }
        if (state is ShareState.Sent) invite()
    }

    /** Stays open the first time, so that the question is not missed. Later it only shows. */
    private fun invite() {
        if (autostart != null) {
            sheet.offerAutostart()
            return
        }
        val open = invitation
        open?.computer?.let(sheet::offerReceiving)
        if (open?.isNew != true && celebrated) leaveIn(if (open == null) FAREWELL_MS else GLANCE_MS)
    }

    private fun leaveIn(delayMs: Long) {
        window.decorView.removeCallbacks(farewell)
        window.decorView.postDelayed(farewell, delayMs)
    }

    private fun allow(open: ReceivingInvitation) {
        window.decorView.removeCallbacks(farewell)
        if (open.needsNotifications()) {
            requestPermissions(arrayOf(ReceivingInvitation.NOTIFICATIONS), ASK_NOTIFICATIONS)
        } else {
            startReceiving(open)
        }
    }

    /** Receiving works without notifications too; the files are then only in Downloads. */
    override fun onRequestPermissionsResult(code: Int, names: Array<String>, results: IntArray) {
        super.onRequestPermissionsResult(code, names, results)
        if (code == ASK_NOTIFICATIONS) invitation?.let(::startReceiving)
    }

    private fun startReceiving(open: ReceivingInvitation) {
        invitation = null
        open.accept()
        sheet.confirmReceiving(open.computer)
        autostart = missingAutostart()
        if (autostart == null) leaveIn(CONFIRM_MS) else sheet.offerAutostart()
    }

    private fun missingAutostart(): Autostart? {
        val receives = PreferencesAllowedComputers(this).all().isNotEmpty()
        return Autostart(this).takeIf { receives && it.isMissing }
    }

    private fun decline() {
        autostart?.leave() ?: invitation?.decline()
        finish()
    }

    private fun openAutostart(missing: Autostart) {
        missing.openSettings()
        finish()
    }

    private fun act() {
        val running = share ?: return
        val state = running.state
        val open = invitation
        val missing = autostart
        when {
            missing != null -> openAutostart(missing)
            open != null -> allow(open)
            state.inFlight -> running.task.change()
            state is ShareState.Stopped && state.trouble.canRetry -> running.task.retry()
            else -> finish()
        }
    }

    private fun showPreview() {
        val files = IntentReader.uris(intent)
        val first = files.firstOrNull()
        sheet.showIcon(if (first == null) R.drawable.ic_text else R.drawable.ic_file)
        if (first == null) return
        val shown = share
        thread(name = "preview") {
            val picture = previewOf(contentResolver, first) ?: return@thread
            runOnUiThread { if (!isDestroyed && !celebrated && share === shown) sheet.showPicture(picture) }
        }
    }

    private companion object {
        const val FAREWELL_MS = 1_500L
        const val GLANCE_MS = 4_000L
        const val CONFIRM_MS = 2_200L
        const val ASK_NOTIFICATIONS = 1
    }
}
