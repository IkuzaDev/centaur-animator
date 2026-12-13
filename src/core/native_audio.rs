use std::{
    io::{Read, Seek},
    sync::atomic::{AtomicBool, Ordering},
};
pub fn decode<R: Read + Seek + Send + Sync + 'static>(
    reader: R,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<f32>, String> {
    decode_format(reader, 1, 24000, cancel)
}
pub fn decode_format<R: Read + Seek + Send + Sync + 'static>(
    reader: R,
    channels: u16,
    rate: u32,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<f32>, String> {
    let (pcm, source_channels, source_rate) = decode_pcm(reader, cancel, 64 * 1024 * 1024)?;
    let source = rodio::buffer::SamplesBuffer::new(source_channels, source_rate, pcm);
    let stream = rodio::source::UniformSourceIterator::<_, f32>::new(source, channels, rate);
    let mut samples = Vec::new();
    for value in stream {
        if samples.len() % 24000 == 0 {
            if cancel.is_some_and(|f| f.load(Ordering::Relaxed)) {
                return Err("Audio dibatalkan".into());
            }
            if samples.len() >= rate as usize * channels as usize * 3600 {
                return Err("Audio maksimal satu jam".into());
            }
        }
        samples.push(value);
    }
    if samples.is_empty() {
        return Err("Audio kosong".into());
    }
    Ok(samples)
}
struct SizedSource<R> {
    reader: R,
    length: u64,
}
impl<R: Read> Read for SizedSource<R> {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        self.reader.read(b)
    }
}
impl<R: Seek> Seek for SizedSource<R> {
    fn seek(&mut self, p: std::io::SeekFrom) -> std::io::Result<u64> {
        self.reader.seek(p)
    }
}
impl<R: Read + Seek + Send + Sync> symphonia::core::io::MediaSource for SizedSource<R> {
    fn is_seekable(&self) -> bool {
        true
    }
    fn byte_len(&self) -> Option<u64> {
        Some(self.length)
    }
}
pub fn decode_pcm<R: Read + Seek + Send + Sync + 'static>(
    mut reader: R,
    cancel: Option<&AtomicBool>,
    limit: usize,
) -> Result<(Vec<f32>, u16, u32), String> {
    use symphonia::core::{
        audio::SampleBuffer, codecs::DecoderOptions, errors::Error, formats::FormatOptions,
        io::MediaSourceStream, meta::MetadataOptions, probe::Hint,
    };
    let check = || {
        if cancel.is_some_and(|f| f.load(Ordering::Relaxed)) {
            Err("Audio dibatalkan".to_string())
        } else {
            Ok(())
        }
    };
    check()?;
    let length = reader
        .seek(std::io::SeekFrom::End(0))
        .map_err(|e| e.to_string())?;
    reader
        .seek(std::io::SeekFrom::Start(0))
        .map_err(|e| e.to_string())?;
    let source =
        MediaSourceStream::new(Box::new(SizedSource { reader, length }), Default::default());
    let mut format = symphonia::default::get_probe()
        .format(
            &Hint::new(),
            source,
            &FormatOptions {
                enable_gapless: true,
                ..Default::default()
            },
            &MetadataOptions::default(),
        )
        .map_err(|e| e.to_string())?
        .format;
    let (id, mut decoder) = format
        .tracks()
        .iter()
        .find_map(|t| {
            symphonia::default::get_codecs()
                .make(&t.codec_params, &DecoderOptions::default())
                .ok()
                .map(|d| (t.id, d))
        })
        .ok_or("Tidak ada track audio yang didukung")?;
    let mut pcm = Vec::new();
    let mut spec = None;
    loop {
        check()?;
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(e.to_string()),
        };
        if packet.track_id() != id {
            continue;
        }
        let decoded = decoder.decode(&packet).map_err(|e| e.to_string())?;
        let current = *decoded.spec();
        if let Some(old) = spec {
            if old != current {
                return Err("Format audio berubah di tengah stream".into());
            }
        } else {
            spec = Some(current);
        }
        let count = decoded
            .frames()
            .checked_mul(current.channels.count())
            .ok_or("Ukuran PCM tidak valid")?;
        if count > limit.saturating_sub(pcm.len()) {
            return Err("Audio melebihi batas PCM 256 MiB".into());
        }
        let mut buffer = SampleBuffer::<f32>::new(decoded.capacity() as u64, current);
        buffer.copy_interleaved_ref(decoded);
        pcm.extend_from_slice(buffer.samples());
    }
    let spec = spec.ok_or("Audio kosong")?;
    if pcm.is_empty() {
        return Err("Audio kosong".into());
    }
    Ok((pcm, spec.channels.count() as u16, spec.rate))
}
pub fn file(path: &str, cancel: Option<&AtomicBool>) -> Result<Vec<f32>, String> {
    decode(
        std::fs::File::open(path).map_err(|e| e.to_string())?,
        cancel,
    )
}
pub fn fit(input: &[f32], ratio: f64, cancel: &AtomicBool) -> Result<Vec<f32>, String> {
    if !ratio.is_finite() || !(1.0..=3.0).contains(&ratio) {
        return Err("Percepatan suara harus 1..3".into());
    }
    if ratio <= 1.0001 {
        return Ok(input.to_vec());
    }
    let length = (input.len() as f64 / ratio).round() as usize;
    let window = 720usize;
    let hop = 360usize;
    let search = 240usize;
    let mut out = vec![0.0; length + window];
    let mut weights = vec![0.0; length + window];
    let mut previous = 0usize;
    for pos in (0..length).step_by(hop) {
        if cancel.load(Ordering::Relaxed) {
            return Err("Dub dibatalkan".into());
        }
        let expected = (pos as f64 * ratio).round() as usize;
        let upper = input.len().saturating_sub(window);
        let base = expected.min(upper);
        let mut best = base;
        if pos > 0 && input.len() > window {
            let low = base.saturating_sub(search).max(previous + 1).min(upper);
            let high = (base + search).min(upper);
            let mut score = f64::NEG_INFINITY;
            for candidate in (low..=high).step_by(4) {
                let mut dot = 0.0f64;
                let mut energy = 1e-10f64;
                for j in (0..hop).step_by(4) {
                    let old = if weights[pos + j] > 0.0 {
                        out[pos + j] / weights[pos + j]
                    } else {
                        0.0
                    };
                    let v = input[candidate + j];
                    dot += old as f64 * v as f64;
                    energy += v as f64 * v as f64;
                }
                let v = dot / energy.sqrt();
                if v > score {
                    score = v;
                    best = candidate;
                }
            }
        }
        for j in 0..window.min(input.len().saturating_sub(best)) {
            let w = (std::f32::consts::PI * (j as f32 + 0.5) / window as f32)
                .sin()
                .powi(2);
            out[pos + j] += input[best + j] * w;
            weights[pos + j] += w;
        }
        previous = best;
    }
    out.truncate(length);
    for (i, v) in out.iter_mut().enumerate() {
        if weights[i] > 1e-8 {
            *v /= weights[i];
        }
    }
    Ok(out)
}
pub fn normalise(samples: &mut [f32]) -> Result<(), String> {
    normalise_format(samples, 1, 24000)
}
pub fn normalise_format(samples: &mut [f32], channels: u32, rate: u32) -> Result<(), String> {
    let mut meter =
        ebur128::EbuR128::new(channels, rate, ebur128::Mode::I | ebur128::Mode::TRUE_PEAK)
            .map_err(|e| e.to_string())?;
    meter.add_frames_f32(samples).map_err(|e| e.to_string())?;
    let loud = meter.loudness_global().unwrap_or(f64::NEG_INFINITY);
    let peak = (0..channels)
        .filter_map(|c| meter.true_peak(c).ok())
        .fold(0.0f64, f64::max);
    let gain = if loud.is_finite() {
        10f64.powf((-14.0 - loud) / 20.0)
    } else {
        1.0
    };
    let gain = if peak > 0.0 {
        gain.min(10f64.powf(-1.6 / 20.0) / peak)
    } else {
        gain
    };
    for v in samples {
        *v = (*v as f64 * gain).clamp(-1.0, 1.0) as f32;
    }
    Ok(())
}
