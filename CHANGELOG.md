# Changelog

## v0.1.0 — 2026-12-27

### Added
- Native Windows `msvc` build of `tempad-pc` Rust daemon (`hmac = "0.12"`, `sha2 = "0.10"`).
- `OPEN_YT` opcode in `tempad-pc/src/main.rs` launching YouTube in default Windows browser via `explorer`.
- Split `[3] DECK` launcher section in `MainActivity.java` adding a dedicated `YOUTUBE` tile alongside `VS CODE` and `TERMINAL`.
- Repository scaffolding, wire protocol docs, troubleshooting notes, roadmap, diagnostics script, and local file sync scripts.

### Fixed
- **SM-T231 audio playback:** Switched `TemPadAudio.java` from `22050 Hz` mono `MODE_STATIC` to `44100 Hz` stereo `MODE_STREAM` to match Marvell audio hardware.
- **Default launcher setup (jammed Home button):** Triggered home chooser via `adb shell input keyevent 3`, set TemPad OS as default `HOME`, verified across reboot, and froze `com.sec.android.app.launcher` via `pm block`.
- **Rust startup crash (`0xC0000005`):** Replaced MinGW cross-compile (`rustc 1.101.0` + `GCC 13-win32`, crashing on TLS read in `std::rt::lang_start_internal`) with native Windows `msvc` build via Visual Studio Build Tools.
- **Lock screen bypass:** Disabled Android swipe lock screen via **Settings → Lock screen → Screen lock → None** so waking jumps straight into TemPad OS.

### Cleaned Up
- Removed crashing `tempad-pc/target/x86_64-pc-windows-gnu/` build artifacts, WSL `x86_64-pc-windows-gnu` Rust target, and `gcc-mingw-w64-x86-64`.
- Archived `blocked_packages.txt`, `undo_debloat.ps1`, and spare `debug.keystore` into `Documents\tempad-backup\`.
- Cleared temporary Desktop staging files and WSL `~/tempad-tablet/build/`.
