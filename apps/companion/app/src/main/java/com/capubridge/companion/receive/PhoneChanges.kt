package com.capubridge.companion.receive

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.net.ConnectivityManager
import android.net.LinkProperties
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import java.io.Closeable

/** Notices a new network and the phone being picked up. */
class PhoneChanges(
    private val context: Context,
    private val onNetwork: () -> Unit,
    private val onPickedUp: () -> Unit,
) : Closeable {
    private val connectivity = context.getSystemService(ConnectivityManager::class.java)

    private val networks =
        object : ConnectivityManager.NetworkCallback() {
            override fun onLinkPropertiesChanged(network: Network, properties: LinkProperties) =
                onNetwork()
        }

    private val screen =
        object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) = onPickedUp()
        }

    init {
        val local =
            NetworkRequest.Builder()
                .addTransportType(NetworkCapabilities.TRANSPORT_WIFI)
                .addTransportType(NetworkCapabilities.TRANSPORT_ETHERNET)
                .removeCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
                .build()
        connectivity.registerNetworkCallback(local, networks)
        context.registerReceiver(screen, IntentFilter(Intent.ACTION_SCREEN_ON))
    }

    override fun close() {
        connectivity.unregisterNetworkCallback(networks)
        context.unregisterReceiver(screen)
    }
}
