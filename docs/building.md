# Building Horus from Source

## Prerequisites

- **Windows 10 / 11 (x64)** with Microsoft Edge WebView2 Runtime (pre-installed on Windows 11)
- **Rust toolchain** (`stable-x86_64-pc-windows-msvc`, Rust 1.82+) via [rustup](https://rustup.rs/)
- **Visual Studio Build Tools 2022** with the *Desktop development with C++* workload
- **Node.js** (optional, for syntax validation of `assets/*.js`)
- **Inno Setup 6** (optional, only required to build `HorusSetup-1.0.0.exe`)

## Build & Test Commands

```powershell
# Run unit tests
cargo test

# Build optimized standalone binary -> target\release\horus.exe
cargo build --release

# Regenerate multi-resolution icon (.ico/.png/.rgba) if edited
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\generate_icons.ps1

# Build full Windows 11 installer -> dist\HorusSetup-1.0.0.exe
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build_installer.ps1
```

## Project Layout

- `src/` — Pure Rust desktop core (`main.rs`, `models.rs`, `audio.rs`, `scheduler.rs`, `storage.rs`, `tray.rs`, `updater.rs`, `win_native.rs`)
- `assets/` — Embedded UI (`index.html`, `horus.css`, `i18n.js`, `app.js`), icons, Natural Earth `world_map.png`
- `installer/horus.iss` — Multi-language Inno Setup 6 installer script
