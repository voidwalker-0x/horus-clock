use crate::models::{Alarm, AppState};
use crate::storage::log_event;
use chrono::{DateTime, Datelike, Duration, Local, NaiveTime, TimeZone};
use std::collections::HashSet;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const DAY_TAG_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

pub fn parse_hhmm(hhmm: &str) -> Option<NaiveTime> {
    let mut parts = hhmm.split(':');
    let hh: u32 = parts.next()?.parse().ok()?;
    let mm: u32 = parts.next()?.parse().ok()?;
    NaiveTime::from_hms_opt(hh, mm, 0)
}

pub fn next_trigger_at(alarm: &Alarm, now: DateTime<Local>) -> Option<DateTime<Local>> {
    if !alarm.enabled {
        return None;
    }
    let target_time = parse_hhmm(&alarm.time)?;
    let has_repeat_days = alarm.repeat && alarm.days.iter().any(|&d| d);

    if !has_repeat_days {
        let today = now.date_naive();
        if let Some(dt) = Local.from_local_datetime(&today.and_time(target_time)).earliest() {
            if dt > now {
                return Some(dt);
            }
        }
        let tomorrow = today + Duration::days(1);
        return Local
            .from_local_datetime(&tomorrow.and_time(target_time))
            .earliest();
    }

    for offset_days in 0..=7 {
        let date = now.date_naive() + Duration::days(offset_days);
        let weekday_idx = date.weekday().num_days_from_sunday() as usize;
        if alarm.days.get(weekday_idx).copied().unwrap_or(false) {
            if let Some(dt) = Local.from_local_datetime(&date.and_time(target_time)).earliest() {
                if dt > now {
                    return Some(dt);
                }
            }
        }
    }
    None
}

pub fn compute_snooze_time(now: DateTime<Local>, snooze_minutes: u32) -> DateTime<Local> {
    let mins = i64::from(snooze_minutes.max(1));
    now + Duration::minutes(mins)
}

pub fn format_next_countdown_lang(alarm: &Alarm, now: DateTime<Local>, lang: &str) -> String {
    let disabled = match lang {
        "pt-BR" => "Desativado",
        "es" => "Desactivado",
        "fr" => "Désactivé",
        _ => "Disabled",
    };
    let Some(next) = next_trigger_at(alarm, now) else {
        return disabled.to_string();
    };
    let secs = (next - now).num_seconds().max(60);
    let total_mins = (secs + 59) / 60;
    let days = total_mins / (24 * 60);
    let hours = (total_mins % (24 * 60)) / 60;
    let mins = total_mins % 60;

    let prefix = match lang {
        "pt-BR" => "Toca em",
        "es" => "Suena en",
        "fr" => "Sonne dans",
        _ => "Rings in",
    };

    if days > 0 {
        format!("{prefix} {days}d {hours}h")
    } else if hours > 0 {
        format!("{prefix} {hours}h {mins}m")
    } else {
        format!("{prefix} {mins} min")
    }
}

pub fn refresh_next_labels(state: &mut AppState) {
    let now = Local::now();
    let lang = state.settings.language.clone();
    for alarm in &mut state.alarms {
        alarm.next = format_next_countdown_lang(alarm, now, &lang);
    }
}

fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn build_task_xml(
    exe_path: &str,
    args: &str,
    trigger_dt: DateTime<Local>,
    repeat_days: Option<&[bool; 7]>,
    wake_to_run: bool,
) -> String {
    let boundary = trigger_dt.format("%Y-%m-%dT%H:%M:%S").to_string();
    let trigger_block = match repeat_days.filter(|d| d.iter().any(|&on| on)) {
        Some(days) => {
            let mut tags = String::new();
            for (idx, on) in days.iter().enumerate() {
                if *on {
                    tags.push_str(&format!("          <{} />\r\n", DAY_TAG_NAMES[idx]));
                }
            }
            format!(
                "    <CalendarTrigger>\r\n      <StartBoundary>{boundary}</StartBoundary>\r\n      <Enabled>true</Enabled>\r\n      <ScheduleByWeek>\r\n        <DaysOfWeek>\r\n{tags}        </DaysOfWeek>\r\n        <WeeksInterval>1</WeeksInterval>\r\n      </ScheduleByWeek>\r\n    </CalendarTrigger>"
            )
        }
        None => format!(
            "    <TimeTrigger>\r\n      <StartBoundary>{boundary}</StartBoundary>\r\n      <Enabled>true</Enabled>\r\n    </TimeTrigger>"
        ),
    };

    let exe_esc = xml_escape(exe_path);
    let args_esc = xml_escape(args);
    let wake_flag = if wake_to_run { "true" } else { "false" };

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n\
<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\r\n\
  <RegistrationInfo>\r\n\
    <Description>Horus scheduled alarm</Description>\r\n\
  </RegistrationInfo>\r\n\
  <Triggers>\r\n\
{trigger_block}\r\n\
  </Triggers>\r\n\
  <Principals>\r\n\
    <Principal id=\"Author\">\r\n\
      <LogonType>InteractiveToken</LogonType>\r\n\
      <RunLevel>LeastPrivilege</RunLevel>\r\n\
    </Principal>\r\n\
  </Principals>\r\n\
  <Settings>\r\n\
    <MultipleInstancesPolicy>Parallel</MultipleInstancesPolicy>\r\n\
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\r\n\
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\r\n\
    <AllowHardTerminate>true</AllowHardTerminate>\r\n\
    <StartWhenAvailable>true</StartWhenAvailable>\r\n\
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>\r\n\
    <AllowStartOnDemand>true</AllowStartOnDemand>\r\n\
    <Enabled>true</Enabled>\r\n\
    <Hidden>false</Hidden>\r\n\
    <WakeToRun>{wake_flag}</WakeToRun>\r\n\
    <ExecutionTimeLimit>PT10M</ExecutionTimeLimit>\r\n\
    <Priority>5</Priority>\r\n\
  </Settings>\r\n\
  <Actions Context=\"Author\">\r\n\
    <Exec>\r\n\
      <Command>{exe_esc}</Command>\r\n\
      <Arguments>{args_esc}</Arguments>\r\n\
    </Exec>\r\n\
  </Actions>\r\n\
</Task>\r\n"
    )
}

