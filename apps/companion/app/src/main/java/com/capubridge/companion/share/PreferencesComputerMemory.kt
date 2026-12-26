package com.capubridge.companion.share

import android.content.Context
import com.capubridge.companion.network.Computer
import java.net.InetAddress

/** Remembers the last computer in this app's private storage. */
class PreferencesComputerMemory(context: Context) : ComputerMemory {
    private val stored = context.getSharedPreferences("computer", Context.MODE_PRIVATE)

    override fun last(): Computer? {
        val name = stored.getString(NAME, null) ?: return null
        val address = stored.getString(ADDRESS, null) ?: return null
        val fingerprint = stored.getString(FINGERPRINT, null) ?: return null
        return Computer(name, InetAddress.getByName(address), stored.getInt(PORT, 0), fingerprint)
    }

    override fun keep(computer: Computer) {
        stored.edit()
            .putString(NAME, computer.name)
            .putString(ADDRESS, computer.address.hostAddress)
            .putInt(PORT, computer.port)
            .putString(FINGERPRINT, computer.fingerprint)
            .apply()
    }

    private companion object {
        const val NAME = "name"
        const val ADDRESS = "address"
        const val PORT = "port"
        const val FINGERPRINT = "fingerprint"
    }
}
