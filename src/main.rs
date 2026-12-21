#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod models;
mod scheduler;
mod storage;
mod tray;
mod updater;
mod win_native;

use crate::audio::AudioEngine;
use crate::models::{
    apply_primary_city_for_lang, normalize_language_code, Alarm, AppState, HostPayload, IpcCommand,
};
use crate::scheduler::{refresh_next_labels, schedule_snooze, sync_all_alarms};
use crate::storage::{data_dir, load_state, load_state_with_default_lang, log_event, save_state};
use chrono::{Datelike, Local, Timelike};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Window, WindowBuilder};
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
use wry::{http::Response, WebContext, WebViewBuilder};

const INDEX_HTML: &[u8] = include_bytes!("../assets/index.html");
const HORUS_CSS: &[u8] = include_bytes!("../assets/horus.css");
const I18N_JS: &[u8] = include_bytes!("../assets/i18n.js");
const APP_JS: &[u8] = include_bytes!("../assets/app.js");
const WORLD_MAP_PNG: &[u8] = include_bytes!("../assets/world_map.png");
const ICON_256_PNG: &[u8] = include_bytes!("../assets/icon_256.png");

fn resolve_custom_ambient_file(req_path: &str) -> Option<(Vec<u8>, &'static str)> {
    let fname = req_path.strip_prefix("/sounds/ambient/")?;
    let (stem, ext) = fname.split_once('.')?;
    if !matches!(stem, "rain" | "brown_noise" | "fireplace") {
        return None;
    }
    let mime = match ext {
        "mp3" => "audio/mpeg",
        "ogg" => "audio/ogg",
        "wav" => "audio/wav",
        _ => return None,
    };
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("sounds").join("ambient"));
        }
    }
    dirs.push(data_dir().join("sounds").join("ambient"));
    for dir in dirs {
        let p = dir.join(format!("{stem}.{ext}"));
        if let Ok(bytes) = std::fs::read(&p) {
            return Some((bytes, mime));
        }
    }
    None
}

#[derive(Debug)]
enum UserEvent {
    Ipc(IpcCommand),
    TrayShow,
    TrayCompact,
    TrayQuit,
    InAppAlarmDue(u64),
    UpdateCheckFinished(updater::UpdateCheckResult),
    UpdateDownloadProgress(updater::UpdateDownloadStatus),
    UpdateInstallerLaunched,
}

enum LaunchMode {
    Normal {
        start_minimized: bool,
        install_lang: Option<String>,
    },
    RingAlarm {
        alarm_id: u64,
        is_test: bool,
    },
}

fn parse_launch_mode() -> LaunchMode {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--ring-alarm") {
        let alarm_id = args
            .get(pos + 1)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(1);
        let is_test = args.iter().any(|a| a == "--test");
        return LaunchMode::RingAlarm { alarm_id, is_test };
    }
    let start_minimized = args.iter().any(|a| a == "--minimized");
    let mut install_lang = None;
    for (idx, arg) in args.iter().enumerate() {
        if let Some(val) = arg.strip_prefix("--install-lang=") {
            install_lang = Some(normalize_language_code(val));
            break;
        }
        if arg == "--install-lang" {
            if let Some(val) = args.get(idx + 1) {
                install_lang = Some(normalize_language_code(val));
                break;
            }
        }
    }
    LaunchMode::Normal {
        start_minimized,
        install_lang,
    }
}

fn push_state_to_webview(
    webview: &wry::WebView,
    state: &AppState,
    ring_alarm_id: Option<u64>,
    mode: &str,
) {
    let sys_theme = if win_native::is_windows_light_theme() {
        "light"
    } else {
        "dark"
    };
    let payload = HostPayload {
        state: state.clone(),
        system_theme: sys_theme.to_string(),
        ring_alarm_id,
        mode: mode.to_string(),
        custom_sounds: audio::list_custom_alarm_files(),
    };
    if let Ok(json) = serde_json::to_string(&payload) {
        let script = format!("window.__horusReceiveState && window.__horusReceiveState({json});");
        let _ = webview.evaluate_script(&script);
    }
}

