package com.capubridge.companion.network

import java.net.Socket
import java.security.Principal
import java.security.PrivateKey
import java.security.cert.X509Certificate
import javax.net.ssl.SSLEngine
import javax.net.ssl.X509ExtendedKeyManager

/** Shows this phone's certificate, whichever side opened the connection. */
internal class PhoneCertificate(private val identity: DeviceIdentity) : X509ExtendedKeyManager() {
    override fun chooseClientAlias(
        keyType: Array<out String>?,
        issuers: Array<out Principal>?,
        socket: Socket?,
    ) = ALIAS

    override fun chooseEngineClientAlias(
        keyType: Array<out String>?,
        issuers: Array<out Principal>?,
        engine: SSLEngine?,
    ) = ALIAS

    override fun getClientAliases(keyType: String?, issuers: Array<out Principal>?) =
        arrayOf(ALIAS)

    override fun getCertificateChain(alias: String?): Array<X509Certificate> =
        arrayOf(identity.certificate)

    override fun getPrivateKey(alias: String?): PrivateKey = identity.key

    override fun chooseServerAlias(
        keyType: String?,
        issuers: Array<out Principal>?,
        socket: Socket?,
    ): String? = aliasFor(keyType)

    override fun chooseEngineServerAlias(
        keyType: String?,
        issuers: Array<out Principal>?,
        engine: SSLEngine?,
    ): String? = aliasFor(keyType)

    override fun getServerAliases(
        keyType: String?,
        issuers: Array<out Principal>?,
    ): Array<String>? = aliasFor(keyType)?.let { arrayOf(it) }

    /** Servers are asked once per kind of key, and may only answer for the kind they have. */
    private fun aliasFor(keyType: String?): String? =
        ALIAS.takeIf { keyType?.startsWith(identity.key.algorithm) == true }

    private companion object {
        const val ALIAS = "phone"
    }
}
