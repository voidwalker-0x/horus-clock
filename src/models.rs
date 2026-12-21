use serde::{Deserialize, Serialize};

pub const CHIME_SPECS: [(&str, &str); 10] = [
    ("chimes", "01_chimes"),
    ("marimba", "02_marimba"),
    ("chords", "03_chords"),
    ("tap", "04_tap"),
    ("jingle", "05_jingle"),
    ("transition", "06_transition"),
    ("descending", "07_descending"),
    ("bounce", "08_bounce"),
    ("echo", "09_echo"),
    ("ascending", "10_ascending"),
];

pub fn normalize_sound_id(raw: &str) -> &'static str {
    let lower = raw.trim().to_ascii_lowercase();
    match lower.as_str() {
        "chimes" | "alarmes" => "chimes",
        "marimba" | "xilofone" | "xylophone" => "marimba",
        "chords" | "acordes" => "chords",
        "tap" | "toque" => "tap",
        "jingle" => "jingle",
        "transition" | "transição" | "transicao" => "transition",
        "descending" | "descendente" => "descending",
        "bounce" | "salto" => "bounce",
        "echo" | "eco" => "echo",
        "ascending" | "ascendente" => "ascending",
        _ => "chimes",
    }
}

pub fn is_valid_custom_sound_id(raw: &str) -> bool {
    let Some(name) = raw.strip_prefix("custom:") else {
        return false;
    };
    if name.is_empty()
        || name != name.trim()
        || name.contains('/')
        || name.contains('\\')
        || name.contains(':')
        || name.contains("..")
        || name.chars().any(|c| c.is_control())
    {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    [".mp3", ".wav", ".ogg", ".flac", ".m4a", ".aac"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

pub fn sanitize_sound_id(raw: &str) -> String {
    let trimmed = raw.trim();
    if is_valid_custom_sound_id(trimmed) {
        return trimmed.to_string();
    }
    normalize_sound_id(trimmed).to_string()
}

pub fn chime_file_stem(sound: &str) -> &'static str {
    let id = normalize_sound_id(sound);
    CHIME_SPECS
        .iter()
        .find(|(k, _)| *k == id)
        .map(|(_, stem)| *stem)
        .unwrap_or("01_chimes")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Alarm {
    pub id: u64,
    pub time: String, // "HH:MM"
    pub label: String,
    pub sound: String,
    pub repeat: bool,
    pub days: [bool; 7], // Sun..Sat
    pub snooze: u32,     // 0, 5, 10, 20, 30, 60
    pub enabled: bool,
    #[serde(default)]
    pub next: String,
    #[serde(default)]
    pub last_fired_minute: Option<String>,
}

impl Alarm {
    pub fn fallback_for_id(id: u64, default_sound: &str, default_snooze: u32, lang: &str) -> Self {
        let label = match lang {
            "pt-BR" => "Alarme",
            "es" => "Alarma",
            "fr" => "Alarme",
            _ => "Alarm",
        };
        Self {
            id,
            time: chrono::Local::now().format("%H:%M").to_string(),
            label: label.to_string(),
            sound: sanitize_sound_id(default_sound),
            repeat: false,
            days: [false; 7],
            snooze: default_snooze,
            enabled: true,
            next: String::new(),
            last_fired_minute: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SavedTimer {
    pub id: u64,
    pub name: String,
    pub secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FocusTask {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorldCity {
    pub id: String,
    pub name: String,
    pub short: String,
    pub tz: String,
    pub offset_minutes: i32,
    pub lat: f64,
    pub lon: f64,
    pub local: bool,
}

fn default_ambient_volume() -> u8 {
    35
}

fn default_language() -> String {
    "en".to_string()
}

fn default_focus_goal_minutes() -> u32 {
    120
}

pub fn normalize_language_code(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "brazilianportuguese" | "pt-br" | "pt_br" | "pt" => "pt-BR".to_string(),
        "spanish" | "es" | "es-es" => "es".to_string(),
        "french" | "fr" | "fr-fr" => "fr".to_string(),
        _ => "en".to_string(),
    }
}

pub fn normalize_city_id(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "ny" | "new_york" => "new_york".to_string(),
        "sp" | "sao_paulo" => "sao_paulo".to_string(),
        "lon" | "london" => "london".to_string(),
        "dxb" | "dubai" => "dubai".to_string(),
        "tyo" | "tokyo" => "tokyo".to_string(),
        other => other.to_string(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppSettings {
    #[serde(default = "default_language")]
    pub language: String, // "en" | "pt-BR" | "es" | "fr"
    pub theme: String,    // "dark" | "light" | "system"
    pub use_24h: bool,
    pub break_minutes: u32,
    pub skip_breaks: bool,
    pub focus_sound: bool,
    pub focus_ambient: Option<String>,
    #[serde(default = "default_ambient_volume")]
    pub ambient_volume: u8, // 5..100
    #[serde(default = "default_focus_goal_minutes")]
    pub focus_goal_minutes: u32, // 15..480
    #[serde(default)]
    pub focus_done_minutes: u32,
    #[serde(default)]
    pub focus_done_date: String, // "YYYY-MM-DD"
    pub alarm_sound: String,
    pub alarm_volume: u8, // 10..100
    pub default_snooze_minutes: u32,
    pub background_alarms: bool,
    pub wake_screen: bool,
    pub autostart_minimized: bool,
    pub keep_in_tray: bool,
    #[serde(default)]
    pub check_updates_on_start: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppState {
    pub alarms: Vec<Alarm>,
    pub saved_timers: Vec<SavedTimer>,
    pub focus_tasks: Vec<FocusTask>,
    pub world_cities: Vec<WorldCity>,
    pub settings: AppSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: default_language(),
            theme: "dark".to_string(),
            use_24h: true,
            break_minutes: 5,
            skip_breaks: false,
            focus_sound: true,
            focus_ambient: None,
            ambient_volume: 35,
            focus_goal_minutes: 120,
            focus_done_minutes: 0,
            focus_done_date: String::new(),
            alarm_sound: "chimes".to_string(),
            alarm_volume: 80,
            default_snooze_minutes: 10,
            background_alarms: true,
            wake_screen: true,
            autostart_minimized: false,
            keep_in_tray: true,
            check_updates_on_start: false,
        }
    }
}

impl AppState {
    pub fn default_for_lang(raw_lang: &str) -> Self {
        let lang = normalize_language_code(raw_lang);
        let (alarms, saved_timers, focus_tasks) = match lang.as_str() {
            "pt-BR" => (
                vec![
                    Alarm {
                        id: 1,
                        time: "06:30".to_string(),
                        label: "Acordar".to_string(),
                        sound: "chimes".to_string(),
                        repeat: true,
                        days: [false, true, true, true, true, true, false],
                        snooze: 10,
                        enabled: true,
                        next: String::new(),
                        last_fired_minute: None,
                    },
                    Alarm {
                        id: 2,
                        time: "09:00".to_string(),
                        label: "Reunião diária".to_string(),
                        sound: "chords".to_string(),
                        repeat: true,
                        days: [false, true, true, true, true, true, false],
                        snooze: 5,
                        enabled: true,
                        next: String::new(),
                        last_fired_minute: None,
                    },
                    Alarm {
                        id: 3,
                        time: "18:00".to_string(),
                        label: "Fim do expediente".to_string(),
                        sound: "marimba".to_string(),
                        repeat: false,
                        days: [false; 7],
                        snooze: 10,
                        enabled: false,
                        next: "Desativado".to_string(),
                        last_fired_minute: None,
                    },
                ],
                vec![
                    SavedTimer {
                        id: 1,
                        name: "Café / Chá".to_string(),
                        secs: 180,
                    },
                    SavedTimer {
                        id: 2,
                        name: "Pausa rápida".to_string(),
                        secs: 600,
                    },
                ],
                vec![
                    FocusTask {
                        id: 1,
                        title: "Revisar relatório semanal".to_string(),
                        done: false,
                    },
                    FocusTask {
                        id: 2,
                        title: "Responder e-mails prioritários".to_string(),
                        done: true,
                    },
                ],
            ),
            "es" => (
                vec![
                    Alarm {
                        id: 1,
                        time: "06:30".to_string(),
                        label: "Despertar".to_string(),
                        sound: "chimes".to_string(),
                        repeat: true,
                        days: [false, true, true, true, true, true, false],
                        snooze: 10,
                        enabled: true,
                        next: String::new(),
                        last_fired_minute: None,
                    },
                    Alarm {
                        id: 2,
                        time: "09:00".to_string(),
                        label: "Reunión diaria".to_string(),
                        sound: "chords".to_string(),
                        repeat: true,
                        days: [false, true, true, true, true, true, false],
                        snooze: 5,
                        enabled: true,
                        next: String::new(),
                        last_fired_minute: None,
                    },
                    Alarm {
                        id: 3,
                        time: "18:00".to_string(),
                        label: "Fin de jornada".to_string(),
                        sound: "marimba".to_string(),
                        repeat: false,
                        days: [false; 7],
                        snooze: 10,
                        enabled: false,
                        next: "Desactivado".to_string(),
                        last_fired_minute: None,
                    },
                ],
                vec![
                    SavedTimer {
                        id: 1,
                        name: "Café / Té".to_string(),
                        secs: 180,
                    },
                    SavedTimer {
                        id: 2,
                        name: "Pausa rápida".to_string(),
                        secs: 600,
                    },
                ],
                vec![
                    FocusTask {
                        id: 1,
                        title: "Revisar informe semanal".to_string(),
                        done: false,
                    },
                    FocusTask {
                        id: 2,
                        title: "Responder correos prioritarios".to_string(),
                        done: true,
                    },
                ],
            ),
            "fr" => (
                vec![
                    Alarm {
                        id: 1,
                        time: "06:30".to_string(),
                        label: "Réveil".to_string(),
                        sound: "chimes".to_string(),
                        repeat: true,
                        days: [false, true, true, true, true, true, false],
                        snooze: 10,
                        enabled: true,
                        next: String::new(),
                        last_fired_minute: None,
                    },
                    Alarm {
                        id: 2,
                        time: "09:00".to_string(),
                        label: "Point quotidien".to_string(),
                        sound: "chords".to_string(),
                        repeat: true,
                        days: [false, true, true, true, true, true, false],
                        snooze: 5,
                        enabled: true,
                        next: String::new(),
                        last_fired_minute: None,
                    },
                    Alarm {
                        id: 3,
                        time: "18:00".to_string(),
                        label: "Fin de journée".to_string(),
                        sound: "marimba".to_string(),
                        repeat: false,
                        days: [false; 7],
                        snooze: 10,
                        enabled: false,
                        next: "Désactivé".to_string(),
                        last_fired_minute: None,
                    },
                ],
                vec![
                    SavedTimer {
                        id: 1,
                        name: "Café / Thé".to_string(),
                        secs: 180,
                    },
                    SavedTimer {
                        id: 2,
                        name: "Pause rapide".to_string(),
                        secs: 600,
                    },
                ],
                vec![
                    FocusTask {
                        id: 1,
                        title: "Relire le rapport hebdomadaire".to_string(),
                        done: false,
                    },
                    FocusTask {
                        id: 2,
                        title: "Répondre aux e-mails prioritaires".to_string(),
                        done: true,
                    },
                ],
            ),
            _ => (
                vec![
                    Alarm {
                        id: 1,
                        time: "06:30".to_string(),
                        label: "Wake up".to_string(),
                        sound: "chimes".to_string(),
                        repeat: true,
                        days: [false, true, true, true, true, true, false],
                        snooze: 10,
                        enabled: true,
                        next: String::new(),
                        last_fired_minute: None,
                    },
                    Alarm {
                        id: 2,
                        time: "09:00".to_string(),
                        label: "Daily standup".to_string(),
                        sound: "chords".to_string(),
                        repeat: true,
                        days: [false, true, true, true, true, true, false],
                        snooze: 5,
                        enabled: true,
                        next: String::new(),
                        last_fired_minute: None,
                    },
                    Alarm {
                        id: 3,
                        time: "18:00".to_string(),
                        label: "End of workday".to_string(),
                        sound: "marimba".to_string(),
                        repeat: false,
                        days: [false; 7],
                        snooze: 10,
                        enabled: false,
                        next: "Disabled".to_string(),
                        last_fired_minute: None,
                    },
                ],
                vec![
                    SavedTimer {
                        id: 1,
                        name: "Coffee / Tea".to_string(),
                        secs: 180,
                    },
                    SavedTimer {
                        id: 2,
                        name: "Quick break".to_string(),
                        secs: 600,
                    },
                ],
                vec![
                    FocusTask {
                        id: 1,
                        title: "Review weekly report".to_string(),
                        done: false,
                    },
                    FocusTask {
                        id: 2,
                        title: "Reply to priority emails".to_string(),
                        done: true,
                    },
                ],
            ),
        };

        let mut settings = AppSettings::default();
        settings.language = lang.clone();

        Self {
            alarms,
            saved_timers,
            focus_tasks,
            world_cities: default_world_cities_for_lang(&lang),
            settings,
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::default_for_lang("en")
    }
}

fn city_preset(id: &str, local: bool) -> WorldCity {
    match id {
        "sao_paulo" => WorldCity {
            id: "sao_paulo".to_string(),
            name: "São Paulo".to_string(),
            short: "São Paulo".to_string(),
            tz: "America/Sao_Paulo".to_string(),
            offset_minutes: -180,
            lat: -23.55,
            lon: -46.63,
            local,
        },
        "madrid" => WorldCity {
            id: "madrid".to_string(),
            name: "Madrid".to_string(),
            short: "Madrid".to_string(),
            tz: "Europe/Madrid".to_string(),
            offset_minutes: 60,
            lat: 40.42,
            lon: -3.70,
            local,
        },
        "paris" => WorldCity {
            id: "paris".to_string(),
            name: "Paris".to_string(),
            short: "Paris".to_string(),
            tz: "Europe/Paris".to_string(),
            offset_minutes: 60,
            lat: 48.86,
            lon: 2.35,
            local,
        },
        "london" => WorldCity {
            id: "london".to_string(),
            name: "London".to_string(),
            short: "London".to_string(),
            tz: "Europe/London".to_string(),
            offset_minutes: 0,
            lat: 51.51,
            lon: -0.13,
            local,
        },
        "dubai" => WorldCity {
            id: "dubai".to_string(),
            name: "Dubai".to_string(),
            short: "Dubai".to_string(),
            tz: "Asia/Dubai".to_string(),
            offset_minutes: 240,
            lat: 25.20,
            lon: 55.27,
            local,
        },
        "tokyo" => WorldCity {
            id: "tokyo".to_string(),
            name: "Tokyo".to_string(),
            short: "Tokyo".to_string(),
            tz: "Asia/Tokyo".to_string(),
            offset_minutes: 540,
            lat: 35.68,
            lon: 139.69,
            local,
        },
        _ => WorldCity {
            id: "new_york".to_string(),
            name: "New York".to_string(),
            short: "New York".to_string(),
            tz: "America/New_York".to_string(),
            offset_minutes: -300,
            lat: 40.71,
            lon: -74.01,
            local,
        },
    }
}

pub fn default_world_cities_for_lang(raw_lang: &str) -> Vec<WorldCity> {
    let lang = normalize_language_code(raw_lang);
    let ids = match lang.as_str() {
        "pt-BR" => ["sao_paulo", "new_york", "london", "dubai", "tokyo"],
        "es" => ["madrid", "new_york", "london", "sao_paulo", "tokyo"],
        "fr" => ["paris", "new_york", "london", "dubai", "tokyo"],
        _ => ["new_york", "sao_paulo", "london", "dubai", "tokyo"],
    };
    ids.iter()
        .enumerate()
        .map(|(idx, id)| city_preset(id, idx == 0))
        .collect()
}

pub fn apply_primary_city_for_lang(state: &mut AppState, raw_lang: &str) {
    let lang = normalize_language_code(raw_lang);
    let primary_id = match lang.as_str() {
        "pt-BR" => "sao_paulo",
        "es" => "madrid",
        "fr" => "paris",
        _ => "new_york",
    };

    for city in &mut state.world_cities {
        city.id = normalize_city_id(&city.id);
        city.local = false;
    }

    if let Some(pos) = state.world_cities.iter().position(|c| c.id == primary_id) {
        let mut city = state.world_cities.remove(pos);
        city.local = true;
        state.world_cities.insert(0, city);
    } else {
        state.world_cities.insert(0, city_preset(primary_id, true));
    }
}

pub fn sanitize_loaded_state(state: &mut AppState) {
    state.settings.language = normalize_language_code(&state.settings.language);
    if state.settings.focus_goal_minutes == 0 {
        state.settings.focus_goal_minutes = 120;
    } else {
        state.settings.focus_goal_minutes = state.settings.focus_goal_minutes.clamp(15, 480);
    }
    state.settings.alarm_sound = sanitize_sound_id(&state.settings.alarm_sound);
    for alarm in &mut state.alarms {
        alarm.sound = sanitize_sound_id(&alarm.sound);
    }
    for city in &mut state.world_cities {
        city.id = normalize_city_id(&city.id);
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum IpcCommand {
    Ready,
    SaveState {
        state: AppState,
    },
    AudioStartLoop {
        sound: String,
        volume: u8,
    },
    AudioPlayOnce {
        sound: String,
        volume: u8,
    },
    AudioSetVolume {
        volume: u8,
    },
    AudioStop,
    Notify {
        title: String,
        body: String,
    },
    TestClosedAlarm {
        alarm_id: u64,
    },
    RingSnooze {
        alarm_id: u64,
        minutes: u32,
    },
    RingDismiss {
        alarm_id: u64,
    },
    WindowDrag,
    WindowMinimize,
    WindowToggleMaximize,
    WindowClose,
    WindowSetCompact {
        compact: bool,
    },
    OpenSoundsFolder,
    RefreshCustomSounds,
    CheckUpdates {
        silent: bool,
    },
    DownloadAndInstallUpdate {
        download_url: String,
        checksum_url: String,
        installer_name: String,
    },
    OpenExternalUrl {
        url: String,
    },
}

#[derive(Debug, Serialize)]
pub struct HostPayload {
    pub state: AppState,
    pub system_theme: String,
    pub ring_alarm_id: Option<u64>,
    pub mode: String, // "normal" | "ring"
    pub custom_sounds: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_all_ten_chime_stems_and_legacy_names() {
        for (idx, (id, stem)) in CHIME_SPECS.iter().enumerate() {
            assert_eq!(normalize_sound_id(id), *id);
            assert_eq!(chime_file_stem(id), *stem);
            assert!(stem.starts_with(&format!("{:02}_", idx + 1)));
        }
        assert_eq!(normalize_sound_id("Alarmes"), "chimes");
        assert_eq!(normalize_sound_id("Xilofone"), "marimba");
        assert_eq!(normalize_sound_id("Transição"), "transition");
        assert_eq!(normalize_sound_id("unknown_sound"), "chimes");
    }

    #[test]
    fn serializes_and_deserializes_default_state() {
        let state = AppState::default();
        let json = serde_json::to_string_pretty(&state).expect("serialize");
        let parsed: AppState = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(state, parsed);
        assert_eq!(parsed.settings.language, "en");
        assert_eq!(parsed.alarms.len(), 3);
        assert_eq!(parsed.alarms[0].sound, "chimes");
    }

    #[test]
    fn parses_ipc_commands() {
        let cmd: IpcCommand =
            serde_json::from_str(r#"{"cmd":"audio_start_loop","sound":"marimba","volume":75}"#)
                .expect("ipc parse");
        match cmd {
            IpcCommand::AudioStartLoop { sound, volume } => {
                assert_eq!(sound, "marimba");
                assert_eq!(volume, 75);
            }
            other => panic!("unexpected variant: {other:?}"),
        }
    }

    #[test]
    fn supports_legacy_json_defaults_and_fallback_alarm() {
        let state = AppState::default();
        assert_eq!(state.settings.ambient_volume, 35);
        assert_eq!(state.settings.language, "en");
        assert_eq!(state.alarms[0].last_fired_minute, None);

        let fb = Alarm::fallback_for_id(99, "Eco", 10, "pt-BR");
        assert_eq!(fb.id, 99);
        assert_eq!(fb.sound, "echo");
        assert_eq!(fb.label, "Alarme");
        assert!(fb.enabled);
        assert!(!state.settings.check_updates_on_start);
    }

    #[test]
    fn validates_custom_sound_id_and_blocks_colon_ads() {
        assert!(is_valid_custom_sound_id("custom:alarm_test.wav"));
        assert!(is_valid_custom_sound_id("custom:Morning_Chime.MP3"));
        assert!(is_valid_custom_sound_id("custom:nature_bell.ogg"));
        assert!(is_valid_custom_sound_id("custom:studio_chime.flac"));
        assert!(is_valid_custom_sound_id("custom:phone_tone.m4a"));
        assert!(is_valid_custom_sound_id("custom:soft_ping.aac"));
        assert!(!is_valid_custom_sound_id("custom:D:evil.mp3"));
        assert!(!is_valid_custom_sound_id("custom:note.txt:stream.wav"));
        assert!(!is_valid_custom_sound_id("custom:../escape.mp3"));
        assert!(!is_valid_custom_sound_id("custom:sub\\file.wav"));
    }
}
