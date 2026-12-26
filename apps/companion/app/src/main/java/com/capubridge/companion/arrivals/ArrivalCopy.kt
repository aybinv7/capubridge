package com.capubridge.companion.arrivals

import android.content.Context
import com.capubridge.companion.R

/** The words about an arrival, shared by its card and its notification. */
object ArrivalCopy {
    fun title(context: Context, arrival: Arrival): String {
        val computer = arrival.computer ?: context.getString(R.string.your_computer)
        if (arrival.text != null) return context.getString(R.string.copied_from, computer)
        val words = if (arrival.folders.isEmpty()) R.plurals.files_from else R.plurals.items_from
        return context.resources.getQuantityString(words, arrival.count, arrival.count, computer)
    }

    /** The first names, for one line of a notification. */
    fun names(arrival: Arrival): String =
        (arrival.folders + arrival.files).take(NAMES_IN_LINE).joinToString(", ")

    private const val NAMES_IN_LINE = 5
}
