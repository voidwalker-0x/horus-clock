use crate::models::normalize_language_code;
use crate::storage::{data_dir, log_event};
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, RECT,
};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DwmSetWindowAttribute,
};
use windows_sys::Win32::System::Power::{ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GWL_EXSTYLE, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, LWA_ALPHA,
    SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA, SW_HIDE, SW_RESTORE, SW_SHOW, SWP_NOACTIVATE,
    SWP_NOSIZE, SWP_NOZORDER, SetForegroundWindow, SetLayeredWindowAttributes, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, SystemParametersInfoW, WS_EX_LAYERED,
};

pub const HORUS_AUMID: &str = "Horus.Clock.App";
const ICON_ICO_BYTES: &[u8] = include_bytes!("../assets/app.ico");

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub struct SingleInstanceGuard {
    handle: HANDLE,
}

impl SingleInstanceGuard {
    pub fn acquire(name: &str) -> Option<Self> {
        let wide = to_wide_null(name);
        let handle = unsafe { CreateMutexW(std::ptr::null(), 1, wide.as_ptr()) };
        if handle.is_null() {
            return Some(Self {
                handle: std::ptr::null_mut(),
            });
        }
        let err = unsafe { GetLastError() };
        if err == ERROR_ALREADY_EXISTS {
            unsafe { CloseHandle(handle) };
            return None;
        }
        Some(Self { handle })
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { CloseHandle(self.handle) };
        }
    }
}

pub fn focus_existing_window(title: &str) -> bool {
    let wide = to_wide_null(title);
    let hwnd = unsafe { FindWindowW(std::ptr::null(), wide.as_ptr()) };
    if hwnd.is_null() {
        return false;
    }
    unsafe {
        ShowWindow(hwnd, SW_SHOW);
        ShowWindow(hwnd, SW_RESTORE);
        SetForegroundWindow(hwnd);
    }
    true
}

pub fn hide_window(raw_hwnd: isize) {
    let hwnd = raw_hwnd as HWND;
    if !hwnd.is_null() {
        unsafe {
            ShowWindow(hwnd, SW_HIDE);
        }
    }
}

pub fn show_window(raw_hwnd: isize) {
    let hwnd = raw_hwnd as HWND;
    if !hwnd.is_null() {
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
    }
}

pub fn center_window(raw_hwnd: isize) {
    let hwnd = raw_hwnd as HWND;
    if hwnd.is_null() {
        return;
    }
    let mut win_rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { GetWindowRect(hwnd, &mut win_rect) } == 0 {
        return;
    }
    let win_w = win_rect.right - win_rect.left;
    let win_h = win_rect.bottom - win_rect.top;

    let mut work = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let got_work =
        unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut work as *mut RECT).cast(), 0) }
            != 0;
    let (area_left, area_top, area_w, area_h) = if got_work {
        (
            work.left,
            work.top,
            work.right - work.left,
            work.bottom - work.top,
        )
    } else {
        unsafe {
            (
                0,
                0,
                GetSystemMetrics(SM_CXSCREEN),
                GetSystemMetrics(SM_CYSCREEN),
            )
        }
    };

    let x = area_left + ((area_w - win_w) / 2).max(0);
    let y = area_top + ((area_h - win_h) / 2).max(0);
    unsafe {
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

pub fn prepare_layered_hidden(raw_hwnd: isize) {
    let hwnd = raw_hwnd as HWND;
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | (WS_EX_LAYERED as isize));
        SetLayeredWindowAttributes(hwnd, 0, 0, LWA_ALPHA);
    }
}

pub fn fade_window_in(raw_hwnd: isize) {
    let hwnd = raw_hwnd as HWND;
    if hwnd.is_null() {
        return;
    }
    unsafe {
        ShowWindow(hwnd, SW_SHOW);
    }
    wake_display(raw_hwnd);
    std::thread::spawn(move || {
        let hwnd = raw_hwnd as HWND;
        let steps = 14u32;
        for step in 1..=steps {
            let t = (step as f32) / (steps as f32);
            let eased = 1.0 - (1.0 - t).powi(3);
            let alpha = (eased * 255.0).round().clamp(0.0, 255.0) as u8;
            unsafe {
                SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
            }
            if step < steps {
                std::thread::sleep(Duration::from_millis(16));
            }
        }
    });
}

pub fn fade_window_out_sync(raw_hwnd: isize) {
    let hwnd = raw_hwnd as HWND;
    if hwnd.is_null() {
        return;
    }
    let steps = 10u32;
    for step in 1..=steps {
        let t = (step as f32) / (steps as f32);
        let eased = 1.0 - (t * t);
        let alpha = (eased * 255.0).round().clamp(0.0, 255.0) as u8;
        unsafe {
            SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
        }
        std::thread::sleep(Duration::from_millis(16));
    }
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
    }
}

