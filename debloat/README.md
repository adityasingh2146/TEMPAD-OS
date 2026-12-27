# SM-T231 Debloat & Launcher Notes

The tablet runs with ~105 unused packages frozen via `pm block` (reversible with `pm unblock`). Your actual `blocked_packages.txt` and `undo_debloat.ps1` files were moved into `Documents\tempad-backup\` during cleanup.

To include them in this repository, run `scripts/sync-from-local.ps1` from Windows PowerShell.

## Key Rules

- **Set TemPad OS as default `HOME` first, reboot-test, then freeze TouchWiz:**
  - `adb shell input keyevent 3` (works even with a stuck physical Home button)
  - Pick **TemPad OS → Always**
  - `adb reboot` and verify it lands in TemPad OS
  - `adb shell pm block com.sec.android.app.launcher`
  - Undo: `adb shell pm unblock com.sec.android.app.launcher`
- **Never run `pm block` on:**
  - `com.android.systemui`
  - `com.android.settings`
  - `com.android.keyguard`
- **Lock screen removal:** Use **Settings → Lock screen → Screen lock → None** (if greyed out, **General → Security → Clear credentials**).
- **Boot animation:** Left stock Samsung `.qmg` — modifying `/system` or bootloader partitions requires root and risks bootloops, especially risky when the physical Home button cannot easily trigger Recovery/Download Mode combos.
