use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use crate::project::Envelope;
pub struct Wav {
    pub rate: u32,
    pub channels: u16,
    pub samples: Vec<f32>,
}
pub fn read_wav(path: &str) -> Result<Wav, String> {
    let f = File::open(path).map_err(|e| format!("open {path}: {e}"))?;
    let mut r = BufReader::new(f);
    let mut hdr = [0u8; 12];
    r.read_exact(&mut hdr).map_err(|e| format!("header: {e}"))?;
    if &hdr[0..4] != b"RIFF" || &hdr[8..12] != b"WAVE" {
        return Err("bukan file WAV (RIFF/WAVE tidak ditemukan)".into());
    }
    let mut rate = 0u32;
    let mut channels = 0u16;
    let mut bits = 0u16;
    let mut data: Vec<u8> = Vec::new();
    loop {
        let mut ch = [0u8; 8];
        if r.read_exact(&mut ch).is_err() {
            break;
        }
        let id = &ch[0..4];
        let size = u32::from_le_bytes([ch[4], ch[5], ch[6], ch[7]]) as usize;
        if id == b"fmt " {
            let mut fmt = vec![0u8; size];
            r.read_exact(&mut fmt).map_err(|e| format!("fmt: {e}"))?;
            channels = u16::from_le_bytes([fmt[2], fmt[3]]);
            rate = u32::from_le_bytes([fmt[4], fmt[5], fmt[6], fmt[7]]);
            bits = u16::from_le_bytes([fmt[14], fmt[15]]);
        } else if id == b"data" {
            let mut buf = vec![0u8; size];
            r.read_exact(&mut buf).map_err(|e| format!("data: {e}"))?;
            data = buf;
            break;
        } else {
            r.seek(SeekFrom::Current(size as i64 + (size & 1) as i64))
                .map_err(|e| format!("skip: {e}"))?;
        }
    }
    if data.is_empty() {
        return Err("chunk data kosong".into());
    }
    let samples = match bits {
        16 => data
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
            .collect(),
        24 => data
            .chunks_exact(3)
            .map(|c| {
                let v = ((c[2] as i32) << 16) | ((c[1] as i32) << 8) | c[0] as i32;
                let v = if v & 0x80_00_00 != 0 {
                    v | !0xFF_FFFF
                } else {
                    v
                };
                v as f32 / 8_388_608.0
            })
            .collect(),
        32 => data
            .chunks_exact(4)
            .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f32 / 2_147_483_648.0)
            .collect(),
        b => return Err(format!("bit depth {b} tidak didukung (pakai 16/24/32)")),
    };
    Ok(Wav {
        rate,
        channels,
        samples,
    })
}
impl Wav {
    pub fn mono(&self) -> Vec<f32> {
        if self.channels <= 1 {
            return self.samples.clone();
        }
        let ch = self.channels as usize;
        self.samples
            .chunks(ch)
            .map(|c| c.iter().sum::<f32>() / ch as f32)
            .collect()
    }
    pub fn to_envelope(&self, fps: f32, duration: f32) -> Envelope {
        let mono = self.mono();
        let hop = (self.rate as f32 / fps).max(1.0) as usize;
        let frames = (duration * fps).ceil() as usize;
        let mut db = Vec::with_capacity(frames);
        for i in 0..frames {
            let a = i * hop;
            let b = ((i + 1) * hop).min(mono.len());
            if a >= mono.len() {
                db.push(-90.0);
                continue;
            }
            let rms = (mono[a..b].iter().map(|v| v * v).sum::<f32>() / (b - a) as f32).sqrt();
            db.push(20.0 * rms.max(1e-9).log10());
        }
        let mut speech: Vec<f32> = db.iter().copied().filter(|v| *v > -40.0).collect();
        speech.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let (lo, hi) = if speech.is_empty() {
            (-40.0, -12.0)
        } else {
            let p = |q: f32| speech[((speech.len() - 1) as f32 * q) as usize];
            (p(0.12), p(0.96))
        };
        let mut jaw = Vec::with_capacity(frames);
        for v in &db {
            let mut n = ((v - lo) / (hi - lo).max(1e-6)).clamp(0.0, 1.0);
            n = n.powf(1.25);
            if *v < lo - 4.0 {
                n *= 0.15;
            }
            jaw.push(n.min(0.95));
        }
        let mut wide = Vec::with_capacity(frames);
        let mut round = Vec::with_capacity(frames);
        for i in 0..frames {
            let a = i * hop;
            let b = ((i + 1) * hop).min(mono.len());
            let zc = if b > a + 1 {
                let mut n = 0usize;
                for k in a + 1..b {
                    if (mono[k] >= 0.0) != (mono[k - 1] >= 0.0) {
                        n += 1;
                    }
                }
                n as f32 / (b - a) as f32
            } else {
                0.2
            };
            let c = ((zc - 0.04) / 0.26).clamp(0.0, 1.0);
            wide.push(0.32 + c * 0.58);
            round.push((1.0 - c) * 0.85);
        }
        Envelope {
            fps,
            jaw,
            wide,
            round,
        }
    }
}
