package com.capubridge.companion.arrivals

import android.content.Context
import android.content.Intent
import org.json.JSONArray
import org.json.JSONException

/**
 * How an arrival is handed to its card. Capubridge writes the same extras over the cable, see
 * `device_send/arrival_card.rs`.
 */
object ArrivalIntent {
    private const val COMPUTER = "computer"
    private const val FILES = "files"
    private const val FOLDERS = "folders"
    private const val MORE = "more"
    private const val TEXT = "text"
    private const val MAX_TEXT = 100_000

    fun of(context: Context, arrival: Arrival): Intent =
        Intent(context, ArrivalsActivity::class.java)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            .putExtra(COMPUTER, arrival.computer)
            .putExtra(FILES, JSONArray(arrival.files).toString())
            .putExtra(FOLDERS, JSONArray(arrival.folders).toString())
            .putExtra(MORE, arrival.more)
            .putExtra(TEXT, arrival.text?.take(MAX_TEXT))

    fun read(intent: Intent): Arrival? =
        Arrival(
                computer = intent.getStringExtra(COMPUTER)?.ifBlank { null },
                files = names(intent.getStringExtra(FILES)),
                folders = names(intent.getStringExtra(FOLDERS)),
                more = intent.getIntExtra(MORE, 0).coerceAtLeast(0),
                text = intent.getStringExtra(TEXT),
            )
            .takeUnless(Arrival::isEmpty)

    private fun names(json: String?): List<String> =
        try {
            val names = JSONArray(json ?: "[]")
            List(minOf(names.length(), Arrival.MAX_LISTED), names::getString)
        } catch (_: JSONException) {
            emptyList()
        }
}
