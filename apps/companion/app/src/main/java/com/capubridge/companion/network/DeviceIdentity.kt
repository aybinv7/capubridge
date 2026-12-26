package com.capubridge.companion.network

import java.security.MessageDigest
import java.security.PrivateKey
import java.security.cert.X509Certificate

/** The key and self-signed certificate a device is known by. */
class DeviceIdentity(val certificate: X509Certificate, val key: PrivateKey) {
    val fingerprint: String = fingerprintOf(certificate)
}

/** The SHA-256 of a certificate in uppercase hex. */
fun fingerprintOf(certificate: X509Certificate): String =
    MessageDigest.getInstance("SHA-256")
        .digest(certificate.encoded)
        .joinToString("") { "%02X".format(it) }
