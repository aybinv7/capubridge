package com.capubridge.companion.receive

import android.content.Context
import com.capubridge.companion.network.AllowedComputers
import com.capubridge.companion.network.Computer
import java.net.InetAddress
import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject

/** Keeps the allowed computers in this app's private storage. */
class PreferencesAllowedComputers(context: Context) : AllowedComputers {
    private val stored = context.getSharedPreferences("receiving", Context.MODE_PRIVATE)

    @Synchronized
    override fun all(): List<Computer> =
        try {
            val computers = JSONArray(stored.getString(COMPUTERS, "[]"))
            List(computers.length()) { read(computers.getJSONObject(it)) }
        } catch (_: JSONException) {
            emptyList()
        }

    @Synchronized
    override fun keep(computer: Computer) {
        write(listOf(computer) + all().filter { it.fingerprint != computer.fingerprint })
    }

    @Synchronized
    override fun clear() {
        write(emptyList())
    }

    private fun write(computers: List<Computer>) {
        val json = JSONArray()
        for (computer in computers) {
            json.put(
                JSONObject()
                    .put("name", computer.name)
                    .put("address", computer.address.hostAddress)
                    .put("port", computer.port)
                    .put("fingerprint", computer.fingerprint)
            )
        }
        stored.edit().putString(COMPUTERS, json.toString()).apply()
    }

    private fun read(computer: JSONObject) =
        Computer(
            computer.getString("name"),
            InetAddress.getByName(computer.getString("address")),
            computer.getInt("port"),
            computer.getString("fingerprint"),
        )

    private companion object {
        const val COMPUTERS = "computers"
    }
}
