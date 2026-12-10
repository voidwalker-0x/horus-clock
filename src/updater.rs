use crate::storage::log_event;
use serde::Serialize;
use serde_json::Value;
use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_API_URL: &str =
    "https://api.github.com/repos/voidwalker-0x/horus-clock/releases/latest";
pub const RELEASES_PAGE_URL: &str = "https://github.com/voidwalker-0x/horus-clock/releases";

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct UpdateCheckResult {
    pub status: String, // "available" | "up_to_date" | "error"
    pub current_version: String,
    pub latest_version: String,
    pub release_notes: String,
    pub download_url: String,
    pub release_url: String,
    pub error_code: String, // "" | "network" | "http"
    pub silent: bool,
}

fn parse_semver_tuple(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next().unwrap_or("");
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(latest_tag: &str, current: &str) -> bool {
    match (parse_semver_tuple(latest_tag), parse_semver_tuple(current)) {
        (Some(latest), Some(cur)) => latest > cur,
        _ => false,
    }
}

fn truncate_notes(raw: &str, max_chars: usize) -> String {
    let cleaned = raw.trim();
    if cleaned.chars().count() <= max_chars {
        return cleaned.to_string();
    }
    let prefix: String = cleaned.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{}…", prefix.trim_end())
}

pub fn parse_release_payload(body: &str, current_version: &str, silent: bool) -> UpdateCheckResult {
    let Ok(val) = serde_json::from_str::<Value>(body) else {
        return UpdateCheckResult {
            status: "error".to_string(),
            current_version: current_version.to_string(),
            latest_version: current_version.to_string(),
            release_notes: String::new(),
            download_url: RELEASES_PAGE_URL.to_string(),
            release_url: RELEASES_PAGE_URL.to_string(),
            error_code: "http".to_string(),
            silent,
        };
    };

    let tag_raw = val
        .get("tag_name")
        .and_then(Value::as_str)
        .unwrap_or(current_version)
        .trim();
    let latest_version = tag_raw.trim_start_matches(['v', 'V']).to_string();
    let release_url = val
        .get("html_url")
        .and_then(Value::as_str)
        .filter(|u| is_allowed_external_url(u))
        .unwrap_or(RELEASES_PAGE_URL)
        .to_string();
    let release_notes = val
        .get("body")
        .and_then(Value::as_str)
        .map(|b| truncate_notes(b, 500))
        .unwrap_or_default();

    let exe_asset = val
        .get("assets")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter().find_map(|item| {
                let name = item.get("name").and_then(Value::as_str).unwrap_or("");
                let url = item.get("browser_download_url").and_then(Value::as_str)?;
                if name.to_ascii_lowercase().ends_with(".exe") && is_allowed_external_url(url) {
                    Some(url.to_string())
                } else {
                    None
                }
            })
        });

    let available = is_newer_version(tag_raw, current_version);

    UpdateCheckResult {
        status: if available {
            "available".to_string()
        } else {
            "up_to_date".to_string()
        },
        current_version: current_version.to_string(),
        latest_version: if latest_version.is_empty() {
            current_version.to_string()
        } else {
            latest_version
        },
        release_notes,
        download_url: exe_asset.unwrap_or_else(|| release_url.clone()),
        release_url,
        error_code: String::new(),
        silent,
    }
}

