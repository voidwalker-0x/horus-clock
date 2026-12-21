# Changelog

All notable changes to **Horus** are documented in this file.

## [1.0.2] - 2026-12-21

### Added
- In-app installer download with pure-Rust FIPS 180-4 SHA-256 verification against `SHA256SUMS.txt` and automatic installer launch (no browser redirect).
- Startup cleanup for stale installer files inside the local `updates/` directory.

### Fixed
- Prioritized `HorusSetup-*.exe` over the portable `horus.exe` when selecting GitHub Release update assets.

## [1.0.1] - 2026-12-21

### Added
- Replaced the test trigger button with **Disable all** and **Enable all** controls in the Alarms view.
- Automatic chronological sorting of alarms by time of day.
- Expanded custom offline audio decoding via Symphonia (`symphonia-all`) supporting `.mp3`, `.wav`, `.ogg`, `.flac`, `.m4a`, and `.aac`, independent of Windows Media Player.

### Fixed
- Manual time picker editing in the alarm modal (autofill suppression, consistent digit size, focus/select behavior, and Enter/click save).
- Unlocked weekday repeat buttons when "Repeat alarm" is unchecked (clicking a day now toggles repeat automatically).
- Prevented alarm and city modals from closing accidentally when dragging a text selection outside the modal border.
- Lazy audio output stream handling with in-memory buffering and ID3v2/MPEG frame sync fallback for custom MP3 files.

## [1.0.0] - 2026-12-07

### Added
- Pure Rust desktop core (`tao` + `wry` + `rodio` + `tray-icon` + `windows-sys`) with zero external runtime dependencies on Windows 11.
- Six core views: **Focus Sessions**, **Timer**, **Alarms**, **Stopwatch**, **World Clock**, and **Settings**.
- Native Windows Task Scheduler alarms (`\Horus\Alarm_<id>`) that wake the screen and ring in a continuous loop even when the app is completely closed.
- Support for popup-only alarm mode (`Scenario::Alarm` interactive toast with Snooze / Dismiss) or centered Always-on-Top alarm window.
- Always-on-Top **Compact Mini Floating** mode (`368×495`) and system tray integration.
- Clean-room **Natural Earth 50m** borderless world map with smooth solar day/night terminator.
- Multi-language support: **English** (default), **Português (Brasil)**, **Español**, and **Français**.
- Built-in stereo Web Audio focus soundscapes (**Rain**, **Brown noise**, **Fireplace**) with dedicated ambient volume control + drop-in `.wav`/`.mp3` override support.
- Multi-language Windows 11 installer (`HorusSetup-1.0.0.exe`).
