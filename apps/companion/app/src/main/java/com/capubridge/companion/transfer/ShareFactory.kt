package com.capubridge.companion.transfer

import android.content.Context
import android.content.Intent
import com.capubridge.companion.identity.PhoneIdentity
import com.capubridge.companion.network.Computer
import com.capubridge.companion.network.ComputerFinder
import com.capubridge.companion.network.ComputerSearch
import com.capubridge.companion.network.HttpsComputerLink
import com.capubridge.companion.network.LocalNetwork
import com.capubridge.companion.share.IntentReader
import com.capubridge.companion.share.PreferencesComputerMemory
import com.capubridge.companion.share.ShareTask
import java.io.File

/** Puts a share together. The key store is only opened once the work is off the main thread. */
fun runningShare(context: Context, intent: Intent): RunningShare {
    val app = context.applicationContext
    val network = LocalNetwork(app)
    val identity by lazy(PhoneIdentity::load)
    val phone by lazy { PhoneIdentity.describe(app, identity) }
    return RunningShare { publish ->
        ShareTask(
            read = { IntentReader(app.contentResolver, File(app.cacheDir, "shared")).read(intent) },
            search =
                ComputerSearch { lastSeenAt, keepLooking, onFound ->
                    network.use()
                    ComputerFinder(phone, interfaces = network::interfaces)
                        .run(lastSeenAt, keepLooking, onFound)
                },
            connect = { computer: Computer -> HttpsComputerLink(identity, phone, computer) },
            memory = PreferencesComputerMemory(app),
            publish = publish,
        )
    }
}
