use crate::models::{chime_file_stem, is_valid_custom_sound_id, normalize_sound_id, CHIME_SPECS};
use crate::storage::{data_dir, log_event};
use rodio::{Decoder, OutputStream, Sink, Source};
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

const CUSTOM_AUDIO_EXTENSIONS: &[&str] = &["wav", "mp3", "ogg", "flac", "m4a", "aac"];
const MAX_CUSTOM_AUDIO_BYTES: u64 = 50 * 1024 * 1024;

#[derive(Debug)]
enum AudioCmd {
    StartLoop { sound: String, volume: u8 },
    PlayOnce { sound: String, volume: u8 },
    SetVolume(u8),
    Stop,
}

#[derive(Clone)]
pub struct AudioEngine {
    tx: Sender<AudioCmd>,
}

/// Lists user-dropped audio alarm files inside `%APPDATA%\Horus\sounds\`
/// (skipping override stems `01_chimes`..`10_ascending` so overrides replace built-ins cleanly).
pub fn list_custom_alarm_files() -> Vec<String> {
    let dir = data_dir().join("sounds");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(fname) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let lower = fname.to_ascii_lowercase();
        let Some(stem) = CUSTOM_AUDIO_EXTENSIONS
            .iter()
            .find_map(|ext| lower.strip_suffix(&format!(".{ext}")))
        else {
            continue;
        };
        if CHIME_SPECS.iter().any(|(_, builtin)| *builtin == stem) {
            continue;
        }
        files.push(fname.to_string());
    }
    files.sort_by_key(|s| s.to_ascii_lowercase());
    files
}

