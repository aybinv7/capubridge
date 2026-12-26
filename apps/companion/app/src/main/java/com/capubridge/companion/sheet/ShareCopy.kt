package com.capubridge.companion.sheet

import android.content.Context
import android.text.format.Formatter
import com.capubridge.companion.R
import com.capubridge.companion.share.ShareState
import com.capubridge.companion.share.Trouble

/** The words for every state, shared by the sheet, the notification and the closing message. */
object ShareCopy {
    fun title(context: Context, state: ShareState): String =
        when (state) {
            ShareState.Reading -> context.getString(R.string.reading)
            ShareState.Closed -> context.getString(R.string.app_name)
            is ShareState.Looking ->
                context.getString(
                    when {
                        state.found.isNotEmpty() -> R.string.choose
                        state.patient -> R.string.not_found
                        else -> R.string.looking
                    }
                )
            is ShareState.Waiting -> context.getString(R.string.sending, state.computer.name)
            is ShareState.Sending -> context.getString(R.string.sending, state.computer.name)
            is ShareState.Sent ->
                if (state.delivered < state.offered) {
                    context.getString(R.string.sent_some, state.delivered, state.offered)
                } else {
                    context.getString(R.string.sent, state.computer.name)
                }
            is ShareState.Stopped ->
                context.getString(titleOf(state.trouble), state.computer?.name.orEmpty())
        }

    fun detail(context: Context, state: ShareState): String? =
        when (state) {
            ShareState.Reading,
            ShareState.Closed -> null
            is ShareState.Looking ->
                context.getString(
                    when {
                        state.found.isNotEmpty() -> R.string.choose_detail
                        state.patient -> R.string.not_found_detail
                        else -> R.string.looking_detail
                    }
                )
            is ShareState.Waiting -> context.getString(R.string.waiting_detail)
            is ShareState.Sending ->
                context.getString(
                    R.string.sending_detail,
                    Formatter.formatShortFileSize(context, state.sent),
                    Formatter.formatShortFileSize(context, state.total),
                )
            is ShareState.Sent ->
                if (state.delivered < state.offered) context.getString(R.string.sent_some_detail)
                else null
            is ShareState.Stopped -> detailOf(state.trouble)?.let(context::getString)
        }

    private fun titleOf(trouble: Trouble): Int =
        when (trouble) {
            Trouble.NOTHING_SHARED -> R.string.nothing_shared
            Trouble.TOO_MANY -> R.string.too_many
            Trouble.UNREADABLE -> R.string.unreadable
            Trouble.NO_NETWORK -> R.string.no_network
            Trouble.DECLINED -> R.string.declined
            Trouble.BUSY -> R.string.busy
            Trouble.LOST -> R.string.lost
            Trouble.OTHER_COMPUTER -> R.string.other_computer
            Trouble.BROKEN -> R.string.broken
        }

    private fun detailOf(trouble: Trouble): Int? =
        when (trouble) {
            Trouble.NOTHING_SHARED,
            Trouble.BROKEN,
            Trouble.DECLINED -> null
            Trouble.TOO_MANY -> R.string.too_many_detail
            Trouble.UNREADABLE -> R.string.unreadable_detail
            Trouble.NO_NETWORK -> R.string.no_network_detail
            Trouble.BUSY -> R.string.busy_detail
            Trouble.LOST -> R.string.lost_detail
            Trouble.OTHER_COMPUTER -> R.string.other_computer_detail
        }
}