pub fn read_install_language() -> Option<String> {
    let subkey = to_wide_null(r"Software\Horus");
    let value_name = to_wide_null("InstallLanguage");
    let mut hkey: HKEY = std::ptr::null_mut();
    let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if status != 0 {
        return None;
    }
    let mut buf = [0u16; 64];
    let mut data_size = (buf.len() * std::mem::size_of::<u16>()) as u32;
    let mut reg_type: u32 = 0;
    let q_status = unsafe {
        RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            &mut reg_type,
            buf.as_mut_ptr().cast::<u8>(),
            &mut data_size,
        )
    };
    unsafe { RegCloseKey(hkey) };
    if q_status != 0 || reg_type != REG_SZ {
        return None;
    }
    let wide_len = (data_size as usize) / 2;
    let trimmed = &buf[..wide_len.min(buf.len())];
    let end = trimmed.iter().position(|&c| c == 0).unwrap_or(trimmed.len());
    let raw = String::from_utf16_lossy(&trimmed[..end]);
    if raw.trim().is_empty() {
        None
    } else {
        Some(normalize_language_code(&raw))
    }
}

pub fn windows_exe(name: &str) -> PathBuf {
    let root = std::env::var_os("SystemRoot")
        .or_else(|| std::env::var_os("WINDIR"))
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    root.join(name)
}

pub fn system32_exe(name: &str) -> PathBuf {
    windows_exe("System32").join(name)
}

pub fn open_folder_in_explorer(path: &Path) {
    let _ = std::fs::create_dir_all(path);
    if let Err(err) = Command::new(windows_exe("explorer.exe")).arg(path).spawn() {
        log_event(
            "WARN",
            "win_native::open_folder_in_explorer",
            &format!("failed to open {}: {err}", path.display()),
        );
    }
}

pub fn open_url_in_browser(url: &str) {
    let trimmed = url.trim();
    if let Err(err) = Command::new(windows_exe("explorer.exe")).arg(trimmed).spawn() {
        log_event(
            "WARN",
            "win_native::open_url_in_browser",
            &format!("failed to open {trimmed}: {err}"),
        );
    }
}

pub fn apply_window_chrome(raw_hwnd: isize, dark: bool) {
    let hwnd = raw_hwnd as HWND;
    if hwnd.is_null() {
        return;
    }
    let dark_val: i32 = if dark { 1 } else { 0 };
    let round_pref: i32 = 2; // DWMWCP_ROUND
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&dark_val as *const i32).cast::<c_void>(),
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&round_pref as *const i32).cast::<c_void>(),
            std::mem::size_of::<i32>() as u32,
        );
    }
}

pub fn wake_display(raw_hwnd: isize) {
    unsafe {
        SetThreadExecutionState(ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED);
    }
    let hwnd = raw_hwnd as HWND;
    if !hwnd.is_null() {
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
    }
}

pub fn is_windows_light_theme() -> bool {
    let subkey = to_wide_null(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let value_name = to_wide_null("AppsUseLightTheme");
    let mut hkey: HKEY = std::ptr::null_mut();
    let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if status != 0 {
        return false;
    }
    let mut data: u32 = 0;
    let mut data_size: u32 = std::mem::size_of::<u32>() as u32;
    let mut reg_type: u32 = 0;
    let q_status = unsafe {
        RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            &mut reg_type,
            (&mut data as *mut u32).cast::<u8>(),
            &mut data_size,
        )
    };
    unsafe { RegCloseKey(hkey) };
    q_status == 0 && reg_type == REG_DWORD && data == 1
}

pub fn set_autostart(enabled: bool) {
    let subkey = to_wide_null(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let val_name = to_wide_null("Horus");
    let mut hkey: HKEY = std::ptr::null_mut();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            std::ptr::null(),
            &mut hkey,
            std::ptr::null_mut(),
        )
    };
    if status != 0 {
        log_event(
            "WARN",
            "win_native::set_autostart",
            &format!("RegCreateKeyExW failed with code {status}"),
        );
        return;
    }

    if enabled {
        if let Ok(exe) = std::env::current_exe() {
            let cmd = format!("\"{}\" --minimized", exe.display());
            let wide_cmd = to_wide_null(&cmd);
            let byte_len = (wide_cmd.len() * 2) as u32;
            let s = unsafe {
                RegSetValueExW(
                    hkey,
                    val_name.as_ptr(),
                    0,
                    REG_SZ,
                    wide_cmd.as_ptr().cast::<u8>(),
                    byte_len,
                )
            };
            if s != 0 {
                log_event(
                    "WARN",
                    "win_native::set_autostart",
                    &format!("RegSetValueExW failed with code {s}"),
                );
            }
        }
    } else {
        let _ = unsafe { RegDeleteValueW(hkey, val_name.as_ptr()) };
    }
    unsafe { RegCloseKey(hkey) };
}

