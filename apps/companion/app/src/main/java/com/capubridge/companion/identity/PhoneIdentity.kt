package com.capubridge.companion.identity

import android.content.Context
import android.os.Build
import android.provider.Settings
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import com.capubridge.companion.network.DeviceIdentity
import com.capubridge.companion.network.ThisPhone
import java.security.KeyPairGenerator
import java.security.KeyStore
import java.security.PrivateKey
import java.security.cert.X509Certificate
import java.security.spec.ECGenParameterSpec
import java.util.Calendar
import java.util.GregorianCalendar
import javax.security.auth.x500.X500Principal

/** This phone's key, which stays inside the system key store and cannot be copied out of it. */
object PhoneIdentity {
    private const val STORE = "AndroidKeyStore"
    private const val ALIAS = "capubridge.nearby-share"

    fun load(): DeviceIdentity {
        val store = KeyStore.getInstance(STORE).apply { load(null) }
        if (!store.containsAlias(ALIAS)) create()
        val certificate = store.getCertificate(ALIAS) as X509Certificate
        return DeviceIdentity(certificate, store.getKey(ALIAS, null) as PrivateKey)
    }

    fun describe(context: Context, identity: DeviceIdentity): ThisPhone {
        val given = Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME)
        return ThisPhone(given?.ifBlank { null } ?: Build.MODEL, Build.MODEL, identity.fingerprint)
    }

    private fun create() {
        val spec =
            KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_SIGN)
                .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
                .setDigests(
                    KeyProperties.DIGEST_NONE,
                    KeyProperties.DIGEST_SHA256,
                    KeyProperties.DIGEST_SHA384,
                    KeyProperties.DIGEST_SHA512,
                )
                .setCertificateSubject(X500Principal("CN=Capubridge"))
                .setCertificateNotBefore(GregorianCalendar(2025, Calendar.JANUARY, 1).time)
                .setCertificateNotAfter(GregorianCalendar(2049, Calendar.JANUARY, 1).time)
                .build()
        KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, STORE)
            .apply { initialize(spec) }
            .generateKeyPair()
    }
}
