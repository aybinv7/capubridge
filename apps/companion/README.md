# Capubridge companion

The small Android app that puts Capubridge in the phone's share menu. Pick it, and pictures,
files, links and text go to the computer over Wi-Fi. No cable and no debugging.

It also takes what the computer sends, with USB and wireless debugging off, and shows what arrived
ready to be opened.

It has no screen of its own: only a sheet while something is being shared, a card for what arrived,
and notifications.

## How it works

1. `ComputerFinder` asks over UDP who is there. Computers answer straight to the phone.
2. The last computer that accepted gets the share by itself. A new one is picked from a list, and
   Capubridge asks there before anything is accepted.
3. `HttpsComputerLink` sends it over HTTPS. Both sides show a self-signed certificate and know each
   other by its fingerprint. The phone's key never leaves the Android key store.

The messages are those of the [LocalSend protocol v2.2](https://github.com/localsend/protocol). The
LocalSend app itself is not needed. The computer's side is in
`apps/desktop/src-tauri/src/nearby_share`.

### Receiving

1. The phone asks once whether a computer may send to it without debugging: on the sheet after a
   share went well, or on the card after Capubridge copied files over ADB. Whichever side sends
   first, one Allow is enough. Nobody else can send: the computer proves who it is with its
   certificate before a word is exchanged.
2. `ReceivingService` then listens, with a quiet notification that can turn it off. It starts again
   with the phone, and tells the computer where it is whenever the network changes.
3. Files land in Downloads. Text goes to the clipboard.
4. `ArrivalsActivity` shows what came. Android does not let an app open its own screen from the
   background, so over Wi-Fi a notification leads there. When the computer copies files over ADB, it
   opens the card itself through `.arrivals.FromCable`, which only the ADB shell may call.

Receiving needs Android 10 or later.

### Over the cable

While a phone is connected with debugging, by cable or wireless, Capubridge calls `MeetingPoint`
(`cable/`), which only the ADB shell may do:

- Both learn who the other is, so Capubridge accepts the phone later and lists it once.
- `ReceivingService` is started when that computer is allowed already. Some phones never start an app
  by themselves.

Xiaomi phones are such phones: until their owner turns on Autostart for this app, it stays off after
a restart, an update or a clean-up. `Autostart` notices that, and the sheet and the card offer to
open the setting.

The app uses only the Android platform and Kotlin, so it stays small and opens at once.

## Commands

Run from this folder:

```powershell
.\gradlew.bat :app:testDebugUnitTest
.\gradlew.bat :app:assembleDebug
```

The APK lands in `app\build\outputs\apk\debug`.

### The version people download

Raise `versionCode` and `versionName` in `app/build.gradle.kts`, then build it with the release key:

```powershell
.\gradlew.bat --no-configuration-cache "-Pcapubridge.signing=C:/path/to/signing.properties" :app:testDebugUnitTest :app:assembleRelease
```

`signing.properties` names `storeFile`, `keyAlias` and `storePassword`. It and the key stay outside the
repository. Android only accepts an update signed with the same key, so losing it means everybody has
to uninstall the app before the next version.

A debug build and a release build are signed differently: uninstall one before installing the other.

The APK lands in `app\build\outputs\apk\release`. It is published as
`capubridge-android.apk`, always under that name.

### Checking both ends against each other

Phone to computer: `RealReceiverTest` visits Capubridge's real receiver, and is skipped when none is open. Open it in
one terminal, from `apps\desktop\src-tauri`:

```powershell
$env:CAPUBRIDGE_OPEN_HOUSE = "$env:TEMP\open-house"
cargo test --lib open_house -- --ignored
```

Once that file exists, run the app's tests in a second terminal with the same variable set.

Computer to phone: `RealSenderTest` is visited by Capubridge's real sender. Create an empty folder,
then start both with the same variable, the app's tests here and the sender from
`apps\desktop\src-tauri`. Each waits a minute for the other:

```powershell
$env:CAPUBRIDGE_VISIT = "$env:TEMP\capubridge-visit"
cargo test --lib visit -- --ignored
```