fn resolve_is_dark(theme: &str) -> bool {
    match theme {
        "light" => false,
        "system" => !win_native::is_windows_light_theme(),
        _ => true,
    }
}

fn set_compact_window(window: &Window, compact: bool) {
    if compact {
        let _ = window.set_always_on_top(true);
        window.set_resizable(false);
        let _ = window.set_inner_size(LogicalSize::new(368.0, 495.0));
    } else {
        let _ = window.set_always_on_top(false);
        window.set_resizable(true);
        let _ = window.set_inner_size(LogicalSize::new(1080.0, 720.0));
    }
}

fn current_minute_stamp() -> String {
    Local::now().format("%Y-%m-%d_%H:%M").to_string()
}

fn mark_alarm_fired_in_disk_state(alarm_id: u64) {
    let mut state = load_state();
    let stamp = current_minute_stamp();
    if let Some(a) = state.alarms.iter_mut().find(|x| x.id == alarm_id) {
        a.last_fired_minute = Some(stamp);
        let _ = save_state(&state);
    }
}

fn finalize_alarm_dismiss(alarm_id: u64, is_test: bool) {
    scheduler::delete_task(&format!("Snooze_{alarm_id}"));
    if is_test {
        return;
    }
    let mut state = load_state();
    let stamp = current_minute_stamp();
    if let Some(a) = state.alarms.iter_mut().find(|x| x.id == alarm_id) {
        a.last_fired_minute = Some(stamp);
        if !a.repeat || a.days.iter().all(|&d| !d) {
            a.enabled = false;
        }
    }
    refresh_next_labels(&mut state);
    let _ = save_state(&state);
    sync_all_alarms(&state);
}

fn spawn_in_app_alarm_watcher(_state_arc: Arc<Mutex<AppState>>, proxy: EventLoopProxy<UserEvent>) {
    std::thread::Builder::new()
        .name("horus-alarm-watch".to_string())
        .spawn(move || {
            let mut fired_minute_keys: HashSet<String> = HashSet::new();
            loop {
                std::thread::sleep(Duration::from_secs(1));
                let now = Local::now();
                let hhmm = format!("{:02}:{:02}", now.hour(), now.minute());
                let minute_stamp = now.format("%Y-%m-%d_%H:%M").to_string();
                let weekday_idx = now.weekday().num_days_from_sunday() as usize;

                let disk_state = load_state();
                if disk_state.settings.background_alarms && now.second() < 4 {
                    continue;
                }

                let due_ids: Vec<u64> = disk_state
                    .alarms
                    .iter()
                    .filter(|a| {
                        a.enabled
                            && a.time == hhmm
                            && a.last_fired_minute.as_deref() != Some(minute_stamp.as_str())
                            && (!a.repeat
                                || a.days.iter().all(|&d| !d)
                                || a.days.get(weekday_idx).copied().unwrap_or(false))
                    })
                    .map(|a| a.id)
                    .collect();

                for id in due_ids {
                    let key = format!("{id}@{minute_stamp}");
                    if fired_minute_keys.insert(key) {
                        let _ = proxy.send_event(UserEvent::InAppAlarmDue(id));
                    }
                }
                if fired_minute_keys.len() > 256 {
                    fired_minute_keys.clear();
                }
            }
        })
        .ok();
}

