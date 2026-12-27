# Troubleshooting & Lessons Learned

Real issues encountered while building TemPad OS on **Samsung SM-T231 (Android 4.4.2)** + **ThinkPad E14 Gen 8 (Windows 11)**, and how each was resolved.

---

## 1. Silent Audio on SM-T231
- **Symptom:** System ringtones played normally, but TemPad SFX/alarms stayed silent.
- **Cause:** `22050 Hz` mono `MODE_STATIC` AudioTrack setup conflicted with the SM-T231's Marvell audio path.
- **Fix:** Rewrote `TemPadAudio.java` to use **`44100 Hz` stereo `MODE_STREAM`**.

## 2. Stuck Physical Home Button
- **Symptom:** Physical Home button was stuck pressed in, preventing the normal launcher chooser dialog.
- **Fix:** Fired virtual Home via ADB (`adb shell input keyevent 3` or `adb shell am start -a android.intent.action.MAIN -c android.intent.category.HOME`), picked **TemPad OS → Always**, verified reboot, then froze TouchWiz (`adb shell pm block com.sec.android.app.launcher`).
- **Caution:** Avoid Volume+Power combos on reboot if the switch feels jammed, since Samsung treats Home+VolUp/VolDown as Recovery/Download triggers.

## 3. Port `9000` Missing from `/proc/net/tcp`
- **Symptom:** `DeckBridgeService` appeared running, yet `adb shell cat /proc/net/tcp | Select-String "2328"` returned nothing.
- **Cause:** On KitKat, Java sockets often bind dual-stack IPv4-mapped IPv6 addresses.
- **Fix:** Check `/proc/net/tcp6` instead — `::ffff:127.0.0.1:9000` shows up as `:2328` in state `0A` (`LISTEN`).

## 4. MinGW Cross-Compiled `tempad-pc.exe` Crashing (`0xC0000005`)
- **Symptom:** Both release and debug `x86_64-pc-windows-gnu` binaries compiled from Ubuntu WSL 2 exited immediately with zero output and code `-1073741819` (`0xC0000005`). `objdump` showed only standard Windows DLLs, and CodeIntegrity logs were empty.
- **Cause:** Disassembly at fault offset `0x48706` traced to `std::rt::lang_start_internal` dereferencing the Thread Local Storage (`%gs:0x58`) slot before `main()` ran — a compatibility mismatch between `rustc 1.101.0` and Ubuntu's `x86_64-w64-mingw32-gcc (GCC) 13-win32` linker even with `-C link-self-contained=no`.
- **Fix:** Installed **Visual Studio 2022 Build Tools** (*Desktop development with C++*) and built natively with `cargo build --release` (`msvc` target).

## 5. Tablet Shows `[OFFLINE]` After `adb install -r`
- **Symptom:** Updating the APK and running `adb shell am force-stop com.tva.tempad` left `[3] DECK` on `[OFFLINE]`.
- **Cause:** Force-stopping kills `DeckBridgeService` and drops the socket; also verify the native `target\release\tempad-pc.exe` process is running (not the old MinGW binary).
- **Fix:** Launch `com.tva.tempad/.MainActivity`, ensure `target\release\tempad-pc.exe` is running, verify `adb forward --list` and `/proc/net/tcp6`.

## 6. Stock Lock Screen Reappearing on Wake
- **Fix:** Open **Settings → Lock screen → Screen lock → None** (via top-edge swipe or `adb shell am start -a android.settings.SETTINGS`). Do **not** run `pm block` on `com.android.keyguard` or `com.android.systemui`.

## 7. Why Stock Samsung Boot Animation Was Kept
- SM-T231 uses proprietary `.qmg` boot files in `/system/media/` and a bootloader splash partition — not standard `bootanimation.zip`. Modifying them requires root and Odin/TWRP recovery access, which is risky without a working physical Home button.
