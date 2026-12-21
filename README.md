# DJI Mic Control

**Website:** [miccontrol.app](https://miccontrol.app/en/) — download, setup guides for
[Mac](https://miccontrol.app/en/dji-mic-3-mac/), [Windows](https://miccontrol.app/en/dji-mic-3-windows/)
and [Linux](https://miccontrol.app/en/dji-mic-3-linux/), and FAQ in 6 languages.

Control your DJI wireless microphones from the computer over USB — no phone,
no DJI Mimo app. Plug the receiver in and every setting, live levels, mute,
internal recording and battery status are right there.

Based on [ShadowBitBasher/DJI-Mic-Control](https://github.com/ShadowBitBasher/DJI-Mic-Control),
now developed independently, adding **DJI Mic 3** support, a redesigned
interface and six languages.

> [!IMPORTANT]
> **Help wanted: DJI mics to test with.** The only DJI mic I own is a Mic 3,
> so every other model depends on contributors' kits. If you have a DJI Mic
> (2021), Mic 2, Mic Mini, Mini 2, Mini 2S or Mobile Receiver to **lend, sell
> or donate**, see [discussion #11](https://github.com/qubik89/MicControl-APP/discussions/11), or chip in to
> the [Ko-fi goal](https://ko-fi.com/qubik) that buys them second-hand.
> [More below](#help-with-hardware).

![DJI Mic Control — dark theme](docs/screenshots/main-dark.png)

<table>
  <tr>
    <td><img alt="Light theme, one transmitter recording and one muted" src="docs/screenshots/main-light.png"></td>
    <td><img alt="Spanish UI with the device switcher open and the Outdoor scene applied" src="docs/screenshots/scenes-es.png"></td>
  </tr>
  <tr>
    <td align="center"><sub>Light theme · TX1 recording, TX2 muted</sub></td>
    <td align="center"><sub>Spanish · device switcher and scene presets</sub></td>
  </tr>
</table>

**Recordings and no cables** (new in 1.6):

<table>
  <tr>
    <td colspan="2"><img alt="Recordings panel listing the takes on two DJI Mic 3 transmitters in the charging case, with date, length, format, size and import state" src="docs/screenshots/recordings.png"></td>
  </tr>
  <tr>
    <td colspan="2" align="center"><sub>Recordings · the takes on both transmitters in the charging case, ready to import (sample recordings)</sub></td>
  </tr>
  <tr>
    <td><img alt="Downloading from a transmitter without the case: the step that asks for one press of the link button after it buzzes twice" src="docs/screenshots/wireless-transmitter.png"></td>
    <td><img alt="Connecting the receiver without a cable: the steps on the receiver's own screen, up to Connect to App" src="docs/screenshots/wireless-receiver.png"></td>
  </tr>
  <tr>
    <td align="center"><sub>No case · a transmitter over Bluetooth and its own Wi-Fi</sub></td>
    <td align="center"><sub>No cable · the receiver over its Wi-Fi, step by step</sub></td>
  </tr>
</table>

## Download

Latest release: **[all files and notes](https://github.com/qubik89/MicControl-APP/releases/latest)**

| Platform | Download | Status |
| --- | --- | --- |
| macOS (Apple Silicon) | [DJI-Mic-Control_macOS_arm64.dmg](https://github.com/qubik89/MicControl-APP/releases/latest/download/DJI-Mic-Control_macOS_arm64.dmg) | Signed and notarized; tested with a DJI Mic 3 |
| Windows 10/11 (x64) | [Installer](https://github.com/qubik89/MicControl-APP/releases/latest/download/DJI-Mic-Control_Windows_x64_setup.exe) · [portable .exe](https://github.com/qubik89/MicControl-APP/releases/latest/download/DJI-Mic-Control_Windows_x64_portable.exe) | Built automatically, not yet tested on hardware |
| Linux (x64) | [.deb](https://github.com/qubik89/MicControl-APP/releases/latest/download/DJI-Mic-Control_Linux_amd64.deb) · [.rpm](https://github.com/qubik89/MicControl-APP/releases/latest/download/DJI-Mic-Control_Linux_x86_64.rpm) · [AppImage](https://github.com/qubik89/MicControl-APP/releases/latest/download/DJI-Mic-Control_Linux_amd64.AppImage) | Built automatically, not yet tested on hardware |
| Android 7+ (arm64) | APK, [built from source](#android) for now | Preview, not yet tested on hardware |

Checksums are in `SHA256SUMS.txt` on each release. Windows builds follow this
[code signing policy](docs/code-signing-policy.md).

**macOS**

1. Open the `.dmg` and drag **DJI Mic Control** to **Applications**.
2. Connect the receiver with a USB-C cable and open the app.

Or with [Homebrew](https://github.com/qubik89/homebrew-tap):

```bash
brew install --cask qubik89/tap/mic-control
brew upgrade --cask mic-control   # later, to update
```

Since 1.4.0 the app is signed with a Developer ID and notarized by Apple, so
it opens normally. Versions up to 1.3.0 weren't signed: if macOS says one of
those is "damaged", clear the quarantine flag once with
`sudo xattr -rd com.apple.quarantine "/Applications/DJI Mic Control.app"`.

**Windows**: install, then switch the receiver's control interface to WinUSB
with Zadig (see [Platform notes](#platform-notes)). Windows SmartScreen may
warn because the installer isn't signed: *More info → Run anyway*.

**Linux**: the `.deb` and `.rpm` install the USB permission rule for you; with
the AppImage, install the rule by hand (see [Platform notes](#platform-notes)),
`chmod +x` the file and run it.

**Android**: install the APK (allow installing from unknown sources when asked),
then plug the receiver into the phone's USB-C port. See [Android](#android).

## Features

- **Live channel strips** per transmitter: segmented level meter with peak hold
  and a clip indicator, Mute and Record buttons with a running timer, voice
  tone and input gain.
- **Receiver controls**: channel mode (mono / stereo / 4-channel), output gain,
  headphone volume, lossless audio, battery and indoor/outdoor environment.
- **Quick actions**: mute or record on every transmitter at once.
- **Scenes**: Interview, Outdoor, Vlog and Podcast presets that change several
  settings in one click (only what differs is sent).
- **All the settings**, grouped in tabs with an explanation under each one:
  noise cancelling, low cut, clipping control, loudness balance, auto-off,
  camera power sync, LEDs, vibration, 32-bit float, loop recording, automatic
  recording triggers…
- **Battery** for the receiver and every transmitter (≈ percentage), plus the
  internal recording time left on each transmitter.
- **Clock sync**: the transmitters' clock is set on connect so internal
  recordings get correct timestamps.
- **Import recordings** (desktop): put the transmitters in the charging case
  and plug the case in over USB-C. The download button lists every take with
  its date, length and format, copies the new ones into a folder of your
  choice (one subfolder per day, each copy checked against the original),
  can then delete the imported files from the transmitters, and ejects them.
- **Recording sandbox** (macOS and Windows): record short test takes on the
  computer, each kept with the settings the mic had, and play them back to hear
  what a setting does. Takes stay on the computer; the microphone's own
  recordings aren't touched.
- **No cables** (desktop, DJI Mic 3): a guided, illustrated walkthrough pairs
  a transmitter over Bluetooth and downloads its recordings over its own
  Wi-Fi (about 4 MB/s), or connects the receiver over its Wi-Fi to change its
  settings. The receiver disconnects its transmitters in that mode, and the
  computer's Wi-Fi is taken while connected (a cable connection keeps
  working).
- **Firmware updates for the DJI Mic 2 and DJI Mic (2021)** (desktop): a
  short guide opens DJI's download page, puts the official `.bin` you
  downloaded on the unit's USB drive, checks the copy byte for byte and
  explains how to finish (eject, unplug, wait for the light). The firmware
  itself always comes from dji.com. The Mic 3 and the Mic Mini are updated
  with DJI Mimo, whose update protocol isn't documented.
- **New firmware notice**: the app knows the latest DJI firmware for the Mic 3,
  Mic Mini, Mobile Receiver, Mic 2 and Mic (2021) (from DJI's release notes,
  in `gui/src/lib/firmware-latest.json`) and shows a bar when the receiver or
  a transmitter runs an older version, with a link to DJI's page or, for a
  Mic 2 transmitter, the firmware guide. If you allow it (it asks once; the
  switch is in the diagnostic report), it also downloads the same list from
  `miccontrol.app/firmware.json` once a day, sending nothing about you or
  your microphones.
- **App updates** (desktop, since 1.9.0): with the same switch on, the app
  also reads `miccontrol.app/app-update.json` once a day and, when there's a
  newer Mic Control, offers to download it, check its signature, install it
  and restart. The portable Windows exe and the Linux .deb and .rpm only get
  a link to the download page. These two daily requests are the app's only
  internet connections, and only if you allow them. See
  [docs/app-updates.md](docs/app-updates.md).
- **Dark and light themes**, following the system by default.
- **Languages**: English, Español (España), Français, Italiano, Deutsch,
  Nederlands, 简体中文 and Русский. The app starts in the system language and can
  be changed from the globe button; the tray and macOS menus follow it.
- **Menu bar / tray** shortcuts for LEDs and noise cancelling, with a
  low-battery warning.
- **Command line tool** (`djimic`) for scripting.

## Supported devices

The app identifies the receiver when it connects (several share a USB id) and
shows only the controls that receiver and each connected transmitter support.

| Receiver | USB id | Status |
| --- | --- | --- |
| **DJI Mic 3** | `2ca3:4015` (`4115` in 4-channel mode) | Full control, **tested** with firmware 03.01.00.10 and two transmitters |
| **DJI Mic Mini** | `2ca3:4011` | Supported by the original project (v1 and v2 firmware) |
| **DJI Mic Series Mobile Receiver** | `2ca3:4011` | Receiver gain, headphone volume, read-only noise cancelling (set with its O/L/H switch). Based on hardware-tested work by others; not tested here |
| **DJI Mic Mini 2S** | `2ca3:4015` / `4115` | Same protocol as the Mic 3, plus Safety Track, automatic recording modes and the recording file format (original or processed). Based on [dji-mic-mo](https://github.com/usokawa/dji-mic-mo) and [lavboard](https://github.com/kroqdotdev/lavboard); tested by a contributor on macOS with firmware 30.01.06.01 |

| Transmitter | What you can control from the app |
| --- | --- |
| DJI Mic 3 | Mute, internal recording, voice tone, input gain, 32-bit float, loop and automatic recording |
| DJI Mic Mini 2S | Same as the Mic 3 |
| DJI Mic 2 (through a Mic Mini or Mobile receiver) | Mute, internal recording, 32-bit float, vibration, record on power-on, REC button; validated by [DJI-Mic-Utility](https://github.com/nicolasmmb/DJI-Mic-Utility) |
| DJI Mic Mini 2 | Voice tone |
| DJI Mic Mini | Basic settings |

**Something not working, or a model that isn't listed?** Open the diagnostic
report (the **?** button, or the link under "No microphone connected"), copy it
and paste it into a [new issue](https://github.com/qubik89/MicControl-APP/issues/new).
It lists every DJI USB device the computer sees with its interfaces, why one
couldn't be opened, the commands sent and how the receiver answered, and raw
frames, with serial numbers cut to their last four characters.
`djimic diagnose` prints the same report.

Not supported: the **DJI Mic 2's own receiver** and the original **DJI Mic**
(2021) — no USB control interface has been documented for them. Their
firmware can still be updated from the app (see Features). Not
available on the Mic 3 because the hardware doesn't offer it: Safety Track.
Not yet implemented: timecode, monitor source selection, formatting the
transmitters' storage, and changing the Mic 3's indoor/outdoor environment
(it's shown, but has to be changed on the receiver).

Untested combinations only send commands that other projects have confirmed
on real hardware, and the device's answer is checked: a rejected setting
shows an error instead of failing silently.

Battery percentages are estimates: the microphones only report seven battery
levels. Level-meter dB values are approximate too.

## Help with hardware

Every model I can test on my own desk gets fixes and new features faster,
without waiting for someone else's free time. This is what I have and what
I'm looking for (a receiver and one transmitter of each is enough):

| Model | On my desk |
| --- | --- |
| DJI Mic 3 | Yes |
| DJI Mic (2021) | Wanted |
| DJI Mic 2 | Wanted |
| DJI Mic Mini | Wanted |
| DJI Mic Mini 2 | Wanted |
| DJI Mic Mini 2S | Wanted |
| DJI Mic Series Mobile Receiver | Wanted |

How you can help:

- **Lend, sell or donate a unit**, scratches and worn batteries included:
  comment on [discussion #11](https://github.com/qubik89/MicControl-APP/discussions/11) (don't post your address
  there; we'll sort out the details privately). Loans go back when I'm done.
- **Chip in** to the [Ko-fi goal](https://ko-fi.com/qubik) that buys them
  second-hand. Every unit that arrives is announced there.
- **Own one of them?** A [diagnostic report](#supported-devices) from the app
  still helps a lot.

## Command line

```bash
cargo run -p cli -- list
cargo run -p cli -- status
cargo run -p cli -- set noise-cancel strong
cargo run -p cli -- set --tx 1 voice-tone rich
cargo run -p cli -- set lossless on
cargo run -p cli -- diagnose
cargo run -p cli -- firmware drives
cargo run -p cli -- firmware install ~/Downloads/<firmware>.bin --drive /Volumes/<unit>
```

`djimic status` shows every setting and its current value; the setting ids are
defined in `crates/protocol/src/models/`.

## Platform notes

**macOS** works out of the box (see [Download](#download)).

**Linux** needs a udev rule for non-root USB access. The `.deb`/`.rpm` install
it; otherwise:

```bash
sudo cp packaging/60-dji-mic.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

Then replug the receiver. The app shows these steps if it can't access the
device.

**Windows** binds the receiver's control interface to its own driver, so it has
to be switched to WinUSB with [Zadig](https://zadig.akeo.ie/): interface 6 on
the Mic Mini, interface 4 (`com.dji.mic`) on the Mic 3 (untested on Windows).
Replug the receiver afterwards.

<img alt="Zadig set to WinUSB for the DJI Mic Mini's HID interface" src="zadig.png" width="49%">

### Android

The same app runs on Android phones and tablets with USB host (OTG) support,
which almost every phone with a USB-C port has. Plug the receiver in: Android
asks whether to let DJI Mic Control access it — tick *Always open DJI Mic
Control* and the app will open by itself the next time you plug it in. The app
only uses the receiver's separate control interface, so it should keep working
as the phone's microphone at the same time.

This is useful for the **DJI Mic Series Mobile Receiver**, which is made to plug
into a phone, and for the Mic 3 and Mini 2S receivers.

It is a preview: it builds and runs, but hasn't been tested with a receiver
plugged into a phone yet. iOS isn't possible: iPhones only let apps talk to
USB accessories certified through Apple's MFi programme.

## Build from source

Requirements: Rust 1.88+ and Node.js 20.19+ (or 22.12+); Linux also needs the WebKitGTK/GTK
development packages Tauri requires, plus `libdbus-1-dev` (Bluetooth), and
NetworkManager at run time for the wireless features.

```bash
./build-release.sh            # macOS/Linux → Release/<os>/ (.app + .dmg, or .deb/.rpm/.AppImage)
./build-release.ps1           # Windows
```

On macOS, `build-release.sh` can also sign the app with a Developer ID
certificate and notarize it with Apple: see
[docs/macos-signing.md](docs/macos-signing.md). Windows releases are signed in
GitHub Actions through SignPath: see
[docs/windows-signing.md](docs/windows-signing.md).

For development, from `gui/`:

```bash
npm install
npm run tauri dev
```

Always launch the GUI through `tauri dev`; a bare debug binary loads its
frontend from the dev server and shows a blank window. Run the tests with
`cargo test`.

**Android** needs the Android SDK and NDK (Android Studio installs both), JDK
17–21 and a rustup toolchain with the Android target:

```bash
rustup target add aarch64-linux-android
export ANDROID_HOME="$HOME/Library/Android/sdk"   # Linux: ~/Android/Sdk
export NDK_HOME="$ANDROID_HOME/ndk/<version>"
cd gui
npx tauri android build --apk --target aarch64
```

The APK ends up in
`gui/src-tauri/gen/android/app/build/outputs/apk/universal/release/`. To sign
it with your own key (needed for Google Play), create
`gui/src-tauri/gen/android/keystore.properties` with `storeFile`, `keyAlias`
and `password`; it's git-ignored. Without it the APK is signed with the local
debug key, which is fine for installing it yourself.

The release script sets path-remapping `RUSTFLAGS` so binaries don't embed the
build machine's home directory, and checks the result.

## Project layout

```
crates/protocol   Framing, CRC, commands, status decoding, per-model settings
crates/device     USB transport (nusb), command ACK/retry, multi-device manager
crates/recordings Finds transmitters mounted as USB drives, reads their WAV
                  headers and imports the takes with verification; with the
                  `wireless` feature, downloads them over the transmitter's Wi-Fi
crates/link       Bluetooth LE pairing and joining a unit's own Wi-Fi
                  (networksetup / netsh / nmcli), sockets bound to Wi-Fi
crates/cli        djimic command-line tool
gui               Tauri v2 app (Rust backend in src-tauri, Svelte 5 frontend)
gui/src-tauri/gen/android
                  Android project; UsbPlugin.kt asks for USB access and hands
                  the receiver to the Rust side
packaging         Linux udev rule shipped in the .deb/.rpm
docs/screenshots  README images
```

Adding a setting means editing one model definition in `crates/protocol`; the
CLI and GUI pick it up automatically. The wire protocol, including everything
learned about the Mic 3, is documented in [PROTOCOL.md](PROTOCOL.md).

## Credits

- [ShadowBitBasher/DJI-Mic-Control](https://github.com/ShadowBitBasher/DJI-Mic-Control):
  the original app, protocol work and Mic Mini support.
- [SanMurakami/mic3-bridge](https://github.com/SanMurakami/mic3-bridge),
  [usokawa/dji-mic-mo](https://github.com/usokawa/dji-mic-mo),
  [kroqdotdev/lavboard](https://github.com/kroqdotdev/lavboard),
  [piedol/lavdeck](https://github.com/piedol/lavdeck),
  [nicolasmmb/DJI-Mic-Utility](https://github.com/nicolasmmb/DJI-Mic-Utility) and
  the Mobile Receiver proposal in the upstream repository (PR #4): protocol
  details for the Mic 3, Mini 2S, Mobile Receiver and Mic 2 transmitters.
- Translation structure based on the Simplified Chinese proposal in the
  upstream repository (PR #3).

Not affiliated with or endorsed by DJI. DJI and DJI Mic are trademarks of SZ
DJI Technology Co., Ltd.; product images are used to identify the devices.

## License

Released into the public domain under [The Unlicense](LICENSE). Third-party
dependencies keep their own licenses; their notices are included in
distributed binaries.
