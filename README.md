# TemPad OS

A lightweight, TVA-inspired desk launcher and low-latency USB workstation controller built for a **Samsung Galaxy Tab 4 7.0 (SM-T231, Android 4.4.2 KitKat)** tethered to a **Lenovo ThinkPad E14 Gen 8 (Windows 11)**.

The project keeps the aging tablet completely offline and minimal by running a native Java launcher with a local TCP listener on port `9000`, bridged over USB via `adb forward` to a small, standalone Rust daemon (`tempad-pc`) on Windows. No Wi-Fi ports, no Electron/Node runtimes, and no cloud dependencies.

---

## Architecture

```text
+-----------------------------------+          USB Cable          +-----------------------------------+
|   Samsung SM-T231 (Android 4.4.2) |    (adb forward tcp:9000)   |  ThinkPad E14 Gen 8 (Windows 11)  |
|-----------------------------------|                             |-----------------------------------|
|  TemPad OS (com.tva.tempad)       |  <--- CHALLENGE:<hex> ----  |  tempad-pc.exe (Rust, msvc)       |
|  - Default HOME launcher          |  ---- AUTH:<hmac> ------->  |  - Watches pinned ADB serial      |
|  - 44.1 kHz stereo AudioTrack     |  <--- AUTH_OK ------------  |  - HMAC-SHA256 handshake          |
|  - DeckBridgeService (:9000)      |                             |  - Allowlisted Win32 dispatcher   |
|  - Airplane mode / offline        |  ---- CMD|<OPCODE> ------>  |  - Live CPU/RAM (GetSystemTimes / |
|                                   |  <--- ACK|<result> -------  |    GlobalMemoryStatusEx)          |
|                                   |  <--- STAT|cpu|ram|host --  |  - Zero open LAN/Wi-Fi ports      |
+-----------------------------------+                             +-----------------------------------+
```

