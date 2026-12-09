<p align="center">
  <img src="docs/banner.svg" alt="Horus — Minimalist Clock & Focus App for Windows 11" width="100%" />
</p>

<h3 align="center">Time, stripped down to calm focus.</h3>

<p align="center">
  Horus is a fast, pure-Rust desktop clock for Windows 11 with a glowing circular dial, Focus Sessions, native closed-app alarms, stopwatch, and a live solar World Clock. No ads. No account. 100% offline.
</p>

<p align="center">
  <a href="https://github.com/voidwalker-0x/horus/releases/latest">
    <img src="https://img.shields.io/github/v/release/voidwalker-0x/horus?label=latest%20release&color=ea580c" alt="Latest Release" />
  </a>
  <a href="https://github.com/voidwalker-0x/horus/releases">
    <img src="https://img.shields.io/github/downloads/voidwalker-0x/horus/total?label=downloads&color=ea580c" alt="Downloads" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-GPL--3.0-blue" alt="License: GPL-3.0" />
  </a>
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20WebView2-f59e0b" alt="Built with Rust" />
  <img src="https://img.shields.io/badge/platform-Windows%2011%20(x64)-1c1917" alt="Windows 11" />
</p>

<p align="center">
  <a href="https://github.com/voidwalker-0x/horus/releases/latest"><strong>Download</strong></a> &nbsp;·&nbsp;
  <a href="https://voidwalker-0x.github.io/horus/">Website</a> &nbsp;·&nbsp;
  <a href="#features">Features</a> &nbsp;·&nbsp;
  <a href="docs/building.md">Build Guide</a> &nbsp;·&nbsp;
  <a href="docs/languages.md">Languages</a>
</p>

---

## Features

| Feature | What it does |
| --- | --- |
| **Circular 60fps Timer** | Luminous amber dial with 1m / 3m / 5m / 10m / 25m / 60m presets, custom saved timers, and an Always-on-Top **Compact Mini Mode** |
| **Closed-App Windows Alarms** | Registers native tasks in **Windows Task Scheduler** (`\Horus\Alarm_<id>`) with `WakeToRun`, so alarms ring even when Horus is completely closed |
| **Popup or Centered Ring Window** | Choose between a centered Always-on-Top ringing card or a quiet Windows Toast notification with **Snooze** / **Dismiss** buttons |
| **Focus Sessions & Ambient Sound** | Pomodoro-style countdown, daily focus goal bar, persistent task list, and studio-smooth stereo **Rain**, **Brown Noise**, and **Fireplace** soundscapes |
| **Precision Stopwatch** | Centisecond (`1/100s`) dial capped cleanly at `99:59:59.99` with adaptive scaling and lap delta tracking |
| **Solar World Clock** | Borderless **Natural Earth** world map with a smooth real-time solar day/night terminator, teardrop city pins, and timezone comparison slider |
| **10 Original Chimes + Custom Drop-In** | Ships with 10 distinct polyphonic pure-Rust chimes and lets you drop in your own `.wav` / `.mp3` files under `sounds/` |
| **4 Built-in Languages** | **English** (default), **Português (Brasil)**, **Español**, and **Français**, switchable live in Settings |

---

## Download & Install

1. Download **`HorusSetup-1.0.0.exe`** (or portable `horus.exe`) from [**Latest Release**](https://github.com/voidwalker-0x/horus/releases/latest).
2. Run the installer and pick your preferred language (**English**, **Português (Brasil)**, **Español**, or **Français**).
3. Launch **Horus** from the Start Menu or Desktop shortcut.

> **Windows SmartScreen note:** Because Horus is an independent open-source project without an expensive paid EV code-signing certificate, Windows SmartScreen may show *"Windows protected your PC"* on the first launch. Click **More info → Run anyway** (or verify the published `SHA256SUMS.txt` checksum in each GitHub Release).

---

## Build It Yourself

```powershell
cargo test             # run unit tests
cargo build --release  # build target\release\horus.exe
```

Requires **Windows 11 (or Windows 10 with WebView2)**, **Rust 1.82+**, and **Visual Studio Build Tools 2022**. Full build & Inno Setup installer instructions are in [docs/building.md](docs/building.md).

---

## Custom Sounds (Suno / Studio Overrides)

Want custom alarm melodies or ambient loops? Drop `.wav` or `.mp3` files into `%APPDATA%\Horus\sounds\alarms\` or `%APPDATA%\Horus\sounds\ambient\` (or next to `horus.exe`). See [assets/sounds/README.md](assets/sounds/README.md) for the exact filenames.

---

## Privacy

**Zero telemetry. Zero accounts. Zero network calls.** Horus stores your alarms, timers, tasks, and preferences strictly locally in `%APPDATA%\Horus\state.json`. Read the full [Privacy Policy](https://voidwalker-0x.github.io/horus/privacy.html).

---

## Contributing

- **Report a bug** — open an [Issue](https://github.com/voidwalker-0x/horus/issues) with your Windows version and steps to reproduce.
- **Write code** — fork, create a branch, run `cargo test`, and submit a pull request. See [CONTRIBUTING.md](CONTRIBUTING.md).
- **Translate** — Horus ships in 4 languages; add yours via [docs/languages.md](docs/languages.md).

---

## Disclaimer & Legal Notice

Horus is an independent open-source project maintained by the community. It is **not** a Microsoft product, and it is **not** affiliated with, endorsed by, or derived from Microsoft Corporation or the built-in Microsoft Windows Clock source code or assets.

- All code, UI, icons, synthesized chimes, and ambient audio in this repository were written cleanly from scratch.
- The World Clock silhouette uses **Public Domain** cartographic vectors from [Natural Earth](https://www.naturalearthdata.com/).
- Horus is free software: anyone may inspect, modify, and redistribute it under the terms of **GNU GPL-3.0**.

---

## License

Horus is licensed under the **GNU General Public License v3.0 (GPL-3.0)**. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for full details.
