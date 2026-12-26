package com.capubridge.companion.network

import java.net.InetAddress

/** How this phone introduces itself. [receivesAt] is its open port while computers may send here. */
data class ThisPhone(
    val name: String,
    val model: String,
    val fingerprint: String,
    val receivesAt: Int? = null,
)

/** A computer running Capubridge. Its [fingerprint] is who it is; the address can change. */
data class Computer(
    val name: String,
    val address: InetAddress,
    val port: Int,
    val fingerprint: String,
)
