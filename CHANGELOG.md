# Changelog

All notable changes to **Horus** are documented in this file.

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