fn main() {
    let launch_mode = parse_launch_mode();
    let (is_ring_mode, is_ring_test) = match launch_mode {
        LaunchMode::RingAlarm { is_test, .. } => (true, is_test),
        LaunchMode::Normal { .. } => (false, false),
    };

    // Single instance only for primary desktop window
    let _single_guard = if !is_ring_mode {
        match win_native::SingleInstanceGuard::acquire("Local\\HorusClockSingleInstance") {
            Some(g) => Some(g),
            None => {
                win_native::focus_existing_window("Horus");
                return;
            }
        }
    } else {
        None
    };

    win_native::register_aumid();

    let explicit_install_lang = match &launch_mode {
        LaunchMode::Normal { install_lang, .. } => install_lang.clone(),
        LaunchMode::RingAlarm { .. } => None,
    };
    let preferred_lang = explicit_install_lang
        .clone()
        .or_else(win_native::read_install_language)
        .unwrap_or_else(|| "en".to_string());

    let (mut initial_state, created_fresh) = load_state_with_default_lang(&preferred_lang);
    if let Some(ref lang) = explicit_install_lang {
        if !created_fresh {
            initial_state.settings.language = normalize_language_code(lang);
            apply_primary_city_for_lang(&mut initial_state, lang);
        }
    }
    refresh_next_labels(&mut initial_state);
    if created_fresh || explicit_install_lang.is_some() {
        let _ = save_state(&initial_state);
    }
    if !is_ring_mode {
        updater::cleanup_updates_dir();
        sync_all_alarms(&initial_state);
    }

    let audio = AudioEngine::spawn();

    // Handle --ring-alarm lifecycle cleanly before creating any desktop window
    if let LaunchMode::RingAlarm { alarm_id, is_test } = launch_mode {
        let existing_alarm = initial_state
            .alarms
            .iter()
            .find(|a| a.id == alarm_id)
            .cloned();

        // Guard against orphan/deleted or disabled alarm/snooze tasks still lingering in Task Scheduler
        if !is_test {
            let still_active = existing_alarm.as_ref().map(|a| a.enabled).unwrap_or(false);
            if !still_active {
                scheduler::delete_task(&format!("Snooze_{alarm_id}"));
                scheduler::delete_task(&format!("Alarm_{alarm_id}"));
                log_event(
                    "INFO",
                    "main::RingAlarm",
                    &format!("skipping deleted or disabled alarm {alarm_id}"),
                );
                return;
            }
            mark_alarm_fired_in_disk_state(alarm_id);
        }

        let alarm = existing_alarm.unwrap_or_else(|| {
            Alarm::fallback_for_id(
                alarm_id,
                &initial_state.settings.alarm_sound,
                initial_state.settings.default_snooze_minutes,
                &initial_state.settings.language,
            )
        });

        if !initial_state.settings.wake_screen {
            audio.start_loop(&alarm.sound, initial_state.settings.alarm_volume);
            let body = match initial_state.settings.language.as_str() {
                "pt-BR" => format!("Alarme das {}", alarm.time),
                "es" => format!("Alarma a las {}", alarm.time),
                "fr" => format!("Alarme à {}", alarm.time),
                _ => format!("Alarm at {}", alarm.time),
            };
            let action = win_native::show_interactive_alarm_toast(
                &format!("Horus • {}", alarm.label),
                &body,
                alarm.snooze,
                &initial_state.settings.language,
            );
            audio.stop();
            match action {
                win_native::ToastAlarmAction::Snooze => {
                    let snooze_m = if alarm.snooze > 0 {
                        alarm.snooze
                    } else {
                        initial_state.settings.default_snooze_minutes.max(1)
                    };
                    if let Err(err) = schedule_snooze(alarm_id, snooze_m, false) {
                        log_event("ERROR", "main::RingToastSnooze", &err.to_string());
                    }
                }
                win_native::ToastAlarmAction::Dismiss => {
                    finalize_alarm_dismiss(alarm_id, is_test);
                }
            }
            return;
        }
    }

    let state_arc = Arc::new(Mutex::new(initial_state.clone()));

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let icon = tray::load_window_icon();
    let ring_win_title = match initial_state.settings.language.as_str() {
        "pt-BR" | "fr" => "Horus — Alarme",
        "es" => "Horus — Alarma",
        _ => "Horus — Alarm",
    };
    let (win_title, init_w, init_h, min_w, min_h, visible, always_top, resizable, init_url, ring_id) =
        match launch_mode {
            LaunchMode::RingAlarm { alarm_id, .. } => (
                ring_win_title,
                420.0,
                470.0,
                420.0,
                470.0,
                false, // revealed with smooth fade-in on Ready
                true,
                false,
                format!("http://horus.localhost/index.html?mode=ring&id={alarm_id}"),
                Some(alarm_id),
            ),
            LaunchMode::Normal { start_minimized, .. } => (
                "Horus",
                1080.0,
                720.0,
                460.0,
                560.0,
                !start_minimized,
                false,
                true,
                "http://horus.localhost/index.html".to_string(),
                None,
            ),
        };

    let mut wb = WindowBuilder::new()
        .with_title(win_title)
        .with_decorations(false)
        .with_visible(visible)
        .with_always_on_top(always_top)
        .with_resizable(resizable)
        .with_inner_size(LogicalSize::new(init_w, init_h))
        .with_min_inner_size(LogicalSize::new(min_w, min_h));

    if let Some(win_ico) = icon {
        wb = wb.with_window_icon(Some(win_ico));
    }

    let window = match wb.build(&event_loop) {
        Ok(w) => w,
        Err(err) => {
            log_event("ERROR", "main::WindowBuilder", &format!("failed to create window: {err}"));
            return;
        }
    };

    let hwnd = window.hwnd();
    win_native::apply_window_chrome(hwnd, resolve_is_dark(&initial_state.settings.theme));
    win_native::center_window(hwnd);
    if is_ring_mode {
        win_native::prepare_layered_hidden(hwnd);
    }

    // In wake_screen mode, start ring audio immediately while WebView2 prepares UI for fade-in
    if let LaunchMode::RingAlarm { alarm_id, .. } = launch_mode {
        let alarm = initial_state
            .alarms
            .iter()
            .find(|a| a.id == alarm_id)
            .cloned()
            .unwrap_or_else(|| {
                Alarm::fallback_for_id(
                    alarm_id,
                    &initial_state.settings.alarm_sound,
                    initial_state.settings.default_snooze_minutes,
                    &initial_state.settings.language,
                )
            });
        audio.start_loop(&alarm.sound, initial_state.settings.alarm_volume);
    }

    // System tray in normal mode
    let tray_handles = if !is_ring_mode {
        let handles = tray::create_tray(&initial_state.settings.language);
        if let Some(ref h) = handles {
            let open_id = h.open_id.clone();
            let compact_id = h.compact_id.clone();
            let quit_id = h.quit_id.clone();
            let menu_proxy = proxy.clone();
            MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
                if ev.id == open_id {
                    let _ = menu_proxy.send_event(UserEvent::TrayShow);
                } else if ev.id == compact_id {
                    let _ = menu_proxy.send_event(UserEvent::TrayCompact);
                } else if ev.id == quit_id {
                    let _ = menu_proxy.send_event(UserEvent::TrayQuit);
                }
            }));

            let icon_proxy = proxy.clone();
            TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = ev
                {
                    let _ = icon_proxy.send_event(UserEvent::TrayShow);
                }
            }));
        }
        spawn_in_app_alarm_watcher(Arc::clone(&state_arc), proxy.clone());
        handles
    } else {
        None
    };

    let webview_dir = data_dir().join("webview2");
    let mut web_context = WebContext::new(Some(webview_dir));
    let ipc_proxy = proxy.clone();

    let webview = match WebViewBuilder::with_web_context(&mut web_context)
        .with_custom_protocol("horus".to_string(), |_webview_id, request| {
            let path = request.uri().path();
            if path.starts_with("/sounds/ambient/") {
                if let Some((bytes, mime)) = resolve_custom_ambient_file(path) {
                    return Response::builder()
                        .header("Content-Type", mime)
                        .header("Cache-Control", "no-store")
                        .body(std::borrow::Cow::Owned(bytes))
                        .expect("valid ambient audio response");
                }
                return Response::builder()
                    .status(404)
                    .header("Content-Type", "text/plain; charset=utf-8")
                    .body(std::borrow::Cow::Borrowed(b"Not found".as_slice()))
                    .expect("valid 404 response");
            }
            let (status, body, mime) = match path {
                "/" | "/index.html" => (200, INDEX_HTML, "text/html; charset=utf-8"),
                "/horus.css" => (200, HORUS_CSS, "text/css; charset=utf-8"),
                "/i18n.js" => (200, I18N_JS, "application/javascript; charset=utf-8"),
                "/app.js" => (200, APP_JS, "application/javascript; charset=utf-8"),
                "/world_map.png" => (200, WORLD_MAP_PNG, "image/png"),
                "/icon.png" => (200, ICON_256_PNG, "image/png"),
                _ => (404, b"Not found".as_slice(), "text/plain; charset=utf-8"),
            };
            Response::builder()
                .status(status)
                .header("Content-Type", mime)
                .header("Cache-Control", "no-store")
                .header(
                    "Content-Security-Policy",
                    "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self'; connect-src 'self'; media-src 'self'; object-src 'none'; base-uri 'none'",
                )
                .body(std::borrow::Cow::Borrowed(body))
                .expect("valid custom protocol response")
        })
        .with_url(&init_url)
        .with_devtools(false)
        .with_navigation_handler(|uri| {
            uri.starts_with("http://horus.localhost/")
                || uri == "http://horus.localhost"
                || uri.starts_with("horus://")
        })
        .with_new_window_req_handler(|_uri| false)
        .with_drag_drop_handler(|_event| true)
        .with_ipc_handler(move |req| {
            let origin_uri = req.uri().to_string();
            if !(origin_uri.starts_with("http://horus.localhost/")
                || origin_uri == "http://horus.localhost"
                || origin_uri.starts_with("horus://"))
            {
                log_event(
                    "WARN",
                    "main::ipc_handler",
                    &format!("rejected IPC from untrusted origin: {origin_uri}"),
                );
                return;
            }
            let raw = req.body();
            match serde_json::from_str::<IpcCommand>(raw) {
                Ok(cmd) => {
                    let _ = ipc_proxy.send_event(UserEvent::Ipc(cmd));
                }
                Err(err) => {
                    log_event(
                        "WARN",
                        "main::ipc_handler",
                        &format!("invalid IPC payload '{raw}': {err}"),
                    );
                }
            }
        })
        .build(&window)
    {
        Ok(wv) => wv,
        Err(err) => {
            log_event(
                "ERROR",
                "main::WebViewBuilder",
                &format!("failed to create WebView2: {err}"),
            );
            return;
        }
    };

    let mut is_compact = false;
    let mut ring_revealed = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        let _keep_tray_alive = &tray_handles;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if is_ring_mode {
                    audio.stop();
                    finalize_alarm_dismiss(ring_id.unwrap_or(1), is_ring_test);
                    win_native::fade_window_out_sync(hwnd);
                    *control_flow = ControlFlow::Exit;
                } else {
                    let keep_tray = state_arc
                        .lock()
                        .map(|s| s.settings.keep_in_tray)
                        .unwrap_or(true);
                    if keep_tray {
                        window.set_visible(false);
                        win_native::hide_window(hwnd);
                    } else {
                        audio.stop();
                        *control_flow = ControlFlow::Exit;
                    }
                }
            }
            Event::UserEvent(user_ev) => match user_ev {
                UserEvent::TrayShow => {
                    window.set_visible(true);
                    window.set_minimized(false);
                    win_native::show_window(hwnd);
                    window.set_focus();
                    if is_compact {
                        is_compact = false;
                        set_compact_window(&window, false);
                        let _ = webview.evaluate_script(
                            "window.__horusSetCompactUI && window.__horusSetCompactUI(false);",
                        );
                    }
                }
                UserEvent::TrayCompact => {
                    is_compact = !is_compact;
                    window.set_visible(true);
                    window.set_minimized(false);
                    win_native::show_window(hwnd);
                    set_compact_window(&window, is_compact);
                    let _ = webview.evaluate_script(&format!(
                        "window.__horusSetCompactUI && window.__horusSetCompactUI({is_compact});"
                    ));
                    window.set_focus();
                }
                UserEvent::TrayQuit => {
                    audio.stop();
                    *control_flow = ControlFlow::Exit;
                }
                UserEvent::InAppAlarmDue(alarm_id) => {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe)
                            .args(["--ring-alarm", &alarm_id.to_string()])
                            .spawn();
                    }
                }
                UserEvent::UpdateCheckFinished(res) => {
                    if let Ok(json) = serde_json::to_string(&res) {
                        let script =
                            format!("window.__horusUpdateResult && window.__horusUpdateResult({json});");
                        let _ = webview.evaluate_script(&script);
                    }
                }
                UserEvent::UpdateDownloadProgress(st) => {
                    if let Ok(json) = serde_json::to_string(&st) {
                        let script = format!(
                            "window.__horusUpdateDownloadStatus && window.__horusUpdateDownloadStatus({json});"
                        );
                        let _ = webview.evaluate_script(&script);
                    }
                }
                UserEvent::UpdateInstallerLaunched => {
                    audio.stop();
                    *control_flow = ControlFlow::Exit;
                }
                UserEvent::Ipc(cmd) => match cmd {
                    IpcCommand::Ready => {
                        if let Ok(mut guard) = state_arc.lock() {
                            refresh_next_labels(&mut guard);
                            let mode_str = if is_ring_mode { "ring" } else { "normal" };
                            push_state_to_webview(&webview, &guard, ring_id, mode_str);
                        }
                        if is_ring_mode && !ring_revealed {
                            ring_revealed = true;
                            win_native::fade_window_in(hwnd);
                        }
                    }
                    IpcCommand::SaveState { mut state } => {
                        crate::models::sanitize_loaded_state(&mut state);
                        refresh_next_labels(&mut state);
                        win_native::apply_window_chrome(
                            hwnd,
                            resolve_is_dark(&state.settings.theme),
                        );
                        win_native::set_autostart(state.settings.autostart_minimized);
                        if let Err(err) = save_state(&state) {
                            log_event("ERROR", "main::SaveState", &err.to_string());
                        }
                        sync_all_alarms(&state);
                        if let Ok(mut guard) = state_arc.lock() {
                            *guard = state.clone();
                        }
                        let mode_str = if is_ring_mode { "ring" } else { "normal" };
                        push_state_to_webview(&webview, &state, ring_id, mode_str);
                    }
                    IpcCommand::AudioStartLoop { sound, volume } => {
                        audio.start_loop(sound, volume);
                    }
                    IpcCommand::AudioPlayOnce { sound, volume } => {
                        audio.play_once(sound, volume);
                    }
                    IpcCommand::AudioSetVolume { volume } => {
                        audio.set_volume(volume);
                    }
                    IpcCommand::AudioStop => {
                        audio.stop();
                    }
                    IpcCommand::Notify { title, body } => {
                        win_native::send_toast(&title, &body);
                    }
                    IpcCommand::TestClosedAlarm { alarm_id } => {
                        if let Ok(exe) = std::env::current_exe() {
                            let _ = std::process::Command::new(exe)
                                .args(["--ring-alarm", &alarm_id.to_string(), "--test"])
                                .spawn();
                        }
                    }
                    IpcCommand::RingSnooze { alarm_id, minutes } => {
                        audio.stop();
                        let wake = state_arc
                            .lock()
                            .map(|s| s.settings.wake_screen)
                            .unwrap_or(true);
                        if let Err(err) = schedule_snooze(alarm_id, minutes, wake) {
                            log_event(
                                "ERROR",
                                "main::RingSnooze",
                                &format!("failed to schedule snooze: {err}"),
                            );
                        }
                        win_native::fade_window_out_sync(hwnd);
                        *control_flow = ControlFlow::Exit;
                    }
                    IpcCommand::RingDismiss { alarm_id } => {
                        audio.stop();
                        finalize_alarm_dismiss(alarm_id, is_ring_test);
                        win_native::fade_window_out_sync(hwnd);
                        *control_flow = ControlFlow::Exit;
                    }
                    IpcCommand::WindowDrag => {
                        let _ = window.drag_window();
                    }
                    IpcCommand::WindowMinimize => {
                        window.set_minimized(true);
                    }
                    IpcCommand::WindowToggleMaximize => {
                        window.set_maximized(!window.is_maximized());
                    }
                    IpcCommand::WindowClose => {
                        if is_ring_mode {
                            audio.stop();
                            finalize_alarm_dismiss(ring_id.unwrap_or(1), is_ring_test);
                            win_native::fade_window_out_sync(hwnd);
                            *control_flow = ControlFlow::Exit;
                        } else {
                            let keep_tray = state_arc
                                .lock()
                                .map(|s| s.settings.keep_in_tray)
                                .unwrap_or(true);
                            if keep_tray {
                                window.set_visible(false);
                                win_native::hide_window(hwnd);
                            } else {
                                audio.stop();
                                *control_flow = ControlFlow::Exit;
                            }
                        }
                    }
                    IpcCommand::WindowSetCompact { compact } => {
                        is_compact = compact;
                        set_compact_window(&window, compact);
                    }
                    IpcCommand::OpenSoundsFolder => {
                        let sounds_root = data_dir().join("sounds");
                        win_native::open_folder_in_explorer(&sounds_root);
                    }
                    IpcCommand::RefreshCustomSounds => {
                        if let Ok(guard) = state_arc.lock() {
                            let mode_str = if is_ring_mode { "ring" } else { "normal" };
                            push_state_to_webview(&webview, &guard, ring_id, mode_str);
                        }
                    }
                    IpcCommand::CheckUpdates { silent } => {
                        let upd_proxy = proxy.clone();
                        std::thread::spawn(move || {
                            let res = updater::check_for_updates(silent);
                            let _ = upd_proxy.send_event(UserEvent::UpdateCheckFinished(res));
                        });
                    }
                    IpcCommand::DownloadAndInstallUpdate {
                        download_url,
                        checksum_url,
                        installer_name,
                    } => {
                        let upd_proxy = proxy.clone();
                        let spawned = std::thread::Builder::new()
                            .name("horus-update-dl".to_string())
                            .spawn(move || {
                                let status_proxy = upd_proxy.clone();
                                let launched = updater::download_and_launch_installer(
                                    &download_url,
                                    &checksum_url,
                                    &installer_name,
                                    move |st| {
                                        let _ = status_proxy
                                            .send_event(UserEvent::UpdateDownloadProgress(st));
                                    },
                                );
                                if launched {
                                    let _ = upd_proxy.send_event(UserEvent::UpdateInstallerLaunched);
                                }
                            });
                        if let Err(err) = spawned {
                            log_event(
                                "ERROR",
                                "main::DownloadAndInstallUpdate",
                                &format!("failed to spawn download thread: {err}"),
                            );
                        }
                    }
                    IpcCommand::OpenExternalUrl { url } => {
                        let trimmed = url.trim();
                        if updater::is_allowed_external_url(trimmed) {
                            win_native::open_url_in_browser(trimmed);
                        } else {
                            log_event(
                                "WARN",
                                "main::OpenExternalUrl",
                                &format!("blocked disallowed external URL: {url}"),
                            );
                        }
                    }
                },
            },
            _ => {}
        }
    });
}
