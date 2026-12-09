# Third-Party Notices

Horus is built using open-source libraries and public-domain geographic data. We gratefully acknowledge their authors and maintainers:

## Rust Crates

All Rust dependencies declared in `Cargo.toml` are licensed under **MIT** or **Apache-2.0** (both compatible with GNU GPL-3.0):

- `anyhow` — MIT OR Apache-2.0
- `chrono` — MIT OR Apache-2.0
- `rodio` — MIT OR Apache-2.0
- `serde` & `serde_json` — MIT OR Apache-2.0
- `tao` — Apache-2.0
- `tauri-winrt-notification` — MIT OR Apache-2.0
- `thiserror` — MIT OR Apache-2.0
- `tray-icon` — MIT OR Apache-2.0
- `windows-sys` — MIT OR Apache-2.0
- `winresource` — MIT
- `wry` — Apache-2.0 OR MIT

## Cartography

- **World Map (`assets/world_map.png`)** — Generated cleanly from **Natural Earth** 1:50m physical land vectors (`ne_50m_land`), which are in the **Public Domain** (<https://www.naturalearthdata.com/about/terms-of-use/>).

## Alarm Chimes

- **Built-in Chimes (`sounds/alarms/01_chimes.mp3` – `10_ascending.mp3`)** — Original alarm chimes created for Horus and distributed under **GNU GPL-3.0**.

## Ambient Audio

- **Rain (`sounds/ambient/rain.ogg`)** — *"Soft Rain Loop"* by **`_lynks`** (<https://freesound.org/people/_lynks/sounds/595717/>), licensed under **Creative Commons 0 (CC0 1.0)** (<https://creativecommons.org/publicdomain/zero/1.0/>).
- **Brown Noise (`sounds/ambient/brown_noise.mp3`)** — *"Brown Noise"* by **`tracyradio`** (<https://freesound.org/people/tracyradio/sounds/737409/>), licensed under **Creative Commons 0 (CC0 1.0)** (<https://creativecommons.org/publicdomain/zero/1.0/>).
- **Fireplace (`sounds/ambient/fireplace.mp3`)** — *"chimney fire.wav"* by **`reinsamba`** (<https://freesound.org/people/reinsamba/sounds/18766/>), licensed under **Creative Commons Attribution 4.0 (CC BY 4.0)** (<https://creativecommons.org/licenses/by/4.0/>). Transcoded to MP3 (160 kbps) from the original WAV for bundle size.

## Windows Installer

- **Inno Setup 6** — Used to package `HorusSetup-1.0.0.exe` (`installer/horus.iss`) under the Inno Setup License (<https://jrsoftware.org/files/is/license.txt>).
