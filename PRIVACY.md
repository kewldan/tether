# Privacy Policy

_Last updated: 14 December 2026_

This policy covers **Tether**, the desktop app for Android Debug Bridge
(adb) published at <https://github.com/kewldan/tether>, on Windows, macOS
and Linux. The publisher is [kewldan](https://github.com/kewldan).

## In short

- Tether works locally, between your computer and the Android devices you
  connect to it.
- There is no account, no telemetry, no analytics, no advertising and no
  crash reporting. The publisher runs no server and receives no data about
  you, your devices or how you use the app.
- Tether itself goes online only to check for and download updates to
  Tether (GitHub) and Android platform-tools (Google). Those requests
  contain no device data.
- Files, screenshots, recordings, logs and reports stay on your computer
  until you delete or share them.

## What Tether processes

To do what you ask, Tether reads data from connected devices through adb
and shows it in the app. Depending on the screens you use, this includes:

- **Device information:** serial number, model, Android version, battery,
  storage, memory, CPU, display, network addresses and system settings.
- **Screen and audio:** the mirrored screen, device audio, screenshots and
  recordings.
- **Files:** names, contents, previews and photo metadata, which can
  include the location where a photo was taken.
- **Apps:** installed apps, versions, permissions, signing certificates
  and data usage.
- **Logs and reports:** logcat, performance data, shell output and Android
  bug reports. These can contain personal data written by Android or by
  your apps.
- **Clipboard:** while you mirror a screen with clipboard sync on (the
  default), text copied on the device is copied to your computer. Text you
  paste into the mirrored screen is sent to the device. You can turn sync
  off in the mirroring toolbar.

On your computer, Tether also looks for adb in its usual locations, reads
the names of Android emulators, shows the fingerprint of your public adb
key, and lists local folders when you use the file manager.

Live data such as the mirrored picture, the logcat view and performance
charts is held in memory and is not written to disk unless you save,
record or export it.

## What is stored on your computer

**Files you create**

| What | Default location |
|---|---|
| Screenshots and screen recordings | `Pictures/Tether` |
| Bug reports | `Documents/Tether/bugreports` |
| Logcat and performance exports | `Downloads` |
| Files copied from a device | `Downloads` |
| APKs extracted from a device | The folder you choose each time |

You can choose other folders for captures and downloads in Settings.

**App data**

- Preferences, keyboard shortcuts and window state.
- The serial number of the last selected device, names you give to
  devices, and the address, name and last connection time of devices used
  over Wi-Fi.
- A list of recent actions per device (up to 50): screenshots, recordings,
  bug reports and reboots, with the paths of saved files.
- Shell command history (up to 200 commands), snippets and the values you
  enter for them. Avoid typing secrets there: they are stored unencrypted.
- Intent and deep-link history (up to 100) and favorites, the current
  intent draft, logcat filters and presets, saved port-forwarding rules,
  file manager bookmarks and last opened folders, settings profiles, the
  original values of device settings you changed, and failed bug reports.
- In versions newer than 0.1.2, an error log (`tether.log`) with the app
  version, your operating system, and the text of crashes and errors. That
  text can mention file paths, app names or device serial numbers. The log
  is never sent anywhere; you can open it with **Settings › About › Error
  log**.
- Cached app names and icons, the latest known platform-tools version, and
  platform-tools itself if you chose to download it.

App data is kept in folders named `dev.kewldan.tether`:

| OS | Folders |
|---|---|
| Windows | `%APPDATA%\dev.kewldan.tether`, `%LOCALAPPDATA%\dev.kewldan.tether` |
| macOS | `dev.kewldan.tether` in `~/Library/Application Support`, `~/Library/Caches`, `~/Library/Logs` and `~/Library/WebKit` |
| Linux | `~/.local/share/dev.kewldan.tether`, `~/.cache/dev.kewldan.tether` |

Files you drag out of Tether are first copied to a `tether-drag` folder in
the system's temporary directory. Copies older than one hour are removed
the next time you drag a file out.

If you turn on "open at login", Tether adds a login item to your system.
adb keeps its own key pair in `.android` in your home folder; other Android
tools use the same key.

## What is stored on the device

Tether changes the device only when you use a feature that does so, such as
copying files, installing an app or changing a setting. Screen mirroring
copies a helper, scrcpy-server, to `/data/local/tmp`. Screen recordings
made without mirroring and bug reports are first written to the device;
Tether removes them after copying them to your computer. If the connection
drops midway, such a file may stay on the device.

## Network requests

| When | Where | Why |
|---|---|---|
| 5 seconds after launch and then every 6 hours (automatic), and when you click "Check for updates" | `github.com` | Check for a new version of Tether |
| When you click to install an update | GitHub | Download the signed update |
| While adb is in use, about once a day (automatic) | `dl.google.com` | Check the latest platform-tools version |
| When you accept the license and click to download | `dl.google.com` | Download Android platform-tools |

These are ordinary HTTPS downloads. They do not include device data, files,
identifiers created by Tether or information about your usage. As with any
web request, GitHub and Google receive your IP address and technical
request details, and handle them under the
[GitHub Privacy Statement](https://docs.github.com/site-policy/privacy-policies/github-privacy-statement)
and the [Google Privacy Policy](https://policies.google.com/privacy).

In versions newer than 0.1.1 you can turn off both automatic checks with
**Settings › About › Check for updates automatically**. Versions 0.1.0 and
0.1.1 do not have this setting. Tether also keeps working if you block these
addresses, for example with a firewall.

**Local network.** With Wi-Fi debugging, adb finds devices on your local
network, and data travels directly between your computer and the device.
Tether retries known devices every 10 seconds after a connection drops; you
can turn this off in Settings.

**Links.** Links you click open in your browser, where the website's own
policy applies.

## Third-party components

- **adb / Android platform-tools** (Google) handles communication with
  devices. Tether uses the copy you already have or one you choose to
  download.
- **scrcpy-server** is bundled with Tether and runs on the device during
  mirroring.
- **The system web view** displays the interface: Microsoft Edge WebView2
  on Windows, WebKit on macOS and Linux. If WebView2 is missing, the Windows
  installer downloads it from Microsoft. WebView2 may send diagnostic data
  to Microsoft according to your Windows settings and the
  [Microsoft Privacy Statement](https://privacy.microsoft.com/privacystatement).

## Sharing

Tether does not upload, sell or share your data. It leaves your computer
only if you send it somewhere yourself, for example by attaching a bug
report to an email. Check screenshots, logs and bug reports for personal
data before you share them.

## Keeping and deleting data

Data stays on your computer until you delete it. Nothing is stored by the
publisher, so there is nothing for the publisher to delete.

- **In the app:** delete captures and bug reports; clear the recent
  actions, shell history and intent history; remove snippets, presets and
  bookmarks; use "Forget device" for a Wi-Fi device.
- **Everything else:** quit Tether and delete the `dev.kewldan.tether`
  folders listed above.
- **When uninstalling on Windows:** select the option to delete the
  application data. Otherwise it is kept.
- **Your files** in Pictures, Documents and Downloads are never removed by
  uninstalling. Delete them yourself if you no longer need them.
- **Access to a device:** use "Revoke USB debugging authorizations" in the
  device's developer options.

## Changes and contact

Changes to this policy are published in this file, and its
[history](https://github.com/kewldan/tether/commits/main/PRIVACY.md) shows
every version. Questions are welcome in
[GitHub issues](https://github.com/kewldan/tether/issues). Issues are
public, so please leave personal data out of them.
