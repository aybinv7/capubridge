package com.capubridge.companion.cable

import android.content.Context
import com.capubridge.companion.network.Computer
import com.capubridge.companion.network.LocalNetwork
import com.capubridge.companion.network.Wire
import java.net.InetAddress
import java.net.NetworkInterface

/**
 * How a computer with debugging access says who it is. Capubridge writes it, see
 * `phone_helper/introduction.rs`.
 */
object Introduction {
    fun read(context: Context, json: String): Computer? =
        read(json, LocalNetwork(context).interfaces().flatMap(::networksOf))

    /** The computer, at the address this phone reaches most directly. `null` without any. */
    internal fun read(json: String, networks: List<LocalRange>): Computer? {
        val addresses = Wire.readAddresses(json)
        val nearest = addresses.firstOrNull { address -> networks.any { address in it } }
        return (nearest ?: addresses.firstOrNull())?.let { Wire.readAnswer(json, it) }
    }

    private fun networksOf(network: NetworkInterface): List<LocalRange> =
        network.interfaceAddresses.map { LocalRange(it.address, it.networkPrefixLength.toInt()) }
}

/** The addresses that share the first [prefix] bits with [address]. */
internal class LocalRange(private val address: InetAddress, private val prefix: Int) {
    operator fun contains(other: InetAddress): Boolean {
        val own = address.address
        val asked = other.address
        if (own.size != asked.size) return false
        return (0 until prefix).all { bitOf(own, it) == bitOf(asked, it) }
    }

    private fun bitOf(bytes: ByteArray, index: Int): Int =
        bytes[index / Byte.SIZE_BITS].toInt() shr (Byte.SIZE_BITS - 1 - index % Byte.SIZE_BITS) and 1
}
