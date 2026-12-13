use crate::{
    lipsync,
    project::{Envelope, Project},
};
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{channel, Receiver, Sender},
        Arc,
    },
    time::Duration,
};
const RATE: u32 = 24000;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub voice: String,
    pub rate: i32,
    pub pitch: i32,
    pub volume: i32,
    pub fit_scene: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            voice: "id-ID-ArdiNeural".into(),
            rate: 0,
            pitch: 0,
            volume: 0,
            fit_scene: true,
        }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        if self.voice.is_empty()
            || self.voice.len() > 120
            || !self.voice.ends_with("Neural")
            || !self
                .voice
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || !(-50..=100).contains(&self.rate)
            || !(-100..=100).contains(&self.pitch)
            || !(-100..=100).contains(&self.volume)
        {
            Err("Suara Edge TTS / rate (-50..100%) / pitch (-100..100Hz) / volume (-100..100%) tidak valid".into())
        } else {
            Ok(())
        }
    }
}
#[derive(Clone, Default)]
pub struct Runner;
impl Runner {
    pub fn discover() -> Result<Self, String> {
        Ok(Self)
    }
    pub fn voices(&self) -> Result<Vec<crate::dub_voices::Voice>, String> {
        self.runtime()?.block_on(async {
            let voices = tokio::time::timeout(
                Duration::from_secs(45),
                msedge_tts::voice::tokio_runtime::get_voices_list_async(),
            )
            .await
            .map_err(|_| "Katalog suara timeout".to_string())?
            .map_err(|e| e.to_string())?;
            let mut result = Vec::new();
            for voice in voices {
                if let (Some(name), Some(locale), Some(gender)) =
                    (voice.short_name, voice.locale, voice.gender)
                {
                    result.push(crate::dub_voices::Voice {
                        name,
                        locale,
                        gender,
                    });
                }
            }
            result.sort_by(|a, b| a.name.cmp(&b.name));
            result.dedup_by(|a, b| a.name == b.name);
            if result.is_empty() {
                return Err("Katalog suara kosong".into());
            }
            Ok(result)
        })
    }
    fn runtime(&self) -> Result<tokio::runtime::Runtime, String> {
        let _ = rustls::crypto::ring::default_provider().install_default();
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())
    }
    pub fn synthesize(
        &self,
        text: &str,
        settings: &Settings,
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>, String> {
        settings.validate()?;
        if text.len() > 16000 || text.trim().is_empty() {
            return Err("Panjang teks TTS tidak valid".into());
        }
        let text = text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        let config = msedge_tts::tts::SpeechConfig {
            voice_name: settings.voice.clone(),
            audio_format: "audio-24khz-48kbitrate-mono-mp3".into(),
            pitch: settings.pitch,
            rate: settings.rate,
            volume: settings.volume,
        };
        self.runtime()?.block_on(async{
   let request=async{let mut client=msedge_tts::tts::client::tokio_runtime::connect_async().await.map_err(|e|e.to_string())?;let out=client.synthesize(&text,&config).await.map_err(|e|e.to_string())?;if out.audio_bytes.is_empty()||out.audio_bytes.len()>32*1024*1024{return Err("Respons audio TTS kosong/terlalu besar".into());}Ok(out.audio_bytes)};
   tokio::pin!(request);let deadline=tokio::time::Instant::now()+Duration::from_secs(120);
   loop{if cancel.load(Ordering::Relaxed){return Err("Dub dibatalkan".into());}if tokio::time::Instant::now()>=deadline{return Err("Edge TTS timeout".into());}tokio::select!{out=&mut request=>return out,_=tokio::time::sleep(Duration::from_millis(50))=>{}}}
  })
    }
}
struct Folder {
    path: PathBuf,
    keep: bool,
}
impl Drop for Folder {
    fn drop(&mut self) {
        if !self.keep {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}
fn folder(root: &Path) -> Result<Folder, String> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    for _ in 0..100 {
        let path = root.join(format!(
            "dub-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        match std::fs::create_dir(&path) {
            Ok(()) => return Ok(Folder { path, keep: false }),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("Folder dub unik tidak tersedia".into())
}
pub fn cache_root() -> PathBuf {
    crate::ai_settings::path()
        .parent()
        .unwrap_or(Path::new("."))
        .join("dub-audio")
}
#[derive(Clone, Debug)]
pub struct Clip {
    pub scene: usize,
    pub line: usize,
    pub start: f32,
    pub end: f32,
    pub text: String,
}
pub fn clips(p: &Project) -> Result<Vec<Clip>, String> {
    p.validate()?;
    p.dub.validate()?;
    if p.duration > 3600.0 {
        return Err("Auto dub maksimal 3600 detik per proyek".into());
    }
    let mut clips = Vec::new();
    let mut total = 0;
    for (i, scene) in p.script.scenes.iter().enumerate() {
        let Some(line) = scene.line else { continue };
        let l = p
            .script
            .lines
            .get(line)
            .ok_or("Indeks naskah scene tidak valid")?;
        let text = l.speech().trim();
        if text.is_empty() {
            continue;
        }
        total += text.len();
        if text.len() > 16000 || total > 120000 || clips.len() >= 240 {
            return Err("Dub maksimal 240 scene / 120000 byte, 16000 byte per scene".into());
        }
        if !scene.t0.is_finite()
            || !scene.t1.is_finite()
            || scene.t0 < 0.0
            || scene.t1 <= scene.t0
            || scene.t1 > p.duration + 0.001
        {
            return Err("Durasi scene dub harus di dalam durasi proyek".into());
        }
        clips.push(Clip {
            scene: i,
            line,
            start: scene.t0,
            end: scene.t1,
            text: text.into(),
        });
    }
    clips.sort_by(|a, b| a.start.total_cmp(&b.start));
    if clips.is_empty() {
        return Err(
            "Tambahkan baris naskah dan scene yang merujuk baris tersebut sebelum membuat dub"
                .into(),
        );
    }
    if clips.windows(2).any(|w| w[0].end > w[1].start + 0.001) {
        return Err(
            "Scene bersuara saling tumpang tindih; rapikan waktu scene sebelum auto dub".into(),
        );
    }
    Ok(clips)
}
pub fn atempo(mut ratio: f64) -> Result<String, String> {
    if !ratio.is_finite() || ratio <= 0.0 || ratio > 32.0 {
        return Err(
            "Teks terlalu panjang untuk slot scene; perpanjang scene atau ringkas narasi".into(),
        );
    }
    let mut filters = Vec::new();
    while ratio > 2.0 {
        filters.push("atempo=2.0".to_string());
        ratio /= 2.0;
    }
    filters.push(format!("atempo={ratio:.8}"));
    Ok(filters.join(","))
}
#[derive(Debug)]
pub struct Output {
    pub audio: PathBuf,
    pub envelope: Envelope,
    pub line_durations: Vec<(usize, f32)>,
    pub scenes: usize,
}
impl Output {
    pub fn discard(self) {
        if let Some(dir) = self.audio.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
fn header(file: &mut std::fs::File, samples: u32) -> Result<(), String> {
    let bytes = samples.checked_mul(2).ok_or("Audio terlalu panjang")?;
    let mut h = Vec::new();
    h.extend_from_slice(b"RIFF");
    h.extend_from_slice(&(36 + bytes).to_le_bytes());
    h.extend_from_slice(b"WAVEfmt ");
    h.extend_from_slice(&16u32.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes());
    h.extend_from_slice(&RATE.to_le_bytes());
    h.extend_from_slice(&(RATE * 2).to_le_bytes());
    h.extend_from_slice(&2u16.to_le_bytes());
    h.extend_from_slice(&16u16.to_le_bytes());
    h.extend_from_slice(b"data");
    h.extend_from_slice(&bytes.to_le_bytes());
    file.seek(SeekFrom::Start(0))
        .and_then(|_| file.write_all(&h))
        .map_err(|e| e.to_string())
}
pub fn generate(
    p: &Project,
    runner: &Runner,
    root: &Path,
    cancel: &AtomicBool,
    progress: impl Fn(usize, usize, &str),
) -> Result<Output, String> {
    let plan = clips(p)?;
    let mut work = folder(root)?;
    let audio = work.path.join("dub.wav");
    let samples = (p.duration as f64 * RATE as f64).ceil() as u32;
    let mut wav = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .read(true)
        .open(&audio)
        .map_err(|e| e.to_string())?;
    wav.set_len(44 + samples as u64 * 2)
        .map_err(|e| e.to_string())?;
    header(&mut wav, samples)?;
    let mut durations = Vec::new();
    for (index, clip) in plan.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Dub dibatalkan".into());
        }
        progress(index, plan.len(), "Membuat suara Edge TTS");
        let mp3 = runner.synthesize(&clip.text, &p.dub, cancel)?;
        let decoded = crate::native_audio::decode(std::io::Cursor::new(mp3), Some(cancel))?;
        let measured = decoded.len() as f32 / RATE as f32;
        let slot = (clip.end - clip.start) as f64;
        let ratio = (measured as f64 / slot).max(1.0);
        if ratio > 3.0 {
            return Err(format!("Scene #{}: narasi {measured:.2}s terlalu panjang untuk slot {slot:.2}s (maks percepatan otomatis 3x); perpanjang scene",clip.scene));
        }
        if !p.dub.fit_scene && ratio > 1.0 {
            return Err(format!("Scene #{}: suara {measured:.2}s melebihi slot {slot:.2}s; aktifkan Sesuaikan ke scene atau perpanjang scene",clip.scene));
        }
        progress(index, plan.len(), "Menyesuaikan timing & lipsync");
        let adjusted = crate::native_audio::fit(&decoded, ratio, cancel)?;
        let bytes: Vec<u8> = adjusted
            .iter()
            .flat_map(|v| ((v.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes())
            .collect();
        let mut data = std::io::Cursor::new(bytes);
        let offset = (clip.start as f64 * RATE as f64).round() as u64;
        let length = ((clip.end as f64 * RATE as f64).round() as u64)
            .saturating_sub(offset)
            .min(samples as u64 - offset)
            * 2;
        wav.seek(SeekFrom::Start(44 + offset * 2))
            .map_err(|e| e.to_string())?;
        std::io::copy(&mut Read::by_ref(&mut data).take(length), &mut wav)
            .map_err(|e| e.to_string())?;
        durations.push((clip.line, (measured as f64 / ratio) as f32));
        progress(index + 1, plan.len(), "Scene selesai");
    }
    wav.sync_all().map_err(|e| e.to_string())?;
    drop(wav);
    if cancel.load(Ordering::Relaxed) {
        return Err("Dub dibatalkan".into());
    }
    let decoded = lipsync::read_wav(&audio.to_string_lossy())?;
    let envelope = decoded.to_envelope(p.fps, p.duration);
    for name in ["utterance.txt", "utterance.mp3", "utterance.pcm"] {
        let _ = std::fs::remove_file(work.path.join(name));
    }
    work.keep = true;
    Ok(Output {
        audio,
        envelope,
        line_durations: durations,
        scenes: plan.len(),
    })
}
pub enum Event {
    Progress(usize, usize, String),
    Done(Output),
    Failed(String),
    Cancelled,
}
pub struct Job {
    rx: Receiver<Event>,
    cancel: Arc<AtomicBool>,
}
impl Job {
    pub fn poll(&self) -> Option<Event> {
        self.rx.try_recv().ok()
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel();
    }
}
pub fn start(p: Project) -> Result<Job, String> {
    let (tx, rx): (Sender<Event>, Receiver<Event>) = channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    std::thread::Builder::new()
        .name("edge-auto-dub".into())
        .spawn(move || {
            let result = Runner::discover().and_then(|r| {
                generate(&p, &r, &cache_root(), &flag, |done, total, label| {
                    let _ = tx.send(Event::Progress(done, total, label.into()));
                })
            });
            let event = match result {
                Ok(output) => Event::Done(output),
                Err(_) if flag.load(Ordering::Relaxed) => Event::Cancelled,
                Err(e) => Event::Failed(e),
            };
            if let Err(e) = tx.send(event) {
                if let Event::Done(out) = e.0 {
                    out.discard();
                }
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(Job { rx, cancel })
}
