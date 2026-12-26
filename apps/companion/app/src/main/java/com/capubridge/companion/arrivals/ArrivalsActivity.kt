package com.capubridge.companion.arrivals

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Intent
import android.database.ContentObserver
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.widget.Toast
import com.capubridge.companion.R
import java.util.concurrent.Executors

/**
 * Shows what a computer just sent, ready to be opened. Capubridge starts it over the cable, and
 * the notification of a Wi-Fi arrival opens it too.
 */
class ArrivalsActivity : Activity() {
    private lateinit var sheet: ArrivalsSheet
    private lateinit var thumbnails: Thumbnails
    private lateinit var downloads: Downloads
    private lateinit var offers: ArrivalOffers
    private val opener = Opener(this)
    private val main = Handler(Looper.getMainLooper())
    private val lookups = Executors.newSingleThreadExecutor()
    private var arrival: Arrival? = null
    private var stored = emptyMap<String, StoredFile>()
    private var openWhenReady: String? = null
    private var watching = false

    private val lookAgain = Runnable(::look)
    private val changes =
        object : ContentObserver(main) {
            override fun onChange(selfChange: Boolean) {
                main.removeCallbacks(lookAgain)
                main.postDelayed(lookAgain, SETTLE_MS)
            }
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val first = ArrivalIntent.read(intent)
        if (first == null) {
            finish()
            return
        }
        downloads = Downloads(contentResolver)
        thumbnails = Thumbnails(contentResolver)
        sheet = ArrivalsSheet(this, thumbnails, ::open, ::act, ::finish)
        offers = ArrivalOffers(this, OfferRow(this))
        if (savedInstanceState == null) sheet.rise()
        show(first)
        offers.show(intent.getStringExtra(INTRODUCTION))
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        val next = ArrivalIntent.read(intent) ?: return
        setIntent(intent)
        show(arrival?.let(next::over) ?: next)
        offers.show(intent.getStringExtra(INTRODUCTION))
    }

    /** Back from the settings, where a question may have been answered. */
    override fun onResume() {
        super.onResume()
        if (::offers.isInitialized) offers.render()
    }

    override fun onRequestPermissionsResult(code: Int, names: Array<String>, results: IntArray) {
        super.onRequestPermissionsResult(code, names, results)
        offers.answered(code)
    }

    override fun onDestroy() {
        stopWatching()
        main.removeCallbacksAndMessages(null)
        lookups.shutdownNow()
        if (::thumbnails.isInitialized) thumbnails.close()
        super.onDestroy()
    }

    private fun show(next: Arrival) {
        arrival = next
        render()
        if (next.files.isEmpty()) return
        if (!watching) {
            watching = true
            contentResolver.registerContentObserver(Downloads.EVERYTHING, true, changes)
        }
        look()
    }

    private fun render() {
        val shown = arrival ?: return
        sheet.render(shown, itemsOf(shown))
    }

    private fun itemsOf(shown: Arrival): List<ArrivedItem> =
        shown.folders.map(ArrivedItem::Folder) +
            shown.files.map { ArrivedItem.File(it, stored[it]) }

    private fun look() {
        val names = arrival?.files ?: return
        lookups.execute {
            val found = downloads.find(names)
            main.post { update(found) }
        }
    }

    private fun update(found: Map<String, StoredFile>) {
        if (isDestroyed) return
        stored = stored + found
        render()
        openWhenReady?.let(stored::get)?.let {
            openWhenReady = null
            open(it)
        }
        if (arrival?.files.orEmpty().all(stored::containsKey)) stopWatching()
    }

    private fun stopWatching() {
        if (!watching) return
        watching = false
        contentResolver.unregisterContentObserver(changes)
    }

    private fun open(item: ArrivedItem) {
        when (item) {
            is ArrivedItem.Folder -> leaveIf(opener.openFolder(item.name))
            is ArrivedItem.File -> item.stored?.let(::open) ?: waitFor(item.name)
        }
    }

    private fun open(file: StoredFile) {
        if (opener.open(file)) return
        Toast.makeText(this, R.string.no_app, Toast.LENGTH_LONG).show()
        opener.openDownloads()
    }

    /** Tapped before Android handed the file over. Past the wait, Downloads has it for sure. */
    private fun waitFor(name: String) {
        openWhenReady = name
        main.postDelayed(
            {
                if (openWhenReady == name) {
                    openWhenReady = null
                    leaveIf(opener.openDownloads())
                }
            },
            PATIENCE_MS,
        )
    }

    private fun act() {
        val shown = arrival ?: return
        val text = shown.text
        val only = itemsOf(shown).singleOrNull()?.takeIf { shown.more == 0 }
        when {
            text != null -> leaveIf(linkIn(text)?.let(opener::openLink) ?: copy(text))
            only != null -> open(only)
            else -> leaveIf(opener.openDownloads())
        }
    }

    private fun copy(text: String): Boolean {
        getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText(null, text))
        return true
    }

    private fun leaveIf(done: Boolean) {
        if (done) finish()
    }

    private companion object {
        const val INTRODUCTION = "introduction"
        const val SETTLE_MS = 120L
        const val PATIENCE_MS = 2_500L
    }
}
