# TemPad USB Wire Protocol (v1)

Transport: newline-delimited UTF-8 text over loopback TCP port `9000` (`0x2328`), forwarded across USB via:

```powershell
adb -s <TABLET_SERIAL> forward tcp:9000 tcp:9000
```

Android 4.4.2 does not support `adb reverse`, so `DeckBridgeService` acts as the TCP **server** on the tablet and `tempad-pc.exe` connects as the TCP **client** from Windows.

---

## 1. Handshake (HMAC-SHA256)

1. **Tablet → PC:**
   ```text
   CHALLENGE:<32-char lowercase hex of 16 random bytes>
   ```
2. **PC → Tablet:** Computes `HMAC-SHA256(SHARED_SECRET, raw_nonce_bytes)` and replies:
   ```text
   AUTH:<64-char lowercase hex signature>
   ```
3. **Tablet → PC:** Verifies signature and replies:
   ```text
   AUTH_OK
   ```
   Any mismatch closes the socket immediately.

---

## 2. Steady-State Messages

### Commands (PC ← Tablet)
```text
CMD|<OPCODE>
```

### Acknowledgements (PC → Tablet)
```text
ACK|<HUMAN_READABLE_STATUS>
```

Unknown opcodes return:
```text
ACK|BLOCKED (NOT ALLOWLISTED)
```

### Allowlisted Opcodes

| Opcode | Windows Implementation | ACK Text |
| :--- | :--- | :--- |
| `VOL_UP` | `keybd_event(0xAF)` | `VOL +` |
| `VOL_DOWN` | `keybd_event(0xAE)` | `VOL -` |
| `MUTE` | `keybd_event(0xAD)` | `MUTE TOGGLED` |
| `PLAY_PAUSE` | `keybd_event(0xB3)` | `PLAY / PAUSE` |
| `NEXT` | `keybd_event(0xB0)` | `NEXT TRACK` |
| `PREV` | `keybd_event(0xB1)` | `PREV TRACK` |
| `OPEN_VSCODE` | `cmd /C code` | `LAUNCHED VS CODE` |
| `OPEN_TERM` | `cmd /C start wt` | `LAUNCHED TERMINAL` |
| `OPEN_YT` | `explorer https://www.youtube.com` | `OPENED YOUTUBE` |
| `JARVIS` | Reserved stub | `JARVIS HOOK STANDBY` |
| `LOCK_PC` | `LockWorkStation()` | `WORKSTATION LOCKED` |

### Telemetry (PC → Tablet, roughly every 2 s)
```text
STAT|<cpu_pct>|<ram_pct>|<hostname_label>
```
Example:
```text
STAT|14|48|THINKPAD
```

---

## 3. Planned Extension: Assistant Avatar States (`BOT|*`)

Not yet implemented. Proposed message format for driving an animated Jarvis / Friday sprite on the tablet:

```text
BOT|IDLE
BOT|LISTENING
BOT|THINKING
BOT|SPEAKING
BOT|DONE
```
