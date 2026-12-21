use crate::storage::{data_dir, log_event};
use serde::Serialize;
use serde_json::Value;
use std::fs::{self, File};
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DOWNLOAD_MAX_BYTES: &str = "62914560"; // 60 MiB safety cap

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_API_URL: &str =
    "https://api.github.com/repos/voidwalker-0x/horus-clock/releases/latest";
pub const RELEASES_PAGE_URL: &str = "https://github.com/voidwalker-0x/horus-clock/releases";
const RELEASES_DOWNLOAD_PREFIX: &str =
    "https://github.com/voidwalker-0x/horus-clock/releases/download/";

static DOWNLOAD_IN_PROGRESS: AtomicBool = AtomicBool::new(false);

struct DownloadGuard;

impl DownloadGuard {
    fn try_acquire() -> Option<Self> {
        if DOWNLOAD_IN_PROGRESS
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            Some(Self)
        } else {
            None
        }
    }
}

impl Drop for DownloadGuard {
    fn drop(&mut self) {
        DOWNLOAD_IN_PROGRESS.store(false, Ordering::SeqCst);
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct UpdateCheckResult {
    pub status: String, // "available" | "up_to_date" | "error"
    pub current_version: String,
    pub latest_version: String,
    pub release_notes: String,
    pub download_url: String,
    pub release_url: String,
    pub installer_name: String,
    pub checksum_url: String,
    pub error_code: String, // "" | "network" | "http"
    pub silent: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct UpdateDownloadStatus {
    pub stage: String, // "downloading" | "verifying" | "launching" | "error"
    pub installer_name: String,
    pub error_code: String, // "" | "busy" | "invalid_url" | "network" | "checksum_missing" | "checksum_mismatch" | "launch_failed"
}

fn empty_error_result(current_version: &str, error_code: &str, silent: bool) -> UpdateCheckResult {
    UpdateCheckResult {
        status: "error".to_string(),
        current_version: current_version.to_string(),
        latest_version: current_version.to_string(),
        release_notes: String::new(),
        download_url: RELEASES_PAGE_URL.to_string(),
        release_url: RELEASES_PAGE_URL.to_string(),
        installer_name: String::new(),
        checksum_url: String::new(),
        error_code: error_code.to_string(),
        silent,
    }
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
        return empty_error_result(current_version, "http", silent);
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

    let mut setup_asset: Option<(String, String)> = None;
    let mut fallback_exe: Option<String> = None;
    let mut checksum_url = String::new();

    if let Some(arr) = val.get("assets").and_then(Value::as_array) {
        for item in arr {
            let name = item.get("name").and_then(Value::as_str).unwrap_or("").trim();
            let Some(url) = item.get("browser_download_url").and_then(Value::as_str) else {
                continue;
            };
            let name_lower = name.to_ascii_lowercase();
            if name_lower.starts_with("horussetup")
                && name_lower.ends_with(".exe")
                && is_valid_installer_name(name)
                && is_allowed_release_download_url(url)
            {
                if setup_asset.is_none() {
                    setup_asset = Some((name.to_string(), url.trim().to_string()));
                }
            } else if name_lower.ends_with(".exe")
                && fallback_exe.is_none()
                && is_allowed_external_url(url)
            {
                fallback_exe = Some(url.trim().to_string());
            } else if name_lower == "sha256sums.txt"
                && checksum_url.is_empty()
                && is_allowed_release_download_url(url)
            {
                checksum_url = url.trim().to_string();
            }
        }
    }

    let (download_url, installer_name) = match setup_asset {
        Some((name, url)) => (url, name),
        None => (
            fallback_exe.unwrap_or_else(|| release_url.clone()),
            String::new(),
        ),
    };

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
        download_url,
        release_url,
        installer_name,
        checksum_url,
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
        return empty_error_result(CURRENT_VERSION, "network", silent);
    };

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        log_event(
            "WARN",
            "updater::check_for_updates",
            &format!("curl exited {}: {}", out.status, stderr.trim()),
        );
        return empty_error_result(CURRENT_VERSION, "network", silent);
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
            installer_name: String::new(),
            checksum_url: String::new(),
            error_code: String::new(),
            silent,
        },
        other => {
            log_event(
                "WARN",
                "updater::check_for_updates",
                &format!("GitHub API returned HTTP {other}"),
            );
            empty_error_result(CURRENT_VERSION, "http", silent)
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

pub fn is_allowed_release_download_url(url: &str) -> bool {
    let u = url.trim();
    is_allowed_external_url(u) && u.starts_with(RELEASES_DOWNLOAD_PREFIX)
}

pub fn is_valid_installer_name(name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 80 || trimmed.contains("..") {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("horussetup") || !lower.ends_with(".exe") {
        return false;
    }
    trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_')
}

// ==================== PURE-RUST FIPS 180-4 SHA-256 ====================

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

struct Sha256 {
    state: [u32; 8],
    bit_len: u64,
    buf: [u8; 64],
    buf_len: usize,
}

impl Sha256 {
    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            bit_len: 0,
            buf: [0u8; 64],
            buf_len: 0,
        }
    }

    fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for (i, chunk) in block.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let mut a = state[0];
        let mut b = state[1];
        let mut c = state[2];
        let mut d = state[3];
        let mut e = state[4];
        let mut f = state[5];
        let mut g = state[6];
        let mut h = state[7];

        for i in 0..64 {
            let big_s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(big_s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let big_s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = big_s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    fn update(&mut self, data: &[u8]) {
        self.bit_len = self.bit_len.wrapping_add((data.len() as u64).wrapping_mul(8));
        let mut offset = 0usize;

        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            offset += take;
            if self.buf_len == 64 {
                Self::compress(&mut self.state, &self.buf);
                self.buf_len = 0;
            }
        }

        while offset + 64 <= data.len() {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[offset..offset + 64]);
            Self::compress(&mut self.state, &block);
            offset += 64;
        }

        if offset < data.len() {
            let rem = data.len() - offset;
            self.buf[..rem].copy_from_slice(&data[offset..]);
            self.buf_len = rem;
        }
    }

    fn finalize(mut self) -> [u8; 32] {
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;

        if self.buf_len > 56 {
            for byte in &mut self.buf[self.buf_len..64] {
                *byte = 0;
            }
            Self::compress(&mut self.state, &self.buf);
            self.buf_len = 0;
        }

        for byte in &mut self.buf[self.buf_len..56] {
            *byte = 0;
        }
        self.buf[56..64].copy_from_slice(&self.bit_len.to_be_bytes());
        Self::compress(&mut self.state, &self.buf);

        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }
}

fn to_hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

#[cfg(test)]
fn sha256_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    to_hex_lower(&hasher.finalize())
}

fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut chunk = [0u8; 65536];
    loop {
        let n = file.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        hasher.update(&chunk[..n]);
    }
    Ok(to_hex_lower(&hasher.finalize()))
}

