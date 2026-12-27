# Roadmap

Ideas planned on top of the working TemPad OS + `tempad-pc` USB bridge:

1. **Animated Jarvis / Friday Avatar Sprite (Tablet)**
   - Lightweight custom Android `View` drawing either a small amber pixel-art sprite sheet (e.g., 6–12 frames) or procedural `Canvas` waveform/arc animations (much lighter on KitKat than a WebView or video loop).
   - Extend the `:9000` bridge with `BOT|IDLE`, `BOT|LISTENING`, `BOT|THINKING`, `BOT|SPEAKING`, and `BOT|DONE` state updates.
   - Wire the existing `JARVIS` deck tile in `tempad-pc/src/main.rs` to launch or trigger the assistant on the ThinkPad.

2. **Sound Design Upgrade**
   - Replace pure triangle/square synth tones in `TemPadAudio.java` with softer analog envelopes or short `.wav` clips at `44100 Hz`.

3. **Optional `[5] SYS` Dashboard Panel**
   - Window/system brightness slider, media/alarm volume sliders, battery percentage/charging indicator, `SFX`/`FX`/`CRT`/`AWAKE` toggles, and one-tap shortcut to stock Android Settings.

4. **Windows Daemon Polish**
   - Optional environment-variable overrides for `TABLET_SERIAL` and `SHARED_SECRET` so secrets never live in `src/main.rs`.
   - Silent tray/background launch via Windows Startup folder or Task Scheduler.
