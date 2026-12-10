# Horus Clock Discoverability & Repo Rename Guide

This document tracks manual GitHub settings and the preparation checklist for renaming `voidwalker-0x/horus` to `voidwalker-0x/horus-clock` (not yet executed).

---

## 1. Manual GitHub Settings (Paste into Repository UI)

Open `https://github.com/voidwalker-0x/horus` and click the gear icon next to **About**:

- **Website:**
  ```text
  https://horus-clock.pages.dev/
  ```
- **Description:**
  ```text
  Minimalist desktop clock, focus timer, world clock, and native alarms for Windows 11.
  ```
- **Topics:**
  ```text
  windows-11, clock, alarm-clock, focus-timer, pomodoro, world-clock, rust, offline, desktop-app
  ```
- **Social preview image (`Settings -> General -> Social preview`):**
  No PNG or JPG hero screenshot currently exists in this repository (`docs/banner.svg` is SVG-only, and `assets/` only contains app icons and `world_map.png`). Capture a `1280x640` PNG screenshot of the Horus Clock window, upload it under **Settings -> General -> Social preview**, and optionally add it to the website folder later as `og:image` and `twitter:image`.

---

## 2. Planned Repository Rename (`voidwalker-0x/horus` -> `voidwalker-0x/horus-clock`)

- **Current repository:** `voidwalker-0x/horus`
- **Target repository name:** `voidwalker-0x/horus-clock`

### What GitHub redirects automatically
When you rename a repository in **Settings -> General -> Repository name**, GitHub automatically redirects:
- Web URLs (`/voidwalker-0x/horus`, `/releases`, `/issues`, `/tags`)
- Git fetch/push URLs (`git remote`)
- GitHub API calls and `shields.io` badge lookups

**Important condition:** Do **not** create a new repository named `horus` under `voidwalker-0x`, or GitHub removes those redirects immediately. Hardcoded allowlists in compiled binaries (`src/updater.rs`) still expect `voidwalker-0x/horus` until the next app release (`v1.0.1` / `v1.1.0`), so update all files below in the first commit after renaming.

### Files and references that must be updated after the rename

#### Rust App & Repo (`horus/`)
| File | What to update |
| --- | --- |
| `Cargo.toml` | `repository = "https://github.com/voidwalker-0x/horus"` -> `horus-clock` |
| `README.md` | Release badges, Download, Latest Release, and Issue links (`voidwalker-0x/horus` -> `horus-clock`) |
| `SECURITY.md` | GitHub Security Advisories link |
| `installer/horus.iss` | `AppPublisherURL`, `AppSupportURL`, and `AppUpdatesURL` |
| `src/updater.rs` | `LATEST_RELEASE_API_URL`, `RELEASES_PAGE_URL`, `is_allowed_external_url()` prefix checks (keeping `horus` redirect fallback or migrating to `horus-clock`), and unit tests |

#### Website (`site/` on `gh-pages`)
| File | What to update |
| --- | --- |
| `index.html` | Navbar GitHub link, Download CTA links, footer Source/Releases/Issues links, and JSON-LD `downloadUrl` / `codeRepository` |
| `privacy.html` | Footer Source/Releases/Issues links |
| `site.js` | `ALLOWED_PREFIX` (`https://github.com/voidwalker-0x/horus/releases/download/`) and `fetch(...)` GitHub Releases API URL |

#### Local & Hosting Configuration
- Update local Git remote URL in both local folders:
  ```powershell
  git remote set-url origin https://voidwalker-0x@github.com/voidwalker-0x/horus-clock.git
  ```
- Reconnect or verify the Cloudflare Pages Git source for `horus-clock` (`Workers & Pages -> horus-clock -> Settings -> Builds & deployments`) points to `voidwalker-0x/horus-clock` (`gh-pages` branch).
