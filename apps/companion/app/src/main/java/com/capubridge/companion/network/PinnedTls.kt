package com.capubridge.companion.network

import java.net.Socket
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLEngine
import javax.net.ssl.SSLSocketFactory
import javax.net.ssl.X509ExtendedTrustManager

/** Something else answered at the computer's address. */
class OtherComputerException : CertificateException("another computer answered")

/**
 * Connections that show this phone's certificate and only go through to the computer with
 * [computerFingerprint]. No authority signs either certificate; the fingerprint is the proof.
 */
internal fun pinnedSockets(phone: DeviceIdentity, computerFingerprint: String): SSLSocketFactory {
    val context = SSLContext.getInstance("TLS")
    context.init(
        arrayOf(PhoneCertificate(phone)),
        arrayOf(PinnedComputer(computerFingerprint)),
        null,
    )
    return context.socketFactory
}

private class PinnedComputer(private val fingerprint: String) : X509ExtendedTrustManager() {
    private fun check(chain: Array<out X509Certificate>?) {
        val certificate = chain?.firstOrNull() ?: throw OtherComputerException()
        if (fingerprintOf(certificate) != fingerprint) throw OtherComputerException()
    }

    override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) =
        check(chain)

    override fun checkServerTrusted(
        chain: Array<out X509Certificate>?,
        authType: String?,
        socket: Socket?,
    ) = check(chain)

    override fun checkServerTrusted(
        chain: Array<out X509Certificate>?,
        authType: String?,
        engine: SSLEngine?,
    ) = check(chain)

    override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) =
        throw OtherComputerException()

    override fun checkClientTrusted(
        chain: Array<out X509Certificate>?,
        authType: String?,
        socket: Socket?,
    ) = throw OtherComputerException()

    override fun checkClientTrusted(
        chain: Array<out X509Certificate>?,
        authType: String?,
        engine: SSLEngine?,
    ) = throw OtherComputerException()

    override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
}
