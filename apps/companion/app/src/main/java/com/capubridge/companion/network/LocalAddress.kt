package com.capubridge.companion.network

import java.net.Inet6Address
import java.net.InetAddress

/** Whether [address] belongs to a home or office network and not to the internet. */
fun isLocal(address: InetAddress): Boolean =
    address.isSiteLocalAddress ||
        address.isLinkLocalAddress ||
        address.isLoopbackAddress ||
        address is Inet6Address && address.address[0].toInt() and 0xFE == 0xFC
