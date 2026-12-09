# Custom Audio Files for Horus

Horus ships with 100% original pure-Rust synthesized alarm chimes and Web Audio stereo ambient soundscapes so the application works out-of-the-box with zero proprietary assets.

If you want to replace any chime or ambient soundscape with your own studio or Suno exports (`.wav`, `.mp3`, or `.ogg` for ambient loops), place them in either:

- `<Horus Install Folder>/sounds/` (bundled next to `horus.exe`), or
- `%APPDATA%\Horus\sounds\` (per-user override without touching program files).

## Alarm Chimes (`sounds/alarms/`)

| Sound ID | Filename (`.wav` or `.mp3`) |
| --- | --- |
| `chimes` | `01_chimes.wav` / `01_chimes.mp3` |
| `marimba` | `02_marimba.wav` / `02_marimba.mp3` |
| `chords` | `03_chords.wav` / `03_chords.mp3` |
| `tap` | `04_tap.wav` / `04_tap.mp3` |
| `jingle` | `05_jingle.wav` / `05_jingle.mp3` |
| `transition` | `06_transition.wav` / `06_transition.mp3` |
| `descending` | `07_descending.wav` / `07_descending.mp3` |
| `bounce` | `08_bounce.wav` / `08_bounce.mp3` |
| `echo` | `09_echo.wav` / `09_echo.mp3` |
| `ascending` | `10_ascending.wav` / `10_ascending.mp3` |

## Focus Ambient Soundscapes (`sounds/ambient/`)

| Sound ID | Filename (`.mp3`, `.ogg`, or `.wav`) |
| --- | --- |
| `rain` | `rain.mp3` / `rain.ogg` / `rain.wav` |
| `brown_noise` | `brown_noise.mp3` / `brown_noise.ogg` / `brown_noise.wav` |
| `fireplace` | `fireplace.mp3` / `fireplace.ogg` / `fireplace.wav` |