fn write_utf16_le_file(path: &Path, content: &str) -> anyhow::Result<()> {
    use std::io::Write;
    let mut bytes = Vec::with_capacity(2 + content.len() * 2);
    bytes.extend_from_slice(&[0xFF, 0xFE]); // UTF-16LE BOM
    for unit in content.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(&bytes)?;
    Ok(())
}

fn run_schtasks(args: &[&str]) -> anyhow::Result<String> {
    let schtasks_exe = crate::win_native::system32_exe("schtasks.exe");
    let output = Command::new(schtasks_exe)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        anyhow::bail!("schtasks failed ({}): {} {}", output.status, stdout.trim(), stderr.trim())
    }
}

pub fn delete_task(task_name: &str) {
    let full = format!("\\Horus\\{task_name}");
    let _ = run_schtasks(&["/Delete", "/TN", &full, "/F"]);
}

pub fn register_xml_task(task_name: &str, xml: &str) -> anyhow::Result<()> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let xml_path = crate::storage::data_dir().join(format!(
        "horus_task_{task_name}_{}_{nanos}.xml",
        std::process::id()
    ));
    write_utf16_le_file(&xml_path, xml)?;
    let full = format!("\\Horus\\{task_name}");
    let xml_str = xml_path.to_string_lossy().to_string();
    let res = run_schtasks(&["/Create", "/TN", &full, "/XML", &xml_str, "/F"]);
    let _ = std::fs::remove_file(&xml_path);
    res.map(|_| ())
}

fn list_existing_horus_tasks() -> Vec<String> {
    let Ok(out) = run_schtasks(&["/Query", "/TN", "\\Horus\\", "/FO", "CSV", "/NH"]) else {
        return Vec::new();
    };
    out.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }
            let first_col = trimmed.split(',').next()?.trim_matches('"');
            first_col.strip_prefix("\\Horus\\").map(str::to_string)
        })
        .collect()
}

pub fn should_keep_snooze_task(
    task_name: &str,
    background_alarms: bool,
    enabled_alarm_ids: &HashSet<u64>,
) -> bool {
    if !background_alarms {
        return false;
    }
    let Some(id_str) = task_name.strip_prefix("Snooze_") else {
        return false;
    };
    let Ok(id) = id_str.parse::<u64>() else {
        return false;
    };
    enabled_alarm_ids.contains(&id)
}

pub fn sync_all_alarms(state: &AppState) {
    let Ok(exe) = std::env::current_exe() else {
        log_event("ERROR", "scheduler::sync_all_alarms", "current_exe failed");
        return;
    };
    let exe_str = exe.to_string_lossy().to_string();
    let now = Local::now();

    let mut wanted_tasks: Vec<String> = Vec::new();
    let enabled_alarm_ids: HashSet<u64> = state
        .alarms
        .iter()
        .filter(|a| a.enabled)
        .map(|a| a.id)
        .collect();

    if state.settings.background_alarms {
        for alarm in &state.alarms {
            if !alarm.enabled {
                continue;
            }
            let Some(trigger_dt) = next_trigger_at(alarm, now) else {
                continue;
            };
            let task_name = format!("Alarm_{}", alarm.id);
            let args = format!("--ring-alarm {}", alarm.id);
            let repeat_days = if alarm.repeat && alarm.days.iter().any(|&d| d) {
                Some(&alarm.days)
            } else {
                None
            };
            let xml = build_task_xml(
                &exe_str,
                &args,
                trigger_dt,
                repeat_days,
                state.settings.wake_screen,
            );
            if let Err(err) = register_xml_task(&task_name, &xml) {
                log_event(
                    "ERROR",
                    "scheduler::sync_all_alarms",
                    &format!("failed to register task {task_name}: {err}"),
                );
            } else {
                wanted_tasks.push(task_name);
            }
        }
    }

    for existing in list_existing_horus_tasks() {
        if existing.starts_with("Alarm_") && !wanted_tasks.contains(&existing) {
            delete_task(&existing);
        } else if existing.starts_with("Snooze_")
            && !should_keep_snooze_task(&existing, state.settings.background_alarms, &enabled_alarm_ids)
        {
            delete_task(&existing);
        }
    }
}

