package com.capubridge.companion.sheet

import android.app.Activity
import android.graphics.Bitmap
import android.view.View
import android.view.ViewGroup
import android.view.animation.PathInterpolator
import android.widget.ImageView
import android.widget.ProgressBar
import android.widget.TextView
import com.capubridge.companion.R
import com.capubridge.companion.network.Computer
import com.capubridge.companion.share.ShareState

/** The small card at the bottom of the screen. */
class ShareSheet(
    private val activity: Activity,
    private val onChoose: (Computer) -> Unit,
    private val onAction: () -> Unit,
    onDecline: () -> Unit,
    onOutside: () -> Unit,
) {
    private val sheet: View
    private val preview: ImageView
    private val title: TextView
    private val detail: TextView
    private val progress: ProgressBar
    private val choices: View
    private val computers: ViewGroup
    private val action: TextView
    private val decline: TextView
    private val card: BottomCard
    private var listed = emptyList<Computer>()

    init {
        activity.setContentView(R.layout.share_sheet)
        sheet = activity.findViewById(R.id.sheet)
        preview = activity.findViewById(R.id.preview)
        title = activity.findViewById(R.id.title)
        detail = activity.findViewById(R.id.detail)
        progress = activity.findViewById(R.id.progress)
        choices = activity.findViewById(R.id.choices)
        computers = activity.findViewById(R.id.computers)
        action = activity.findViewById(R.id.action)
        decline = activity.findViewById(R.id.decline)
        action.setOnClickListener { onAction() }
        decline.setOnClickListener { onDecline() }
        card = BottomCard(activity.findViewById(R.id.outside), sheet, onOutside)
    }

    fun rise() = card.rise()

    fun render(state: ShareState) {
        decline.visibility = View.GONE
        title.text = ShareCopy.title(activity, state)
        val explanation = ShareCopy.detail(activity, state)
        detail.text = explanation
        detail.showIf(explanation != null)
        list((state as? ShareState.Looking)?.found.orEmpty())
        progress.showIf(state is ShareState.Sending)
        if (state is ShareState.Sending && state.total > 0) {
            progress.setProgress((state.sent * progress.max / state.total).toInt(), true)
        }
        val done = state is ShareState.Sent && state.delivered == state.offered
        action.showIf(!done)
        action.setText(
            when {
                state is ShareState.Stopped && state.trouble.canRetry -> R.string.retry
                state is ShareState.Stopped || state is ShareState.Sent -> R.string.close
                else -> R.string.cancel
            }
        )
    }

    /** Asks whether the computer that just got something may send here as well. */
    fun offerReceiving(computer: Computer) {
        detail.text = activity.getString(R.string.allow_detail, computer.name)
        detail.showIf(true)
        action.text = activity.getString(R.string.allow)
        action.showIf(true)
        decline.showIf(true)
    }

    /** Says what is left to do for receiving to go on after the phone was restarted. */
    fun offerAutostart() {
        detail.text = activity.getString(R.string.autostart_detail)
        detail.showIf(true)
        action.text = activity.getString(R.string.turn_on_autostart)
        action.showIf(true)
        decline.showIf(true)
    }

    fun confirmReceiving(computer: Computer) {
        title.text = activity.getString(R.string.allowed, computer.name)
        detail.text = activity.getString(R.string.allowed_detail)
        action.showIf(false)
        decline.showIf(false)
    }

    fun showIcon(icon: Int) = Tile.icon(preview, icon)

    fun showPicture(picture: Bitmap) = Tile.picture(preview, picture)

    /** The thing leaves the phone here and arrives in Capubridge, then a tick takes its place. */
    fun handOff() {
        preview
            .animate()
            .translationY(-preview.dp(FLIGHT_DP))
            .scaleX(FLIGHT_SCALE)
            .scaleY(FLIGHT_SCALE)
            .alpha(0f)
            .setDuration(FLIGHT_MS)
            .setInterpolator(GLIDE)
            .withEndAction(::tick)
    }

    private fun tick() {
        preview.translationY = 0f
        Tile.icon(preview, R.drawable.ic_check)
        preview.imageTintList = activity.getColorStateList(R.color.ink)
        preview
            .animate()
            .scaleX(1f)
            .scaleY(1f)
            .alpha(1f)
            .setDuration(TICK_MS)
            .setInterpolator(BottomCard.SETTLE)
    }

    private fun list(found: List<Computer>) {
        choices.showIf(found.isNotEmpty())
        if (found == listed) return
        listed = found
        computers.removeAllViews()
        for (computer in found) {
            val row =
                activity.layoutInflater.inflate(R.layout.computer_row, computers, false) as TextView
            row.text = computer.name
            row.setOnClickListener { onChoose(computer) }
            computers.addView(row)
        }
    }

    private companion object {
        const val FLIGHT_DP = 260f
        const val FLIGHT_SCALE = 0.6f
        const val FLIGHT_MS = 420L
        const val TICK_MS = 180L
        val GLIDE = PathInterpolator(0.32f, 0.72f, 0f, 1f)
    }
}
