package com.capubridge.companion.cable

import android.content.ContentProvider
import android.content.ContentValues
import android.net.Uri
import android.os.Bundle
import com.capubridge.companion.identity.PhoneIdentity
import com.capubridge.companion.network.Wire
import com.capubridge.companion.receive.PreferencesAllowedComputers
import com.capubridge.companion.receive.ReceivingService

/**
 * Where a computer with debugging access meets this phone, so that both know each other later
 * without the cable. It gives the computer no rights: only the person on the phone does.
 */
class MeetingPoint : ContentProvider() {
    override fun onCreate(): Boolean = true

    override fun call(method: String, arg: String?, extras: Bundle?): Bundle? {
        val here = context ?: return null
        here.enforceCallingPermission(android.Manifest.permission.DUMP, "only over the cable")
        if (method != MEET) return null
        val computer = arg?.let { Introduction.read(here, it) }
        val allowed = PreferencesAllowedComputers(here)
        val receives = computer != null && allowed.find(computer.fingerprint) != null
        if (computer != null && receives) allowed.keep(computer)
        val phone = PhoneIdentity.describe(here, PhoneIdentity.load())
        val answer =
            Wire.describe(phone)
                .put("receives", receives && ReceivingService.isSupported)
        return Bundle().apply { putString(PHONE, answer.toString()) }
    }

    override fun query(
        uri: Uri,
        projection: Array<String>?,
        selection: String?,
        selectionArgs: Array<String>?,
        sortOrder: String?,
    ) = null

    override fun getType(uri: Uri) = null

    override fun insert(uri: Uri, values: ContentValues?) = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<String>?) = 0

    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<String>?,
    ) = 0

    private companion object {
        const val MEET = "meet"
        const val PHONE = "phone"
    }
}
