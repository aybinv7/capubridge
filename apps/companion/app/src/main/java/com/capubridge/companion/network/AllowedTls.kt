package com.capubridge.companion.network

import java.net.Socket
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLEngine
import javax.net.ssl.SSLServerSocket
import javax.net.ssl.X509ExtendedTrustManager

/**
 * A listening socket that shows this phone's certificate and hangs up on everyone whose own
 * certificate [isAllowed] does not know, before a single request is read.
 */
internal fun allowedSockets(
    phone: DeviceIdentity,
    isAllowed: (fingerprint: String) -> Boolean,
): SSLServerSocket {
    val context = SSLContext.getInstance("TLS")
    context.init(arrayOf(PhoneCertificate(phone)), arrayOf(AllowedDevices(isAllowed)), null)
    val socket = context.serverSocketFactory.createServerSocket() as SSLServerSocket
    socket.needClientAuth = true
    return socket
}

private class AllowedDevices(private val isAllowed: (String) -> Boolean) :
    X509ExtendedTrustManager() {
    private fun check(chain: Array<out X509Certificate>?) {
        val certificate = chain?.firstOrNull()
        if (certificate == null || !isAllowed(fingerprintOf(certificate))) {
            throw CertificateException("not an allowed computer")
        }
    }

    override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) =
        check(chain)

    override fun checkClientTrusted(
        chain: Array<out X509Certificate>?,
        authType: String?,
        socket: Socket?,
    ) = check(chain)

    override fun checkClientTrusted(
        chain: Array<out X509Certificate>?,
        authType: String?,
        engine: SSLEngine?,
    ) = check(chain)

    override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) =
        refuse()

    override fun checkServerTrusted(
        chain: Array<out X509Certificate>?,
        authType: String?,
        socket: Socket?,
    ) = refuse()

    override fun checkServerTrusted(
        chain: Array<out X509Certificate>?,
        authType: String?,
        engine: SSLEngine?,
    ) = refuse()

    private fun refuse(): Unit = throw CertificateException("this side only answers")

    override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
}
