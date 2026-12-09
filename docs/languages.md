# Translating Horus

Horus currently ships with:

- **English (`en`)** — Default
- **Português (Brasil) (`pt-BR`)**
- **Español (`es`)**
- **Français (`fr`)**

## How to Add a New Language

1. Open [`assets/i18n.js`](../assets/i18n.js) and copy the `en` object to a new language code (e.g., `de`, `it`, `ja`).
2. Translate all strings, keeping placeholders such as `{m}`, `{done}`, `{total}`, `{n}`, `{name}`, and `{label}` intact.
3. Add `<option value="<code>">Language Name</option>` to `#setting-language` in [`assets/index.html`](../assets/index.html).
4. Add matching native labels for:
   - Countdown prefix (`Rings in` / `Disabled`) in [`src/scheduler.rs`](../src/scheduler.rs)
   - Tray menu items in [`src/tray.rs`](../src/tray.rs)
   - Interactive Toast buttons in [`src/win_native.rs`](../src/win_native.rs) and toast body in [`src/main.rs`](../src/main.rs)
5. Optional: add the corresponding `.isl` line under `[Languages]` in [`installer/horus.iss`](../installer/horus.iss).
6. Run `node --check assets/i18n.js` and `cargo test`, then open a Pull Request!
