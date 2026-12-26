package com.capubridge.companion.sheet

import android.graphics.Bitmap
import android.graphics.Outline
import android.view.View
import android.view.ViewOutlineProvider
import android.widget.ImageView
import com.capubridge.companion.R

/** The rounded square that stands for a file: an icon, or its picture once there is one. */
object Tile {
    private const val RADIUS_DP = 12f
    private const val PADDING_DP = 14f

    fun icon(view: ImageView, icon: Int) {
        val padding = view.dp(PADDING_DP).toInt()
        view.setPadding(padding, padding, padding, padding)
        view.imageTintList = view.context.getColorStateList(R.color.ink_muted)
        view.scaleType = ImageView.ScaleType.FIT_CENTER
        view.clipToOutline = false
        view.setImageResource(icon)
    }

    fun picture(view: ImageView, picture: Bitmap) {
        view.imageTintList = null
        view.setPadding(0, 0, 0, 0)
        view.scaleType = ImageView.ScaleType.CENTER_CROP
        view.clipToOutline = true
        view.outlineProvider = Rounded
        view.setImageBitmap(picture)
    }

    private object Rounded : ViewOutlineProvider() {
        override fun getOutline(view: View, outline: Outline) {
            outline.setRoundRect(0, 0, view.width, view.height, view.dp(RADIUS_DP))
        }
    }
}

internal fun View.dp(value: Float): Float = value * resources.displayMetrics.density

internal fun View.showIf(shown: Boolean) {
    visibility = if (shown) View.VISIBLE else View.GONE
}