> **Note on bundled files:** This starter archive includes the complete `tempad-pc` Rust daemon (with sanitized device identifiers), documentation, diagnostics, setup/sync scripts, license, and `.gitignore` files. Your local Android source files (`~/tempad-tablet/src/`, `AndroidManifest.xml`, `build.sh`) and debloat lists (`Documents\tempad-backup\`) stay on your machine until you pull them in using the included sync scripts—see [`docs/SETUP_AND_UPLOAD.md`](docs/SETUP_AND_UPLOAD.md).

---

## Features

### Tablet (`tempad-tablet`)
- **Dedicated `HOME` launcher** replacing TouchWiz Home (configured via ADB so it works even with a stuck physical Home button).
- **Tasks & alarms** with local persistence and reboot rescheduling (`BootReceiver`, `AlarmScheduler`, `AlarmReceiver`, `AlarmActivity`).
- **Custom synth audio engine** (`TemPadAudio.java`) rewritten to **44.1 kHz stereo `MODE_STREAM`** for reliable playback on the SM-T231's Marvell audio hardware.
- **Immersive UI & direct wake** — Android stock lock screen disabled via **Screen lock → None**, waking straight into TemPad OS.
- **Offline, lean footprint** — ~105 unused packages frozen via `pm block` (reversible with `undo_debloat.ps1`).
- **`[3] DECK` control surface** with volume, media transport, VS Code, Terminal, YouTube, Jarvis/Friday placeholder hook, and Lock PC tiles.

### Windows Daemon (`tempad-pc`)
- **Zero extra runtime dependencies** — pure Rust with only `hmac = "0.12"` and `sha2 = "0.10"`.
- **Hardware-pinned USB tunnel** — watches strictly for one configured ADB device serial and manages `adb -s <serial> forward tcp:9000 tcp:9000` silently (`CREATE_NO_WINDOW`).
- **Mutual-secret authentication** — signs a fresh 16-byte random nonce from the tablet using HMAC-SHA256 before accepting any command.
- **Strict opcode allowlist** — rejects unknown commands rather than executing arbitrary shell strings.
- **Live telemetry** — pushes CPU% and RAM% to the tablet roughly every 2 seconds via Win32 APIs.

---

## Deck Commands

| Tile / Opcode | Action on Windows |
| :--- | :--- |
| `VOL_UP` / `VOL_DOWN` / `MUTE` | System-wide volume via `keybd_event` virtual media keys |
| `PREV` / `PLAY_PAUSE` / `NEXT` | Controls active media player (Spotify, YouTube, etc.) |
| `OPEN_VSCODE` | Launches VS Code (`code`) |
| `OPEN_TERM` | Launches Windows Terminal (`wt`) |
| `OPEN_YT` | Opens `https://www.youtube.com` in default Windows browser via `explorer` |
| `JARVIS` | Reserved hook (`JARVIS HOOK STANDBY`) for future Friday/Jarvis assistant integration |
| `LOCK_PC` | Locks the workstation via `LockWorkStation()` |

---

## Repository Structure

```text
tempad-os/
├── README.md
├── CHANGELOG.md
├── LICENSE
├── .gitignore
├── tempad-pc/
│   ├── .gitignore
│   ├── Cargo.toml
│   └── src/
│       └── main.rs                 # Windows USB bridge daemon (sanitized serial)
├── tempad-tablet/
│   ├── .gitignore
│   └── README.md                   # Explains local WSL files synced from ~/tempad-tablet/
├── patches/
│   └── MainActivity-youtube-tile.java.snippet
├── debloat/
│   ├── README.md
│   └── diagnostic_commands.ps1     # Safe ADB checks, launcher trigger & socket inspection
├── scripts/
│   ├── sync-from-local.sh          # Pulls real ~/tempad-tablet/ sources from WSL 2
│   └── sync-from-local.ps1         # Pulls blocked_packages.txt & undo_debloat.ps1 (Windows)
└── docs/
    ├── PROTOCOL.md                 # Wire protocol & planned BOT|* assistant extension
    ├── SETUP_AND_UPLOAD.md         # Local sync, secret hygiene & GitHub upload guide
    ├── TROUBLESHOOTING.md          # SM-T231 & MinGW/msvc lessons learned
    └── ROADMAP.md                  # Jarvis/Friday animated avatar sprite & future plans
```

---

## Quick Start

### 1. Build & Run the Windows Daemon (`tempad-pc`)

**Prerequisites:** Windows 10/11, ADB Platform Tools in `PATH`, Rust (`rustup`), and **Visual Studio 2022 Build Tools** with the *Desktop development with C++* workload (recommended over MinGW cross-compilation; see [`docs/TROUBLESHOOTING.md`](docs/TROUBLESHOOTING.md)).

1. Set `TABLET_SERIAL` in `tempad-pc/src/main.rs` to your tablet's serial from `adb devices`.
2. Ensure `SHARED_SECRET` matches `TemPadData.java` on the tablet.
3. Build and run in PowerShell:

```powershell
cd tempad-pc
cargo build --release
.\target\release\tempad-pc.exe
```

When the tablet is connected via USB and unlocked, the console prints:

```text
[TEMPAD-PC] USB deck authenticated & linked.
```

Switch to **`[3] DECK`** on the tablet to view live CPU%/RAM% and tap controls.

### 2. Build & Install the Tablet APK (`tempad-tablet`)

Once you sync your local Android files into `tempad-tablet/` (using `scripts/sync-from-local.sh` inside Ubuntu WSL 2):

```bash
cd tempad-tablet
./build.sh
cp build/tempad.apk /mnt/c/Users/<YourUser>/Desktop/tempad.apk
```

Then install via Windows PowerShell:

```powershell
adb install -r "$env:USERPROFILE\Desktop\tempad.apk"
adb shell am start -n com.tva.tempad/.MainActivity
```

> **Important:** Keep your original `debug.keystore` backed up privately (never commit it). Android refuses `adb install -r` in-place upgrades if the APK is signed with a different key, forcing an uninstall that wipes saved tasks and alarms.

---

## Security Notes

- **USB-only transport:** `tempad-pc` opens no LAN or Wi-Fi ports.
- **No secret material in Git:** `.gitignore` blocks `debug.keystore`, `*.apk`, `*.exe`, `target/`, and `build/`. Before pushing to a **public** repository, rotate `SHARED_SECRET` in both `TemPadData.java` and `tempad-pc/src/main.rs`, and replace your real ADB serial with a placeholder (or keep the repository private).
- **Do not block critical Android system packages:** Keep `com.android.systemui`, `com.android.settings`, and `com.android.keyguard` unblocked. Disable the swipe lock screen through **Settings → Lock screen → Screen lock → None** instead.

---

## Roadmap

- Animated **Jarvis / Friday** amber sprite or procedural `Canvas` waveform driven by `BOT|<STATE>` messages over the existing `:9000` USB bridge.
- Optional Windows auto-start (Startup shortcut or Task Scheduler) for `tempad-pc.exe`.
- Optional `[5] SYS` control dashboard inside TemPad OS (brightness, volume, battery status, toggles) and upgraded `.wav` sound effects.

See [`docs/ROADMAP.md`](docs/ROADMAP.md) for details.

---

## License

MIT License — Copyright (c) 2026 Aditya Singh. See [`LICENSE`](LICENSE).
