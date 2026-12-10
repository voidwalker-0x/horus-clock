<p align="center">
  <img src="docs/banner.svg" alt="Horus Clock — Desktop Clock and Focus Timer for Windows 11" width="100%" />
</p>

<h1 align="center">Horus Clock</h1>
<h3 align="center">A quiet desktop clock and focus timer for Windows 11.</h3>

<p align="center">
  <strong>Horus Clock</strong> is a free, open-source Rust desktop clock for Windows 11 with a focus timer, live solar world clock, 1/100s stopwatch, and native alarms that ring even when closed. It runs offline by default with no account required.
</p>

<p align="center">
  <a href="https://github.com/voidwalker-0x/horus-clock/releases/latest">
    <img src="https://img.shields.io/github/v/release/voidwalker-0x/horus-clock?label=latest%20release&color=ea580c" alt="Latest Release" />
  </a>
  <a href="https://github.com/voidwalker-0x/horus-clock/releases">
    <img src="https://img.shields.io/github/downloads/voidwalker-0x/horus-clock/total?label=downloads&color=ea580c" alt="Downloads" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-GPL--3.0-blue" alt="License: GPL-3.0" />
  </a>
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20WebView2-f59e0b" alt="Built with Rust" />
  <img src="https://img.shields.io/badge/platform-Windows%2011%20(x64)-1c1917" alt="Windows 11" />
</p>

<p align="center">
  <a href="https://github.com/voidwalker-0x/horus-clock/releases/latest"><strong>Download</strong></a> &nbsp;·&nbsp;
  <a href="https://horus-clock.pages.dev/">Website</a> &nbsp;·&nbsp;
  <a href="#features">Features</a> &nbsp;·&nbsp;
  <a href="docs/building.md">Build Guide</a> &nbsp;·&nbsp;
  <a href="docs/languages.md">Languages</a>
</p>

## Features

| Feature | What it does |
| --- | --- |
| **Circular 60fps Timer** | Circular dial with 1m, 3m, 5m, 10m, 25m, and 60m presets, saved custom timers, and an Always-on-Top **Compact Mini Mode** |
| **Closed-App Windows Alarms** | Registers native tasks in **Windows Task Scheduler** (`\Horus\Alarm_<id>`) with `WakeToRun`, so alarms ring even when Horus Clock is closed |
| **Popup or Centered Ring Window** | Choose between a centered Always-on-Top alert window or a Windows Toast notification with **Snooze** and **Dismiss** buttons |
| **Focus Sessions & Ambient Sound** | 15 to 60 minute focus countdowns, live minute-by-minute daily goal tracking, persistent task list, and stereo **Rain**, **Brown Noise**, and **Fireplace** loops |
| **Precision Stopwatch** | Centisecond (`1/100s`) dial capped at `99:59:59.99` with adaptive digit sizing and lap delta tracking |
| **Solar World Clock** | **Natural Earth** world map with a real-time solar day/night terminator, city pins, and a timezone comparison slider |
| **10 Original Chimes + Custom Audio** | Ships with 10 polyphonic pure-Rust chimes and lets you drop your own `.wav` or `.mp3` files through the folder button in Settings or the alarm dialog |
| **4 Built-in Languages** | **English** (default), **Português (Brasil)**, **Español**, and **Français**, matching the installer language and switchable in Settings |

## Download & Install

1. Download `HorusSetup-1.0.0.exe` (or the portable `horus.exe`) from [**Latest Release**](https://github.com/voidwalker-0x/horus-clock/releases/latest).
2. Run the installer and pick your preferred language (**English**, **Português (Brasil)**, **Español**, or **Français**).
3. Launch **Horus Clock** from the Start Menu or Desktop shortcut.

> **Windows SmartScreen note:** Because Horus Clock is an independent open-source project without a commercial EV code-signing certificate, Windows SmartScreen may show *"Windows protected your PC"* on first launch. Click **More info, then Run anyway** (or verify the published `SHA256SUMS.txt` checksum in each GitHub Release).

## Build It Yourself

```powershell
cargo test             # run unit tests
cargo build --release  # build target\release\horus.exe
```

Requires **Windows 11 (or Windows 10 with WebView2)**, **Rust 1.82+**, and **Visual Studio Build Tools 2022**. Full build and Inno Setup installer instructions are in [docs/building.md](docs/building.md).

## Custom Sounds

You can replace built-in chimes or add custom `.wav` and `.mp3` files by clicking the sounds folder shortcut in **Settings** or the **Add/Edit Alarm** dialog (stored under `%APPDATA%\Horus\sounds\`, or next to `horus.exe` for portable installs). See [assets/sounds/README.md](assets/sounds/README.md) for the exact override filenames.

## Privacy

Horus Clock does not collect telemetry, require an account, or make network calls in the background. Alarms, timers, tasks, and preferences stay locally on your PC, and update checks run only when you click **Check for updates** in Settings. Read the full [Privacy Policy](https://horus-clock.pages.dev/privacy.html).

## Contributing

- **Report a bug:** open an [Issue](https://github.com/voidwalker-0x/horus-clock/issues) with your Windows version and steps to reproduce.
- **Write code:** fork the repository, create a branch, run `cargo test`, and submit a pull request. See [CONTRIBUTING.md](CONTRIBUTING.md).
- **Translate:** Horus Clock ships in 4 languages; add yours via [docs/languages.md](docs/languages.md).

## Disclaimer & Legal Notice

Horus Clock is an independent open-source project maintained by the community. It is **not** a Microsoft product, and it is **not** affiliated with, endorsed by, or derived from Microsoft Corporation or the built-in Microsoft Windows Clock source code or assets.

- All code, UI, icons, synthesized chimes, and ambient audio in this repository were written from scratch.
- The World Clock silhouette uses **Public Domain** cartographic vectors from [Natural Earth](https://www.naturalearthdata.com/).
- Horus Clock is free software: anyone may inspect, modify, and redistribute it under the terms of **GNU GPL-3.0**.

## License

Horus Clock is licensed under the **GNU General Public License v3.0 (GPL-3.0)**. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for full details.
