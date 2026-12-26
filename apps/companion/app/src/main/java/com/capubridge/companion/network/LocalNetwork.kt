package com.capubridge.companion.network

import android.content.Context
import android.net.ConnectivityManager
import android.net.LinkProperties
import android.net.Network
import android.net.NetworkCapabilities
import java.net.Inet4Address
import java.net.NetworkInterface
import java.net.SocketException

/** The Wi-Fi or cable this phone shares with computers, as opposed to its mobile data. */
class LocalNetwork(context: Context) {
    private val connectivity = context.getSystemService(ConnectivityManager::class.java)

    /**
     * Sends everything this app does over Wi-Fi or cable. Without this, a Wi-Fi that has no
     * internet is passed over in favour of mobile data, where no computer is found.
     */
    fun use() {
        connectivity.bindProcessToNetwork(shared())
    }

    /** Opens something that listens, so that it is not tied to the one network [use] picked. */
    fun <T> onEveryNetwork(open: () -> T): T {
        val bound = connectivity.boundNetworkForProcess
        connectivity.bindProcessToNetwork(null)
        try {
            return open()
        } finally {
            connectivity.bindProcessToNetwork(bound)
        }
    }

    /** Where to ask for computers, also when this phone is the hotspot they are connected to. */
    fun interfaces(): List<NetworkInterface> {
        val shared = shared()?.let(connectivity::getLinkProperties)?.interfaceName
        val mobile = networks(NetworkCapabilities.TRANSPORT_CELLULAR).mapNotNull {
            connectivity.getLinkProperties(it)?.interfaceName
        }
        return try {
            NetworkInterface.getNetworkInterfaces().asSequence().filter { network ->
                val wanted = if (shared != null) network.name == shared else network.name !in mobile
                wanted && network.reachesOthers()
            }.toList()
        } catch (_: SocketException) {
            emptyList()
        }
    }

    private fun NetworkInterface.reachesOthers() =
        isUp && !isLoopback && !isPointToPoint && supportsMulticast() &&
            interfaceAddresses.any { it.address is Inet4Address }

    private fun shared(): Network? =
        networks(NetworkCapabilities.TRANSPORT_WIFI).firstOrNull { hasIpv4(it) }
            ?: networks(NetworkCapabilities.TRANSPORT_ETHERNET).firstOrNull { hasIpv4(it) }

    private fun hasIpv4(network: Network): Boolean {
        val properties: LinkProperties = connectivity.getLinkProperties(network) ?: return false
        return properties.linkAddresses.any { it.address is Inet4Address }
    }

    @Suppress("DEPRECATION")
    private fun networks(transport: Int): List<Network> =
        connectivity.allNetworks.filter { network ->
            val capabilities = connectivity.getNetworkCapabilities(network)
            capabilities?.hasTransport(transport) == true &&
                !capabilities.hasTransport(NetworkCapabilities.TRANSPORT_VPN)
        }
}
