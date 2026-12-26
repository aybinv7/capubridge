package com.capubridge.companion.arrivals

import android.net.Uri

private val WEB_ADDRESS = Regex("https?://\\S+", RegexOption.IGNORE_CASE)

/** The web address a text consists of, or `null` when it says anything else. */
fun linkIn(text: String): Uri? =
    text.trim().takeIf(WEB_ADDRESS::matches)?.let(Uri::parse)
