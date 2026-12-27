# Safe diagnostic & setup commands for Samsung SM-T231 (Android 4.4.2) + tempad-pc

# 1. Verify USB connection & running daemon
Get-Process tempad-pc -ErrorAction SilentlyContinue | Select-Object Name, Id, Path
adb devices
adb forward --list

# 2. Check tablet service & listening socket (port 9000 == 0x2328 hex)
# KitKat Java sockets often appear under /proc/net/tcp6 as IPv4-mapped entries.
adb shell dumpsys activity services com.tva.tempad | Select-String "ServiceRecord|app="
adb shell cat /proc/net/tcp6 | Select-String "2328"

# 3. Trigger HOME picker without using physical Home button
# adb shell input keyevent 3
# adb shell am start -a android.intent.action.MAIN -c android.intent.category.HOME

# 4. Open Android Settings (or reach via top-edge swipe -> gear icon)
# adb shell am start -a android.settings.SETTINGS

# 5. Restart TemPad OS
# adb shell am force-stop com.tva.tempad
# adb shell am start -n com.tva.tempad/.MainActivity

# 6. Check audio / bridge logs
# adb logcat -d -s TemPadAudio:V AudioTrack:V AudioFlinger:W DeckBridge:V AndroidRuntime:E

# 7. Freeze / unfreeze TouchWiz Home (freeze ONLY after reboot test succeeds)
# adb shell pm block com.sec.android.app.launcher
# adb shell pm unblock com.sec.android.app.launcher