pub fn schedule_snooze(alarm_id: u64, snooze_mins: u32, wake_screen: bool) -> anyhow::Result<()> {
    let exe = std::env::current_exe()?;
    let exe_str = exe.to_string_lossy().to_string();
    let trigger_dt = compute_snooze_time(Local::now(), snooze_mins);
    let task_name = format!("Snooze_{alarm_id}");
    let args = format!("--ring-alarm {alarm_id}");
    let xml = build_task_xml(&exe_str, &args, trigger_dt, None, wake_screen);
    register_xml_task(&task_name, &xml)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn sample_alarm(time: &str, repeat: bool, days: [bool; 7]) -> Alarm {
        Alarm {
            id: 42,
            time: time.to_string(),
            label: "Test".to_string(),
            sound: "chimes".to_string(),
            repeat,
            days,
            snooze: 10,
            enabled: true,
            next: String::new(),
            last_fired_minute: None,
        }
    }

    #[test]
    fn computes_one_shot_same_day_and_next_day() {
        // Monday 2026-12-07 09:00
        let now = Local.with_ymd_and_hms(2026, 12, 7, 9, 0, 0).unwrap();

        let later = sample_alarm("10:30", false, [false; 7]);
        let dt_later = next_trigger_at(&later, now).unwrap();
        assert_eq!(dt_later.date_naive(), now.date_naive());
        assert_eq!(dt_later.format("%H:%M").to_string(), "10:30");

        let earlier = sample_alarm("08:00", false, [false; 7]);
        let dt_earlier = next_trigger_at(&earlier, now).unwrap();
        assert_eq!(
            dt_earlier.date_naive(),
            now.date_naive() + Duration::days(1)
        );
    }

    #[test]
    fn computes_weekly_repeat_wrap_around() {
        // Monday 2026-12-07 09:00 -> only Wednesday (idx 3) enabled
        let now = Local.with_ymd_and_hms(2026, 12, 7, 9, 0, 0).unwrap();
        let mut days = [false; 7];
        days[3] = true; // Wednesday
        let alarm = sample_alarm("07:15", true, days);
        let dt = next_trigger_at(&alarm, now).unwrap();
        assert_eq!(dt.weekday(), chrono::Weekday::Wed);
        assert_eq!(dt.format("%H:%M").to_string(), "07:15");
    }

    #[test]
    fn computes_snooze_time_correctly() {
        let now = Local.with_ymd_and_hms(2026, 12, 7, 6, 30, 0).unwrap();
        let snoozed = compute_snooze_time(now, 10);
        assert_eq!(snoozed.format("%H:%M:%S").to_string(), "06:40:00");
    }

    #[test]
    fn builds_valid_xml_with_escaped_paths_and_days() {
        let dt = Local.with_ymd_and_hms(2026, 12, 8, 6, 30, 0).unwrap();
        let days = [false, true, false, false, false, true, false];
        let xml = build_task_xml(r"C:\Program Files\Horus & Co\horus.exe", "--ring-alarm 7", dt, Some(&days), true);
        assert!(xml.contains("Horus &amp; Co\\horus.exe"));
        assert!(xml.contains("<Arguments>--ring-alarm 7</Arguments>"));
        assert!(xml.contains("<Monday />"));
        assert!(xml.contains("<Friday />"));
        assert!(xml.contains("<WakeToRun>true</WakeToRun>"));
        assert!(xml.contains("<StartWhenAvailable>true</StartWhenAvailable>"));
    }

    #[test]
    fn removes_snooze_tasks_for_deleted_or_disabled_alarms() {
        let mut enabled = HashSet::new();
        enabled.insert(7);
        assert!(should_keep_snooze_task("Snooze_7", true, &enabled));
        assert!(!should_keep_snooze_task("Snooze_99", true, &enabled));
        assert!(!should_keep_snooze_task("Snooze_7", false, &enabled));
        assert!(!should_keep_snooze_task("Snooze_bad", true, &enabled));
    }
}
