# Contributing to Horus

Thank you for helping improve **Horus**! Contributions of bug fixes, features, translations, and documentation are always welcome.

## Development Workflow

1. Fork the repository and create a branch from `main`:
   ```bash
   git checkout -b feat/your-feature
   ```
2. Make sure JavaScript and Rust checks pass locally before opening a pull request:
   ```powershell
   node --check assets/i18n.js
   node --check assets/app.js
   cargo test
   ```
3. Keep PRs focused and well-tested. Follow existing Rust (`cargo fmt`) and UI conventions.

## Adding Translations

Horus supports **English**, **Português (Brasil)**, **Español**, and **Français**. Want to add another language? See [docs/languages.md](docs/languages.md).

## Licensing

By contributing to Horus, you agree that your contributions will be licensed under the **GNU General Public License v3.0 (GPL-3.0)**.
