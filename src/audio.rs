use crate::models::{chime_file_stem, is_valid_custom_sound_id, normalize_sound_id, CHIME_SPECS};
use crate::storage::{data_dir, log_event};
use rodio::{Decoder, OutputStream, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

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

/// Lists user-dropped `.mp3` / `.wav` alarm files inside `%APPDATA%\Horus\sounds\`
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
        let Some(stem) = lower
            .strip_suffix(".mp3")
            .or_else(|| lower.strip_suffix(".wav"))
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
        for ext in ["wav", "mp3"] {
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
                let Ok((_stream, handle)) = OutputStream::try_default() else {
                    log_event(
                        "ERROR",
                        "audio::OutputStream",
                        "failed to initialize default audio output stream",
                    );
                    return;
                };
                let mut active_sink: Option<Sink> = None;

                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        AudioCmd::Stop => {
                            if let Some(sink) = active_sink.take() {
                                sink.stop();
                            }
                        }
                        AudioCmd::SetVolume(vol) => {
                            if let Some(ref sink) = active_sink {
                                sink.set_volume((vol.clamp(0, 100) as f32) / 100.0);
                            }
                        }
                        AudioCmd::StartLoop { sound, volume } => {
                            if let Some(sink) = active_sink.take() {
                                sink.stop();
                            }
                            if let Ok(sink) = Sink::try_new(&handle) {
                                sink.set_volume((volume.clamp(0, 100) as f32) / 100.0);
                                append_sound(&sink, &sound, true);
                                sink.play();
                                active_sink = Some(sink);
                            }
                        }
                        AudioCmd::PlayOnce { sound, volume } => {
                            if let Some(sink) = active_sink.take() {
                                sink.stop();
                            }
                            if let Ok(sink) = Sink::try_new(&handle) {
                                sink.set_volume((volume.clamp(0, 100) as f32) / 100.0);
                                append_sound(&sink, &sound, false);
                                sink.play();
                                active_sink = Some(sink);
                            }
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

fn append_sound(sink: &Sink, sound: &str, looped: bool) {
    if let Some(path) = resolve_custom_chime_path(sound) {
        if let Ok(file) = File::open(&path) {
            if let Ok(decoder) = Decoder::new(BufReader::new(file)) {
                if looped {
                    sink.append(decoder.repeat_infinite());
                } else {
                    sink.append(decoder);
                }
                return;
            }
        }
        log_event(
            "WARN",
            "audio::append_sound",
            &format!("custom audio unreadable at {}, falling back to synth", path.display()),
        );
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
            let file = File::open(&path).expect("open bundled alarm mp3");
            let decoder = Decoder::new(BufReader::new(file))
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
}
