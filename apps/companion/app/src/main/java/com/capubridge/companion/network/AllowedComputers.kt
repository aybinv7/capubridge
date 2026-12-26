package com.capubridge.companion.network

/** The computers that may put files on this phone without asking each time. */
interface AllowedComputers {
    fun all(): List<Computer>

    fun find(fingerprint: String): Computer? =
        all().find { it.fingerprint.equals(fingerprint, ignoreCase = true) }

    /** Allows [computer], or notes where it is now. */
    fun keep(computer: Computer)

    fun clear()
}
