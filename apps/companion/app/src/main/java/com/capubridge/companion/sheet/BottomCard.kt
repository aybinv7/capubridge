package com.capubridge.companion.sheet

import android.view.View
import android.view.animation.PathInterpolator
import android.widget.FrameLayout

/** How the cards at the bottom of the screen sit and move: [outside] fills it, [card] is on it. */
class BottomCard(outside: View, private val card: View, onOutside: () -> Unit) {
    init {
        outside.setOnClickListener { onOutside() }
        outside.fitAroundSystemBars()
        limitWidth()
    }

    fun rise() {
        card.alpha = 0f
        card.translationY = card.dp(RISE_DP)
        card.animate().alpha(1f).translationY(0f).setDuration(RISE_MS).setInterpolator(SETTLE)
    }

    private fun limitWidth() {
        val widest = card.dp(MAX_WIDTH_DP).toInt()
        if (card.resources.displayMetrics.widthPixels <= widest) return
        card.layoutParams = (card.layoutParams as FrameLayout.LayoutParams).apply { width = widest }
    }

    @Suppress("DEPRECATION")
    private fun View.fitAroundSystemBars() {
        systemUiVisibility =
            View.SYSTEM_UI_FLAG_LAYOUT_STABLE or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
        setOnApplyWindowInsetsListener { view, insets ->
            view.setPadding(
                insets.systemWindowInsetLeft,
                insets.systemWindowInsetTop,
                insets.systemWindowInsetRight,
                insets.systemWindowInsetBottom,
            )
            insets
        }
    }

    companion object {
        val SETTLE = PathInterpolator(0.2f, 1f, 0.3f, 1f)
        private const val RISE_DP = 48f
        private const val RISE_MS = 260L
        private const val MAX_WIDTH_DP = 460f
    }
}
