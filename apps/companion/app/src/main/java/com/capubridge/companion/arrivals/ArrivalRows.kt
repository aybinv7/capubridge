package com.capubridge.companion.arrivals

import android.app.Activity
import android.text.format.Formatter
import android.view.View
import android.view.ViewGroup
import android.widget.BaseAdapter
import android.widget.ImageView
import android.widget.TextView
import com.capubridge.companion.R
import com.capubridge.companion.sheet.Tile

/** The list of what arrived. */
class ArrivalRows(private val activity: Activity, private val thumbnails: Thumbnails) :
    BaseAdapter() {
    private var items = emptyList<ArrivedItem>()

    fun show(next: List<ArrivedItem>) {
        if (next == items) return
        items = next
        notifyDataSetChanged()
    }

    override fun getCount() = items.size

    override fun getItem(position: Int) = items[position]

    override fun getItemId(position: Int) = position.toLong()

    override fun getView(position: Int, reused: View?, parent: ViewGroup): View {
        val row = reused ?: activity.layoutInflater.inflate(R.layout.arrival_row, parent, false)
        val item = items[position]
        row.findViewById<TextView>(R.id.name).text = item.name
        val stored = (item as? ArrivedItem.File)?.stored
        val size = row.findViewById<TextView>(R.id.size)
        size.visibility = if (stored == null) View.GONE else View.VISIBLE
        if (stored != null) size.text = Formatter.formatShortFileSize(activity, stored.size)
        showPicture(row.findViewById(R.id.preview), item, stored)
        return row
    }

    private fun showPicture(view: ImageView, item: ArrivedItem, stored: StoredFile?) {
        view.setTag(R.id.preview, null)
        Tile.icon(view, if (item is ArrivedItem.Folder) R.drawable.ic_folder else R.drawable.ic_file)
        if (stored?.hasPicture != true) return
        thumbnails.load(view, stored, THUMBNAIL_PX) { Tile.picture(view, it) }
    }

    private companion object {
        const val THUMBNAIL_PX = 192
    }
}