pub fn check_for_updates(silent: bool) -> UpdateCheckResult {
    let user_agent = format!("Horus-Clock/{CURRENT_VERSION}");
    let curl_exe = crate::win_native::system32_exe("curl.exe");
    let output = Command::new(curl_exe)
        .args([
            "-sS",
            "-L",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-time",
            "8",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: {user_agent}"),
            "-w",
            "\n%{http_code}",
            RELEASES_API_URL,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(out) = output else {
        log_event(
            "WARN",
            "updater::check_for_updates",
            "failed to spawn curl.exe",
        );
        return UpdateCheckResult {
            status: "error".to_string(),
            current_version: CURRENT_VERSION.to_string(),
            latest_version: CURRENT_VERSION.to_string(),
            release_notes: String::new(),
            download_url: RELEASES_PAGE_URL.to_string(),
            release_url: RELEASES_PAGE_URL.to_string(),
            error_code: "network".to_string(),
            silent,
        };
    };

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        log_event(
            "WARN",
            "updater::check_for_updates",
            &format!("curl exited {}: {}", out.status, stderr.trim()),
        );
        return UpdateCheckResult {
            status: "error".to_string(),
            current_version: CURRENT_VERSION.to_string(),
            latest_version: CURRENT_VERSION.to_string(),
            release_notes: String::new(),
            download_url: RELEASES_PAGE_URL.to_string(),
            release_url: RELEASES_PAGE_URL.to_string(),
            error_code: "network".to_string(),
            silent,
        };
    }

    let raw = String::from_utf8_lossy(&out.stdout);
    let trimmed = raw.trim_end();
    let (body, code) = match trimmed.rsplit_once('\n') {
        Some((b, c)) => (b, c.trim()),
        None => ("", trimmed),
    };

    match code {
        "200" => parse_release_payload(body, CURRENT_VERSION, silent),
        "404" => UpdateCheckResult {
            status: "up_to_date".to_string(),
            current_version: CURRENT_VERSION.to_string(),
            latest_version: CURRENT_VERSION.to_string(),
            release_notes: String::new(),
            download_url: RELEASES_PAGE_URL.to_string(),
            release_url: RELEASES_PAGE_URL.to_string(),
            error_code: String::new(),
            silent,
        },
        other => {
            log_event(
                "WARN",
                "updater::check_for_updates",
                &format!("GitHub API returned HTTP {other}"),
            );
            UpdateCheckResult {
                status: "error".to_string(),
                current_version: CURRENT_VERSION.to_string(),
                latest_version: CURRENT_VERSION.to_string(),
                release_notes: String::new(),
                download_url: RELEASES_PAGE_URL.to_string(),
                release_url: RELEASES_PAGE_URL.to_string(),
                error_code: "http".to_string(),
                silent,
            }
        }
    }
}

pub fn is_allowed_external_url(url: &str) -> bool {
    let u = url.trim();
    if u.is_empty()
        || u.chars().any(|c| c.is_whitespace() || c.is_control())
        || u.contains("..")
        || u.contains('@')
        || u.contains('\\')
    {
        return false;
    }
    u == "https://github.com/voidwalker-0x/horus-clock"
        || u.starts_with("https://github.com/voidwalker-0x/horus-clock/")
        || u.starts_with("https://github.com/voidwalker-0x/horus-clock?")
        || u == "https://horus-clock.pages.dev"
        || u.starts_with("https://horus-clock.pages.dev/")
        || u.starts_with("https://horus-clock.pages.dev?")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_works_correctly() {
        assert!(is_newer_version("v1.0.1", "1.0.0"));
        assert!(is_newer_version("v1.2.0", "1.1.9"));
        assert!(is_newer_version("2.0.0", "1.9.9"));
        assert!(!is_newer_version("v1.0.0", "1.0.0"));
        assert!(!is_newer_version("v0.9.9", "1.0.0"));
        assert!(!is_newer_version("v1.0.0-beta.1", "1.0.0"));
    }

    #[test]
    fn parses_github_release_and_selects_exe_asset() {
        let json = r#"{
            "tag_name": "v1.1.0",
            "html_url": "https://github.com/voidwalker-0x/horus-clock/releases/tag/v1.1.0",
            "body": "Added smooth animations and GitHub updater.",
            "assets": [
                {
                    "name": "HorusSetup-1.1.0.exe",
                    "browser_download_url": "https://github.com/voidwalker-0x/horus-clock/releases/download/v1.1.0/HorusSetup-1.1.0.exe"
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://github.com/voidwalker-0x/horus-clock/releases/download/v1.1.0/SHA256SUMS.txt"
                }
            ]
        }"#;
        let res = parse_release_payload(json, "1.0.0", false);
        assert_eq!(res.status, "available");
        assert_eq!(res.latest_version, "1.1.0");
        assert!(res.download_url.ends_with("HorusSetup-1.1.0.exe"));
        assert!(res.release_notes.contains("smooth animations"));
    }

    #[test]
    fn validates_allowed_external_urls() {
        assert!(is_allowed_external_url(
            "https://github.com/voidwalker-0x/horus-clock/releases/latest"
        ));
        assert!(is_allowed_external_url(
            "https://horus-clock.pages.dev/"
        ));
        assert!(!is_allowed_external_url(
            "https://horus-clock.pages.dev.evil.com/"
        ));
        assert!(!is_allowed_external_url(
            "https://objects.githubusercontent.com/some/asset.exe"
        ));
        assert!(!is_allowed_external_url(
            "https://release-assets.githubusercontent.com/some/asset.exe"
        ));
        assert!(!is_allowed_external_url(
            "https://github.com/voidwalker-0x/horus-clock-evil"
        ));
        assert!(!is_allowed_external_url(
            "https://github.com/voidwalker-0x/horus-clock/../../attacker/repo"
        ));
        assert!(!is_allowed_external_url("https://evil.example.com/payload.exe"));
        assert!(!is_allowed_external_url("file:///C:/Windows/System32/cmd.exe"));
    }
}
