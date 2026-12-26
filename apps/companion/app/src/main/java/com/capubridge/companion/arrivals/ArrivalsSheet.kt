package com.capubridge.companion.arrivals

import android.app.Activity
import android.text.format.Formatter
import android.widget.ImageView
import android.widget.ListView
import android.widget.TextView
import com.capubridge.companion.R
import com.capubridge.companion.sheet.BottomCard
import com.capubridge.companion.sheet.Tile
import com.capubridge.companion.sheet.showIf

/** The card that shows what arrived. One picture is shown large, several things as a list. */
class ArrivalsSheet(
    private val activity: Activity,
    private val thumbnails: Thumbnails,
    private val onOpen: (ArrivedItem) -> Unit,
    onAction: () -> Unit,
    onOutside: () -> Unit,
) {
    private val card: BottomCard
    private val title: TextView
    private val detail: TextView
    private val picture: ImageView
    private val list: ListView
    private val text: TextView
    private val action: TextView
    private val rows = ArrivalRows(activity, thumbnails)

    init {
        activity.setContentView(R.layout.arrivals_sheet)
        card =
            BottomCard(activity.findViewById(R.id.outside), activity.findViewById(R.id.sheet), onOutside)
        title = activity.findViewById(R.id.title)
        detail = activity.findViewById(R.id.detail)
        picture = activity.findViewById(R.id.picture)
        list = activity.findViewById(R.id.items)
        text = activity.findViewById(R.id.text)
        action = activity.findViewById(R.id.action)
        list.adapter = rows
        list.setOnItemClickListener { _, _, position, _ -> onOpen(rows.getItem(position)) }
        action.setOnClickListener { onAction() }
    }

    fun rise() = card.rise()

    fun render(arrival: Arrival, items: List<ArrivedItem>) {
        title.text = ArrivalCopy.title(activity, arrival)
        detail.showIf(arrival.text == null)
        detail.setText(R.string.in_downloads)
        text.showIf(arrival.text != null)
        text.text = arrival.text
        rows.show(items)
        action.setText(actionFor(arrival, items))
        val only = items.singleOrNull() as? ArrivedItem.File
        val stored = only?.stored?.takeIf(StoredFile::hasPicture)
        if (stored == null) {
            picture.showIf(false)
            list.showIf(items.isNotEmpty())
        } else {
            showLarge(only, stored)
        }
    }

    /** The picture takes the place of its line in the list once it is there. */
    private fun showLarge(only: ArrivedItem, stored: StoredFile) {
        picture.setOnClickListener { onOpen(only) }
        picture.contentDescription = only.name
        thumbnails.load(picture, stored, LARGE_PX) {
            Tile.picture(picture, it)
            picture.showIf(true)
            list.showIf(false)
            val size = Formatter.formatShortFileSize(activity, stored.size)
            detail.text = activity.getString(R.string.name_and_size, only.name, size)
        }
    }

    private fun actionFor(arrival: Arrival, items: List<ArrivedItem>): Int =
        when {
            arrival.text != null ->
                if (linkIn(arrival.text) != null) R.string.open_link else R.string.copy
            items.size == 1 && arrival.more == 0 -> R.string.open
            else -> R.string.open_downloads
        }

    private companion object {
        const val LARGE_PX = 1024
    }
}