/// Checks custom sounds in priority order:
/// - `custom:<filename>` in `%APPDATA%\Horus\sounds\<filename>`
/// - built-in stem overrides in `%APPDATA%\Horus\sounds\`, `%APPDATA%\Horus\sounds\alarms\`, then `<exe_dir>\sounds\alarms\`.
pub fn resolve_custom_chime_path(sound: &str) -> Option<PathBuf> {
    if is_valid_custom_sound_id(sound) {
        let candidate = data_dir().join("sounds").join(&sound[7..]);
        if candidate.is_file() {
            return Some(candidate);
        }
        return None;
    }

    let stem = chime_file_stem(sound);
    let mut dirs = vec![
        data_dir().join("sounds"),
        data_dir().join("sounds").join("alarms"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("sounds").join("alarms"));
        }
    }

    for dir in dirs {
        for ext in CUSTOM_AUDIO_EXTENSIONS {
            let candidate = dir.join(format!("{stem}.{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

impl AudioEngine {
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<AudioCmd>();
        std::thread::Builder::new()
            .name("horus-audio".to_string())
            .spawn(move || {
                let mut active_playback: Option<(OutputStream, Sink)> = None;

                while let Ok(cmd) = rx.recv() {
                    let (sound, volume, looped) = match cmd {
                        AudioCmd::Stop => {
                            if let Some((_stream, sink)) = active_playback.take() {
                                sink.stop();
                            }
                            continue;
                        }
                        AudioCmd::SetVolume(vol) => {
                            if let Some((_, ref sink)) = active_playback {
                                sink.set_volume((vol.clamp(0, 100) as f32) / 100.0);
                            }
                            continue;
                        }
                        AudioCmd::StartLoop { sound, volume } => (sound, volume, true),
                        AudioCmd::PlayOnce { sound, volume } => (sound, volume, false),
                    };

                    if let Some((_stream, sink)) = active_playback.take() {
                        sink.stop();
                    }

                    match OutputStream::try_default() {
                        Ok((stream, handle)) => match Sink::try_new(&handle) {
                            Ok(sink) => {
                                sink.set_volume((volume.clamp(0, 100) as f32) / 100.0);
                                append_sound(&sink, &sound, looped);
                                sink.play();
                                active_playback = Some((stream, sink));
                            }
                            Err(err) => {
                                log_event(
                                    "ERROR",
                                    "audio::Sink::try_new",
                                    &format!("failed to create audio sink: {err}"),
                                );
                            }
                        },
                        Err(err) => {
                            log_event(
                                "ERROR",
                                "audio::OutputStream::try_default",
                                &format!("failed to open default audio output device: {err}"),
                            );
                        }
                    }
                }
            })
            .ok();
        Self { tx }
    }

    pub fn start_loop(&self, sound: impl Into<String>, volume: u8) {
        let _ = self.tx.send(AudioCmd::StartLoop {
            sound: sound.into(),
            volume,
        });
    }

    pub fn play_once(&self, sound: impl Into<String>, volume: u8) {
        let _ = self.tx.send(AudioCmd::PlayOnce {
            sound: sound.into(),
            volume,
        });
    }

    pub fn set_volume(&self, volume: u8) {
        let _ = self.tx.send(AudioCmd::SetVolume(volume));
    }

    pub fn stop(&self) {
        let _ = self.tx.send(AudioCmd::Stop);
    }
}

fn magic_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .take(12)
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn find_mpeg_frame_sync(slice: &[u8], start: usize) -> Option<usize> {
    let limit = slice.len().min(65_536);
    if limit < 4 || start >= limit - 3 {
        return None;
    }
    for i in start..(limit - 3) {
        let b0 = slice[i];
        let b1 = slice[i + 1];
        let b2 = slice[i + 2];
        if b0 == 0xFF
            && (b1 & 0xE0) == 0xE0
            && (b1 & 0x18) != 0x08
            && (b1 & 0x06) != 0x00
            && (b2 & 0xF0) != 0xF0
        {
            return Some(i);
        }
    }
    None
}

pub(crate) fn strip_id3v2_and_seek_mp3_sync(bytes: &[u8]) -> Option<&[u8]> {
    if bytes.len() >= 10 && &bytes[0..3] == b"ID3" {
        let tag_size = ((bytes[6] as usize & 0x7F) << 21)
            | ((bytes[7] as usize & 0x7F) << 14)
            | ((bytes[8] as usize & 0x7F) << 7)
            | (bytes[9] as usize & 0x7F);
        let footer = if (bytes[5] & 0x10) != 0 { 10 } else { 0 };
        let offset = 10usize.saturating_add(tag_size).saturating_add(footer);
        let after = bytes.get(offset..)?;
        if let Some(sync_idx) = find_mpeg_frame_sync(after, 0) {
            return Some(&after[sync_idx..]);
        }
        return Some(after);
    }
    find_mpeg_frame_sync(bytes, 1).map(|idx| &bytes[idx..])
}

fn append_sound(sink: &Sink, sound: &str, looped: bool) {
    if let Some(path) = resolve_custom_chime_path(sound) {
        let meta = std::fs::metadata(&path);
        match meta {
            Ok(m) if m.len() == 0 || m.len() > MAX_CUSTOM_AUDIO_BYTES => {
                log_event(
                    "WARN",
                    "audio::append_sound",
                    &format!(
                        "custom audio rejected by size ({} bytes) at {}, falling back to synth",
                        m.len(),
                        path.display()
                    ),
                );
            }
            Ok(_) => match std::fs::read(&path) {
                Ok(bytes) => match Decoder::new(Cursor::new(bytes.clone())) {
                    Ok(decoder) => {
                        if looped {
                            sink.append(decoder.repeat_infinite());
                        } else {
                            sink.append(decoder);
                        }
                        return;
                    }
                    Err(primary_err) => {
                        if let Some(trimmed) = strip_id3v2_and_seek_mp3_sync(&bytes) {
                            match Decoder::new_mp3(Cursor::new(trimmed.to_vec())) {
                                Ok(decoder) => {
                                    log_event(
                                        "WARN",
                                        "audio::append_sound",
                                        &format!(
                                            "custom audio decoded after stripping ID3v2/leading bytes at {}",
                                            path.display()
                                        ),
                                    );
                                    if looped {
                                        sink.append(decoder.repeat_infinite());
                                    } else {
                                        sink.append(decoder);
                                    }
                                    return;
                                }
                                Err(retry_err) => {
                                    log_event(
                                        "WARN",
                                        "audio::append_sound",
                                        &format!(
                                            "custom audio failed to decode at {} (size={}, magic=[{}], primary={}, retry={}), falling back to synth",
                                            path.display(),
                                            bytes.len(),
                                            magic_hex(&bytes),
                                            primary_err,
                                            retry_err
                                        ),
                                    );
                                }
                            }
                        } else {
                            log_event(
                                "WARN",
                                "audio::append_sound",
                                &format!(
                                    "custom audio failed to decode at {} (size={}, magic=[{}], err={}), falling back to synth",
                                    path.display(),
                                    bytes.len(),
                                    magic_hex(&bytes),
                                    primary_err
                                ),
                            );
                        }
                    }
                },
                Err(io_err) => {
                    log_event(
                        "WARN",
                        "audio::append_sound",
                        &format!(
                            "failed to read custom audio at {}: {io_err}, falling back to synth",
                            path.display()
                        ),
                    );
                }
            },
            Err(io_err) => {
                log_event(
                    "WARN",
                    "audio::append_sound",
                    &format!(
                        "failed to stat custom audio at {}: {io_err}, falling back to synth",
                        path.display()
                    ),
                );
            }
        }
    }

    let synth = SynthesizedChime::new(sound);
    if looped {
        sink.append(synth.repeat_infinite());
    } else {
        sink.append(synth);
    }
}

#[derive(Clone, Copy)]
struct ToneNote {
    start_s: f32,
    freq: f32,
    decay: f32,
    harmonic2: f32,
}

/// 100% original pure-Rust polyphonic chime synthesizer with 10 distinct musical patterns.
#[derive(Clone)]
pub struct SynthesizedChime {
    sample_rate: u32,
    sample_idx: u64,
    total_samples: u64,
    notes: &'static [ToneNote],
}

impl SynthesizedChime {
    pub fn new(sound: &str) -> Self {
        let sample_rate = 44_100;
        let id = normalize_sound_id(sound);
        let (dur_ms, notes): (u64, &'static [ToneNote]) = match id {
            // 01. Solar Chimes — calm overlapping bell ostinato
            "chimes" => (
                2800,
                &[
                    ToneNote { start_s: 0.00, freq: 523.25, decay: 2.6, harmonic2: 0.25 },
                    ToneNote { start_s: 0.22, freq: 659.25, decay: 2.8, harmonic2: 0.22 },
                    ToneNote { start_s: 0.44, freq: 783.99, decay: 2.6, harmonic2: 0.20 },
                    ToneNote { start_s: 0.68, freq: 659.25, decay: 2.5, harmonic2: 0.22 },
                    ToneNote { start_s: 1.05, freq: 587.33, decay: 2.4, harmonic2: 0.24 },
                    ToneNote { start_s: 1.28, freq: 783.99, decay: 2.5, harmonic2: 0.20 },
                    ToneNote { start_s: 1.52, freq: 1046.50, decay: 2.2, harmonic2: 0.16 },
                ],
            ),
            // 02. Warm Marimba — percussive wooden pentatonic bounce
            "marimba" => (
                2200,
                &[
                    ToneNote { start_s: 0.00, freq: 587.33, decay: 6.5, harmonic2: 0.10 },
                    ToneNote { start_s: 0.18, freq: 783.99, decay: 6.5, harmonic2: 0.10 },
                    ToneNote { start_s: 0.36, freq: 880.00, decay: 6.0, harmonic2: 0.10 },
                    ToneNote { start_s: 0.62, freq: 1174.66, decay: 5.5, harmonic2: 0.08 },
                ],
            ),
            // 03. Warm Chords — rich dreamy Fmaj9 / G6 bloom
            "chords" => (
                3200,
                &[
                    ToneNote { start_s: 0.00, freq: 349.23, decay: 1.7, harmonic2: 0.18 },
                    ToneNote { start_s: 0.03, freq: 440.00, decay: 1.8, harmonic2: 0.18 },
                    ToneNote { start_s: 0.06, freq: 523.25, decay: 1.8, harmonic2: 0.15 },
                    ToneNote { start_s: 0.09, freq: 659.25, decay: 1.9, harmonic2: 0.12 },
                    ToneNote { start_s: 1.35, freq: 392.00, decay: 1.7, harmonic2: 0.18 },
                    ToneNote { start_s: 1.38, freq: 493.88, decay: 1.8, harmonic2: 0.16 },
                    ToneNote { start_s: 1.41, freq: 587.33, decay: 1.8, harmonic2: 0.14 },
                    ToneNote { start_s: 1.44, freq: 783.99, decay: 1.9, harmonic2: 0.12 },
                ],
            ),
            // 04. Soft Tap — crisp glassy double droplet pulse
            "tap" => (
                2000,
                &[
                    ToneNote { start_s: 0.00, freq: 880.00, decay: 7.5, harmonic2: 0.14 },
                    ToneNote { start_s: 0.16, freq: 1174.66, decay: 7.0, harmonic2: 0.12 },
                    ToneNote { start_s: 0.68, freq: 880.00, decay: 7.5, harmonic2: 0.14 },
                    ToneNote { start_s: 0.84, freq: 1318.51, decay: 6.5, harmonic2: 0.10 },
                ],
            ),
            // 05. Morning Jingle — upbeat bright acoustic melody
            "jingle" => (
                2900,
                &[
                    ToneNote { start_s: 0.00, freq: 523.25, decay: 4.5, harmonic2: 0.20 },
                    ToneNote { start_s: 0.18, freq: 659.25, decay: 4.5, harmonic2: 0.20 },
                    ToneNote { start_s: 0.36, freq: 783.99, decay: 4.2, harmonic2: 0.18 },
                    ToneNote { start_s: 0.56, freq: 1046.50, decay: 3.4, harmonic2: 0.15 },
                    ToneNote { start_s: 0.92, freq: 783.99, decay: 4.2, harmonic2: 0.18 },
                    ToneNote { start_s: 1.12, freq: 880.00, decay: 3.0, harmonic2: 0.16 },
                ],
            ),
            // 06. Horizon Transition — smooth sweeping mid-tone shimmer
            "transition" => (
                2800,
                &[
                    ToneNote { start_s: 0.00, freq: 392.00, decay: 2.3, harmonic2: 0.22 },
                    ToneNote { start_s: 0.26, freq: 493.88, decay: 2.3, harmonic2: 0.22 },
                    ToneNote { start_s: 0.52, freq: 587.33, decay: 2.2, harmonic2: 0.20 },
                    ToneNote { start_s: 0.80, freq: 523.25, decay: 2.2, harmonic2: 0.20 },
                    ToneNote { start_s: 1.08, freq: 659.25, decay: 2.1, harmonic2: 0.18 },
                ],
            ),
            // 07. Gentle Descending — sparkling waterfall bells
            "descending" => (
                2700,
                &[
                    ToneNote { start_s: 0.00, freq: 1318.51, decay: 3.6, harmonic2: 0.15 },
                    ToneNote { start_s: 0.24, freq: 1174.66, decay: 3.6, harmonic2: 0.15 },
                    ToneNote { start_s: 0.48, freq: 987.77, decay: 3.5, harmonic2: 0.16 },
                    ToneNote { start_s: 0.72, freq: 783.99, decay: 3.2, harmonic2: 0.18 },
                    ToneNote { start_s: 0.98, freq: 659.25, decay: 2.5, harmonic2: 0.20 },
                ],
            ),
            // 08. Playful Bounce — light staccato pluck sequence
            "bounce" => (
                2200,
                &[
                    ToneNote { start_s: 0.00, freq: 659.25, decay: 7.2, harmonic2: 0.16 },
                    ToneNote { start_s: 0.15, freq: 987.77, decay: 7.2, harmonic2: 0.14 },
                    ToneNote { start_s: 0.30, freq: 783.99, decay: 7.0, harmonic2: 0.16 },
                    ToneNote { start_s: 0.48, freq: 1174.66, decay: 6.0, harmonic2: 0.12 },
                ],
            ),
            // 09. Canyon Echo — spacious resonant echoes fading out
            "echo" => (
                3000,
                &[
                    ToneNote { start_s: 0.00, freq: 587.33, decay: 2.4, harmonic2: 0.20 },
                    ToneNote { start_s: 0.34, freq: 587.33, decay: 3.1, harmonic2: 0.14 },
                    ToneNote { start_s: 0.68, freq: 783.99, decay: 2.4, harmonic2: 0.18 },
                    ToneNote { start_s: 1.02, freq: 783.99, decay: 3.2, harmonic2: 0.12 },
                ],
            ),
            // 10. Dawn Ascending — gentle hopeful rising scale
            _ => (
                2500,
                &[
                    ToneNote { start_s: 0.00, freq: 440.00, decay: 3.5, harmonic2: 0.18 },
                    ToneNote { start_s: 0.20, freq: 523.25, decay: 3.5, harmonic2: 0.18 },
                    ToneNote { start_s: 0.40, freq: 659.25, decay: 3.4, harmonic2: 0.16 },
                    ToneNote { start_s: 0.60, freq: 783.99, decay: 3.2, harmonic2: 0.16 },
                    ToneNote { start_s: 0.82, freq: 1046.50, decay: 2.6, harmonic2: 0.14 },
                ],
            ),
        };

        Self {
            sample_rate,
            sample_idx: 0,
            total_samples: (sample_rate as u64) * dur_ms / 1000,
            notes,
        }
    }
}

impl Iterator for SynthesizedChime {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.sample_idx >= self.total_samples {
            return None;
        }
        let t = (self.sample_idx as f32) / (self.sample_rate as f32);
        self.sample_idx += 1;

        let mut acc = 0.0_f32;
        for note in self.notes {
            let local_t = t - note.start_s;
            if local_t >= 0.0 && local_t < 2.2 {
                let attack = (local_t / 0.018).min(1.0);
                let env = attack * (-local_t * note.decay).exp();
                let fund = (2.0 * std::f32::consts::PI * note.freq * local_t).sin();
                let harm = (2.0 * std::f32::consts::PI * (note.freq * 2.0) * local_t).sin();
                acc += (fund + harm * note.harmonic2) * env * 0.22;
            }
        }
        Some(acc.clamp(-0.92, 0.92))
    }
}

impl Source for SynthesizedChime {
    fn current_frame_len(&self) -> Option<usize> {
        Some((self.total_samples - self.sample_idx) as usize)
    }

    fn channels(&self) -> u16 {
        1
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_millis(
            (self.total_samples * 1000) / u64::from(self.sample_rate),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::CHIME_SPECS;

    #[test]
    fn all_ten_synthesized_chimes_produce_audio() {
        for (id, _) in CHIME_SPECS {
            let synth = SynthesizedChime::new(id);
            assert_eq!(synth.channels(), 1);
            assert_eq!(synth.sample_rate(), 44_100);
            let non_zero = synth.take(44_100).filter(|s| s.abs() > 0.001).count();
            assert!(non_zero > 5_000, "chime {id} generated insufficient signal");
        }
    }

    #[test]
    fn resolves_custom_chime_path_without_panicking() {
        // Should cleanly return None unless user placed custom WAV/MP3 files
        let res = resolve_custom_chime_path("marimba");
        if let Some(p) = res {
            assert!(p.to_string_lossy().contains("02_marimba"));
        }
    }

    #[test]
    fn bundled_alarm_mp3s_decode_cleanly_in_rodio() {
        for (_, stem) in CHIME_SPECS {
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join("sounds")
                .join("alarms")
                .join(format!("{stem}.mp3"));
            assert!(path.is_file(), "missing bundled alarm chime {}", path.display());
            let bytes = std::fs::read(&path).expect("read bundled alarm mp3");
            let decoder = Decoder::new(Cursor::new(bytes))
                .unwrap_or_else(|e| panic!("rodio failed to decode {}: {e}", path.display()));
            assert!(decoder.channels() > 0, "no channels in {}", path.display());
            assert!(decoder.sample_rate() > 0, "invalid sample rate in {}", path.display());
            assert_eq!(
                decoder.take(1024).count(),
                1024,
                "insufficient decoded frames in {}",
                path.display()
            );
        }
    }

    #[test]
    fn strips_id3v2_and_finds_mpeg_sync_frame() {
        let mut fake = vec![b'I', b'D', b'3', 4, 0, 0, 0, 0, 0, 4, 0xAA, 0xBB, 0xCC, 0xDD];
        fake.extend_from_slice(&[0x00, 0x00, 0xFF, 0xFB, 0x90, 0x64]);
        let trimmed = strip_id3v2_and_seek_mp3_sync(&fake).expect("should find MPEG sync");
        assert_eq!(&trimmed[..2], &[0xFF, 0xFB]);
    }
}
