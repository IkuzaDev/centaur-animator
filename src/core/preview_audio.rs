use rodio::{OutputStream, Sink, Source};
use std::{
    fs::File,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
#[derive(Clone, Debug, PartialEq)]
struct Command {
    path: Option<String>,
    playing: bool,
    head: f32,
    duration: f32,
    volume: f32,
    revision: u64,
}
#[derive(Default, Clone)]
struct Status {
    revision: u64,
    position: f32,
    ready: bool,
    error: Option<String>,
}
struct Shared {
    command: Command,
    status: Status,
    quit: bool,
}
pub struct PreviewAudio {
    shared: Arc<Mutex<Shared>>,
    last_head: f32,
    last_tick: Instant,
    revision: u64,
    pub muted: bool,
}
impl Default for PreviewAudio {
    fn default() -> Self {
        Self {
            shared: Arc::new(Mutex::new(Shared {
                command: Command {
                    path: None,
                    playing: false,
                    head: 0.0,
                    duration: 0.0,
                    volume: 1.0,
                    revision: 0,
                },
                status: Status::default(),
                quit: false,
            })),
            last_head: 0.0,
            last_tick: Instant::now(),
            revision: 0,
            muted: false,
        }
    }
}
impl Drop for PreviewAudio {
    fn drop(&mut self) {
        if let Ok(mut s) = self.shared.lock() {
            s.quit = true;
        }
    }
}
impl PreviewAudio {
    pub fn tick(&mut self, path: Option<&str>, playing: bool, head: f32, duration: f32) -> f32 {
        self.tick_with_volume(path, playing, head, duration, 1.0)
    }
    pub fn tick_with_volume(
        &mut self,
        path: Option<&str>,
        playing: bool,
        head: f32,
        duration: f32,
        volume: f32,
    ) -> f32 {
        let volume = volume.clamp(0.0, 1.0);
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;
        let mut shared = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        let desired = if self.muted || volume <= 0.0001 {
            None
        } else {
            path.map(str::to_owned)
        };
        let seek = (head - self.last_head).abs() > 0.0001;
        let changed = shared.command.path != desired
            || shared.command.playing != playing
            || seek
            || shared.command.duration != duration
            || (shared.command.volume - volume).abs() > 0.001;
        if changed {
            self.revision += 1;
            shared.command = Command {
                path: desired.clone(),
                playing,
                head: head.clamp(0.0, duration.max(0.0)),
                duration,
                volume,
                revision: self.revision,
            };
        }
        let position = if !playing || changed {
            head
        } else if desired.is_some() && shared.status.error.is_none() {
            if shared.status.ready && shared.status.revision == self.revision {
                shared.status.position
            } else {
                head
            }
        } else {
            head + elapsed
        };
        self.last_head = position.clamp(0.0, duration.max(0.0));
        self.last_head
    }
    pub fn sync(&mut self, path: Option<&str>, playing: bool, head: f32, duration: f32) {
        let changed = {
            let s = self.shared.lock().unwrap_or_else(|e| e.into_inner());
            let desired = if self.muted {
                None
            } else {
                path.map(str::to_owned)
            };
            s.command.path != desired
                || s.command.playing != playing
                || (head - self.last_head).abs() > 0.0001
                || s.command.duration != duration
        };
        if changed {
            self.tick(path, playing, head, duration);
        }
    }
    pub fn start(&self) -> Result<(), String> {
        let shared = self.shared.clone();
        std::thread::Builder::new()
            .name("preview-audio".into())
            .spawn(move || worker(shared))
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    pub fn error(&self) -> Option<String> {
        self.shared.lock().ok().and_then(|s| s.status.error.clone())
    }
}
struct Samples {
    data: Arc<[f32]>,
    channels: u16,
    rate: u32,
}
fn decode(path: &str) -> Result<Samples, String> {
    let (data, channels, rate) = anim_studio::native_audio::decode_pcm(
        File::open(path).map_err(|e| e.to_string())?,
        None,
        64 * 1024 * 1024,
    )?;
    Ok(Samples {
        data: data.into(),
        channels,
        rate,
    })
}
struct Cursor {
    data: Arc<[f32]>,
    channels: u16,
    rate: u32,
    cursor: usize,
    end: usize,
}
impl Cursor {
    fn new(samples: &Samples, head: f32, duration: f32) -> Self {
        let per_second = samples.channels as f64 * samples.rate as f64;
        let cursor = (head.max(0.0) as f64 * samples.rate as f64).round() as usize
            * samples.channels as usize;
        Self {
            data: samples.data.clone(),
            channels: samples.channels,
            rate: samples.rate,
            cursor,
            end: (duration.max(0.0) as f64 * per_second).ceil() as usize,
        }
    }
}
impl Iterator for Cursor {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.cursor >= self.end {
            return None;
        }
        let value = self.data.get(self.cursor).copied().unwrap_or(0.0);
        self.cursor += 1;
        Some(value)
    }
}
impl Source for Cursor {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        self.channels
    }
    fn sample_rate(&self) -> u32 {
        self.rate
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f64(
            self.end.saturating_sub(self.cursor) as f64 / self.channels as f64 / self.rate as f64,
        ))
    }
}
fn worker(shared: Arc<Mutex<Shared>>) {
    let mut revision = 0;
    let mut loaded: Option<(String, Samples)> = None;
    let mut output = None;
    let mut sink: Option<Sink> = None;
    let mut offset = 0.0;
    loop {
        let command = {
            let state = shared.lock().unwrap_or_else(|e| e.into_inner());
            if state.quit {
                break;
            }
            state.command.clone()
        };
        if command.revision != revision {
            revision = command.revision;
            if let Some(old) = sink.take() {
                old.stop();
            }
            let result = (|| -> Result<(), String> {
                let Some(path) = command.path.as_ref() else {
                    loaded = None;
                    return Ok(());
                };
                if loaded.as_ref().map(|v| &v.0) != Some(path) {
                    loaded = Some((path.clone(), decode(path)?));
                }
                if command.playing {
                    if output.is_none() {
                        output = Some(
                            OutputStream::try_default()
                                .map_err(|e| format!("Perangkat audio: {e}"))?,
                        );
                    }
                    let player =
                        Sink::try_new(&output.as_ref().unwrap().1).map_err(|e| e.to_string())?;
                    player.set_volume(command.volume.clamp(0.0, 1.0));
                    player.append(Cursor::new(
                        &loaded.as_ref().unwrap().1,
                        command.head,
                        command.duration,
                    ));
                    offset = command.head;
                    sink = Some(player);
                }
                Ok(())
            })();
            let mut state = shared.lock().unwrap_or_else(|e| e.into_inner());
            state.status = Status {
                revision,
                position: command.head,
                ready: result.is_ok(),
                error: result.err(),
            };
        }
        if let Some(player) = &sink {
            let mut state = shared.lock().unwrap_or_else(|e| e.into_inner());
            state.status.position = (offset + player.get_pos().as_secs_f32()).min(command.duration);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cursor_seek_and_silence_padding() {
        let s = Samples {
            data: vec![0.1, 0.2, 0.3, 0.4].into(),
            channels: 2,
            rate: 2,
        };
        let c = Cursor::new(&s, 0.5, 2.0).collect::<Vec<_>>();
        assert_eq!(c, vec![0.3, 0.4, 0.0, 0.0, 0.0, 0.0]);
        assert!(Cursor::new(&s, 2.0, 2.0).next().is_none());
    }
    #[test]
    fn transport_pause_seek_and_audio_wait() {
        let mut p = PreviewAudio::default();
        assert_eq!(p.tick(Some("dub.wav"), true, 1.0, 5.0), 1.0);
        assert_eq!(p.tick(Some("dub.wav"), true, 1.0, 5.0), 1.0);
        {
            let mut s = p.shared.lock().unwrap();
            s.status = Status {
                revision: p.revision,
                position: 1.5,
                ready: true,
                error: None,
            };
        }
        assert_eq!(p.tick(Some("dub.wav"), true, 1.0, 5.0), 1.5);
        assert_eq!(p.tick(Some("dub.wav"), false, 1.5, 5.0), 1.5);
        assert_eq!(p.tick(Some("dub.wav"), true, 3.0, 5.0), 3.0);
        assert_eq!(p.shared.lock().unwrap().command.head, 3.0);
    }
    #[test]
    #[ignore = "requires configured audio output; use ALSA null for automated device test"]
    fn worker_play_pause_seek() {
        let path = std::env::temp_dir().join(format!("preview-worker-{}.wav", std::process::id()));
        let status = std::process::Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=2",
                "-ar",
                "24000",
                "-ac",
                "1",
            ])
            .arg(&path)
            .status()
            .unwrap();
        assert!(status.success());
        let mut p = PreviewAudio::default();
        p.start().unwrap();
        let path = path.to_str().unwrap();
        let mut head = p.tick(Some(path), true, 0.0, 2.0);
        for _ in 0..40 {
            std::thread::sleep(Duration::from_millis(20));
            head = p.tick(Some(path), true, head, 2.0);
            if head > 0.15 {
                break;
            }
        }
        assert!(p.error().is_none(), "{:?}", p.error());
        assert!(head > 0.1, "audio clock did not advance: {head}");
        p.tick(Some(path), false, head, 2.0);
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(p.tick(Some(path), false, head, 2.0), head);
        head = p.tick(Some(path), true, 1.0, 2.0);
        for _ in 0..30 {
            std::thread::sleep(Duration::from_millis(20));
            head = p.tick(Some(path), true, head, 2.0);
            if head > 1.1 {
                break;
            }
        }
        assert!(head > 1.1);
        assert!(head < 1.9);
        p.tick(None, false, 0.0, 2.0);
        drop(p);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn decode_generated_wav() {
        let path = std::env::temp_dir().join(format!("preview-audio-{}.wav", std::process::id()));
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&40u32.to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&24000u32.to_le_bytes());
        bytes.extend_from_slice(&48000u32.to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&4u32.to_le_bytes());
        bytes.extend_from_slice(&1000i16.to_le_bytes());
        bytes.extend_from_slice(&(-1000i16).to_le_bytes());
        std::fs::write(&path, bytes).unwrap();
        let s = decode(path.to_str().unwrap()).unwrap();
        assert_eq!(s.rate, 24000);
        assert_eq!(s.data.len(), 2);
        std::fs::remove_file(path).unwrap();
    }
}
