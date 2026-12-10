# Security Policy

## Supported Versions

| Version | Supported |
| --- | --- |
| 1.0.x | ✅ Yes |

## Architecture & Attack Surface

- Horus runs **100% offline** with zero telemetry, zero external API calls, and zero account authentication.
- Local state is stored in `%APPDATA%\Horus\state.json`.
- Custom audio overrides are strictly resolved from pre-defined allowlisted filenames (`01_chimes`–`10_ascending`, `rain`, `brown_noise`, `fireplace`) with no arbitrary file reads or shell expansion.
- Windows Task Scheduler XML files escape all paths and arguments safely.

## Reporting a Vulnerability

If you discover a security issue, please report it privately via [GitHub Security Advisories](https://github.com/voidwalker-0x/horus-clock/security/advisories/new) rather than opening a public issue.