fn ensure_toast_icon() -> PathBuf {
    let ico_path = data_dir().join("horus.ico");
    if !ico_path.exists() {
        let _ = std::fs::write(&ico_path, ICON_ICO_BYTES);
    }
    ico_path
}

pub fn register_aumid() {
    let ico_path = ensure_toast_icon();
    let subkey = to_wide_null(&format!(r"Software\Classes\AppUserModelId\{HORUS_AUMID}"));
    let mut hkey: HKEY = std::ptr::null_mut();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            std::ptr::null(),
            &mut hkey,
            std::ptr::null_mut(),
        )
    };
    if status != 0 {
        return;
    }

    let name_key = to_wide_null("DisplayName");
    let name_val = to_wide_null("Horus");
    let _ = unsafe {
        RegSetValueExW(
            hkey,
            name_key.as_ptr(),
            0,
            REG_SZ,
            name_val.as_ptr().cast::<u8>(),
            (name_val.len() * 2) as u32,
        )
    };

    let ico_key = to_wide_null("IconUri");
    let ico_val = to_wide_null(&ico_path.to_string_lossy());
    let _ = unsafe {
        RegSetValueExW(
            hkey,
            ico_key.as_ptr(),
            0,
            REG_SZ,
            ico_val.as_ptr().cast::<u8>(),
            (ico_val.len() * 2) as u32,
        )
    };
    unsafe { RegCloseKey(hkey) };
}

pub enum ToastAlarmAction {
    Snooze,
    Dismiss,
}

pub fn show_interactive_alarm_toast(
    title: &str,
    body: &str,
    snooze_mins: u32,
    lang: &str,
) -> ToastAlarmAction {
    register_aumid();
    let (tx, rx) = mpsc::channel::<ToastAlarmAction>();
    let tx_act = tx.clone();
    let tx_dis = tx.clone();

    let mut toast = tauri_winrt_notification::Toast::new(HORUS_AUMID)
        .scenario(tauri_winrt_notification::Scenario::Alarm)
        .title(title)
        .text1(body)
        .sound(None)
        .duration(tauri_winrt_notification::Duration::Long);

    if snooze_mins > 0 {
        let snooze_label = match lang {
            "pt-BR" => {
                if snooze_mins == 60 {
                    "Soneca (1h)".to_string()
                } else {
                    format!("Soneca ({snooze_mins} min)")
                }
            }
            "es" => {
                if snooze_mins == 60 {
                    "Posponer (1h)".to_string()
                } else {
                    format!("Posponer ({snooze_mins} min)")
                }
            }
            "fr" => {
                if snooze_mins == 60 {
                    "Répéter (1h)".to_string()
                } else {
                    format!("Répéter ({snooze_mins} min)")
                }
            }
            _ => {
                if snooze_mins == 60 {
                    "Snooze (1h)".to_string()
                } else {
                    format!("Snooze ({snooze_mins} min)")
                }
            }
        };
        toast = toast.add_button(&snooze_label, "snooze");
    }
    let dismiss_label = match lang {
        "pt-BR" => "Dispensar",
        "es" => "Descartar",
        "fr" => "Ignorer",
        _ => "Dismiss",
    };
    toast = toast
        .add_button(dismiss_label, "dismiss")
        .on_activated(move |arg| {
            let act = if arg.as_deref() == Some("snooze") {
                ToastAlarmAction::Snooze
            } else {
                ToastAlarmAction::Dismiss
            };
            let _ = tx_act.send(act);
            Ok(())
        })
        .on_dismissed(move |_| {
            let _ = tx_dis.send(ToastAlarmAction::Dismiss);
            Ok(())
        });

    if let Err(err) = toast.show() {
        log_event(
            "ERROR",
            "win_native::show_interactive_alarm_toast",
            &format!("interactive alarm toast failed: {err}"),
        );
        return ToastAlarmAction::Dismiss;
    }

    rx.recv_timeout(Duration::from_secs(300))
        .unwrap_or(ToastAlarmAction::Dismiss)
}

pub fn send_toast(title: &str, body: &str) {
    register_aumid();
    let res = tauri_winrt_notification::Toast::new(HORUS_AUMID)
        .title(title)
        .text1(body)
        .sound(None)
        .duration(tauri_winrt_notification::Duration::Long)
        .show();
    if let Err(err) = res {
        log_event(
            "WARN",
            "win_native::send_toast",
            &format!("WinRT toast failed: {err}"),
        );
    }
}
