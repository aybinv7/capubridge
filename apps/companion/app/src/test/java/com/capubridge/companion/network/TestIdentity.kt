package com.capubridge.companion.network

import java.io.File
import java.security.KeyStore
import java.security.PrivateKey
import java.security.cert.X509Certificate

/** A phone identity made with the JDK's own tool, standing in for the Android key store. */
fun testIdentity(folder: File, name: String = "phone"): DeviceIdentity {
    val file = File(folder, "$name.p12")
    val secret = "test-only"
    val tool = File(System.getProperty("java.home"), "bin/keytool").path
    val command =
        listOf(tool, "-genkeypair", "-alias", "phone", "-keyalg", "EC", "-groupname", "secp256r1") +
            listOf("-dname", "CN=Capubridge", "-validity", "3650", "-storetype", "PKCS12") +
            listOf("-keystore", file.path, "-storepass", secret)
    val made = ProcessBuilder(command).redirectErrorStream(true).start()
    val said = made.inputStream.bufferedReader().readText()
    check(made.waitFor() == 0) { said }
    val store = KeyStore.getInstance("PKCS12")
    file.inputStream().use { store.load(it, secret.toCharArray()) }
    return DeviceIdentity(
        store.getCertificate("phone") as X509Certificate,
        store.getKey("phone", secret.toCharArray()) as PrivateKey,
    )
}