pub fn parse_sha256_for_asset(sums_content: &str, asset_name: &str) -> Option<String> {
    let content = sums_content.strip_prefix('\u{FEFF}').unwrap_or(sums_content);
    let target = asset_name.trim();
    for raw_line in content.lines() {
        let line = raw_line
            .strip_prefix('\u{FEFF}')
            .unwrap_or(raw_line)
            .trim();
        if line.is_empty() {
            continue;
        }
        let Some(ws_pos) = line.find(|c: char| c.is_ascii_whitespace()) else {
            continue;
        };
        let hash = &line[..ws_pos];
        let mut rest = line[ws_pos..].trim();
        if let Some(stripped) = rest.strip_prefix('*') {
            rest = stripped;
        }
        if let Some(stripped) = rest.strip_prefix("./") {
            rest = stripped;
        }
        if rest.eq_ignore_ascii_case(target)
            && hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

// ==================== DOWNLOAD & LAUNCH PIPELINE ====================

pub fn cleanup_updates_dir() {
    let dir = data_dir().join("updates");
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() {
            let _ = fs::remove_file(p);
        }
    }
}

fn emit_status<F>(on_status: &mut F, stage: &str, installer_name: &str, error_code: &str)
where
    F: FnMut(UpdateDownloadStatus),
{
    on_status(UpdateDownloadStatus {
        stage: stage.to_string(),
        installer_name: installer_name.to_string(),
        error_code: error_code.to_string(),
    });
}

pub fn download_and_launch_installer<F>(
    download_url: &str,
    checksum_url: &str,
    installer_name: &str,
    mut on_status: F,
) -> bool
where
    F: FnMut(UpdateDownloadStatus),
{
    let Some(_guard) = DownloadGuard::try_acquire() else {
        emit_status(&mut on_status, "error", installer_name, "busy");
        return false;
    };

    let dl_url = download_url.trim();
    let sum_url = checksum_url.trim();
    let name = installer_name.trim();

    if !is_allowed_release_download_url(dl_url)
        || !is_allowed_release_download_url(sum_url)
        || !is_valid_installer_name(name)
    {
        log_event(
            "WARN",
            "updater::download_and_launch_installer",
            &format!("blocked invalid update params: name={name} dl={dl_url} sum={sum_url}"),
        );
        emit_status(&mut on_status, "error", name, "invalid_url");
        return false;
    }

    emit_status(&mut on_status, "downloading", name, "");

    let user_agent = format!("Horus-Clock/{CURRENT_VERSION}");
    let curl_exe = crate::win_native::system32_exe("curl.exe");

    // 1. Fetch SHA256SUMS.txt
    let sum_out = Command::new(&curl_exe)
        .args([
            "-sS",
            "-L",
            "--fail",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-time",
            "15",
            "-H",
            &format!("User-Agent: {user_agent}"),
            sum_url,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(sum_out) = sum_out else {
        log_event(
            "WARN",
            "updater::download_and_launch_installer",
            "failed to spawn curl.exe for SHA256SUMS.txt",
        );
        emit_status(&mut on_status, "error", name, "network");
        return false;
    };
    if !sum_out.status.success() {
        let stderr = String::from_utf8_lossy(&sum_out.stderr);
        log_event(
            "WARN",
            "updater::download_and_launch_installer",
            &format!(
                "SHA256SUMS.txt download failed (exit {}): {}",
                sum_out.status,
                stderr.trim()
            ),
        );
        emit_status(&mut on_status, "error", name, "network");
        return false;
    }

    let sums_text = String::from_utf8_lossy(&sum_out.stdout);
    let Some(expected_hash) = parse_sha256_for_asset(&sums_text, name) else {
        log_event(
            "WARN",
            "updater::download_and_launch_installer",
            &format!("hash entry missing for {name} in SHA256SUMS.txt"),
        );
        emit_status(&mut on_status, "error", name, "checksum_missing");
        return false;
    };

    // 2. Prepare updates directory
    let updates_dir = data_dir().join("updates");
    if let Err(err) = fs::create_dir_all(&updates_dir) {
        log_event(
            "ERROR",
            "updater::download_and_launch_installer",
            &format!("failed to create updates dir {:?}: {err}", updates_dir),
        );
        emit_status(&mut on_status, "error", name, "network");
        return false;
    }
    cleanup_updates_dir();

    let part_path = updates_dir.join(format!("{name}.part"));
    let final_path = updates_dir.join(name);
    let part_path_str = part_path.to_string_lossy().to_string();

    // 3. Download installer executable into .part file
    let dl_out = Command::new(&curl_exe)
        .args([
            "-sS",
            "-L",
            "--fail",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-time",
            "180",
            "--max-filesize",
            DOWNLOAD_MAX_BYTES,
            "-H",
            &format!("User-Agent: {user_agent}"),
            "-o",
            &part_path_str,
            dl_url,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    match dl_out {
        Ok(out) if out.status.success() => {}
        Ok(out) => {
            let _ = fs::remove_file(&part_path);
            let stderr = String::from_utf8_lossy(&out.stderr);
            log_event(
                "WARN",
                "updater::download_and_launch_installer",
                &format!(
                    "installer download failed for {name} (exit {}): {}",
                    out.status,
                    stderr.trim()
                ),
            );
            emit_status(&mut on_status, "error", name, "network");
            return false;
        }
        Err(err) => {
            let _ = fs::remove_file(&part_path);
            log_event(
                "WARN",
                "updater::download_and_launch_installer",
                &format!("failed to spawn curl.exe for {name}: {err}"),
            );
            emit_status(&mut on_status, "error", name, "network");
            return false;
        }
    }

    // 4. Verify SHA-256
    emit_status(&mut on_status, "verifying", name, "");
    let actual_hash = match sha256_file(&part_path) {
        Ok(h) => h,
        Err(err) => {
            let _ = fs::remove_file(&part_path);
            log_event(
                "ERROR",
                "updater::download_and_launch_installer",
                &format!("failed to hash {:?}: {err}", part_path),
            );
            emit_status(&mut on_status, "error", name, "checksum_mismatch");
            return false;
        }
    };

    if actual_hash != expected_hash {
        let _ = fs::remove_file(&part_path);
        log_event(
            "ERROR",
            "updater::download_and_launch_installer",
            &format!("SHA-256 mismatch for {name}: expected {expected_hash}, got {actual_hash}"),
        );
        emit_status(&mut on_status, "error", name, "checksum_mismatch");
        return false;
    }

    // 5. Move into final path & launch installer
    if let Err(err) = fs::rename(&part_path, &final_path) {
        let _ = fs::remove_file(&part_path);
        log_event(
            "ERROR",
            "updater::download_and_launch_installer",
            &format!("failed to rename {:?} -> {:?}: {err}", part_path, final_path),
        );
        emit_status(&mut on_status, "error", name, "launch_failed");
        return false;
    }

    emit_status(&mut on_status, "launching", name, "");
    if let Err(err) = Command::new(&final_path).spawn() {
        log_event(
            "ERROR",
            "updater::download_and_launch_installer",
            &format!("failed to launch installer {:?}: {err}", final_path),
        );
        emit_status(&mut on_status, "error", name, "launch_failed");
        return false;
    }

    std::thread::sleep(Duration::from_millis(350));
    true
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
    fn parses_github_release_prefers_installer_over_portable() {
        let json = r#"{
            "tag_name": "v1.1.0",
            "html_url": "https://github.com/voidwalker-0x/horus-clock/releases/tag/v1.1.0",
            "body": "Added smooth animations and GitHub updater.",
            "assets": [
                {
                    "name": "horus.exe",
                    "browser_download_url": "https://github.com/voidwalker-0x/horus-clock/releases/download/v1.1.0/horus.exe"
                },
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
        assert_eq!(res.installer_name, "HorusSetup-1.1.0.exe");
        assert!(res.checksum_url.ends_with("SHA256SUMS.txt"));
        assert!(res.release_notes.contains("smooth animations"));
    }

    #[test]
    fn sha256_matches_nist_vectors() {
        assert_eq!(
            sha256_bytes(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_bytes(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn parses_sha256sums_with_and_without_bom() {
        let valid_hash = "05104d35b3e29754ae4560639e057a9abf32a2dd275ee3ab11d83e144da309f0";
        let with_bom = format!(
            "\u{FEFF}aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  horus.exe\r\n\
             {}  HorusSetup-1.0.1.exe\r\n",
            valid_hash.to_ascii_uppercase()
        );
        assert_eq!(
            parse_sha256_for_asset(&with_bom, "HorusSetup-1.0.1.exe").as_deref(),
            Some(valid_hash)
        );

        let with_star = format!("{valid_hash} *./horussetup-1.0.1.exe\n");
        assert_eq!(
            parse_sha256_for_asset(&with_star, "HorusSetup-1.0.1.exe").as_deref(),
            Some(valid_hash)
        );

        let bad_len = "05104d35  HorusSetup-1.0.1.exe\n";
        assert_eq!(parse_sha256_for_asset(bad_len, "HorusSetup-1.0.1.exe"), None);

        let bad_hex = "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz  HorusSetup-1.0.1.exe\n";
        assert_eq!(parse_sha256_for_asset(bad_hex, "HorusSetup-1.0.1.exe"), None);
    }

    #[test]
    fn validates_release_download_urls_and_installer_names() {
        assert!(is_allowed_release_download_url(
            "https://github.com/voidwalker-0x/horus-clock/releases/download/v1.0.1/HorusSetup-1.0.1.exe"
        ));
        assert!(!is_allowed_release_download_url(
            "https://github.com/voidwalker-0x/horus-clock/releases/latest"
        ));
        assert!(!is_allowed_release_download_url(
            "https://github.com/voidwalker-0x/horus-clock/releases/download/v1.0.1/../../evil.exe"
        ));
        assert!(is_valid_installer_name("HorusSetup-1.0.1.exe"));
        assert!(!is_valid_installer_name("horus.exe"));
        assert!(!is_valid_installer_name("HorusSetup-1.0.1.exe.bat"));
        assert!(!is_valid_installer_name("HorusSetup/../evil.exe"));
        assert!(!is_valid_installer_name("HorusSetup 1.0.1.exe"));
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
