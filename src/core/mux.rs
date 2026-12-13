use std::{
    fs::File,
    io::{BufReader, BufWriter, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
struct TempOutput(std::path::PathBuf);
impl TempOutput {
    fn new(out: &str) -> Result<Self, String> {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let parent = Path::new(out)
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        for _ in 0..100 {
            let path = parent.join(format!(
                ".native-mux-{}-{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        Err("Folder mux tidak tersedia".into())
    }
}
impl Drop for TempOutput {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
pub struct MuxReport {
    pub ok: bool,
    pub log: String,
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub fn duration_of(path: &str, _stream: Option<&str>) -> Option<f32> {
    let f = File::open(path).ok()?;
    let size = f.metadata().ok()?.len();
    mp4::Mp4Reader::read_header(BufReader::new(f), size)
        .ok()
        .map(|r| r.duration().as_secs_f32())
        .or_else(|| {
            crate::native_audio::file(path, None)
                .ok()
                .map(|p| p.len() as f32 / 24000.0)
        })
}
pub fn mux(video: &str, audio: &str, out: &str) -> MuxReport {
    mux_cancellable(video, audio, out, None)
}
pub fn mux_cancellable(
    video: &str,
    audio: &str,
    out: &str,
    cancel: Option<&AtomicBool>,
) -> MuxReport {
    let result = (|| -> Result<(), String> {
        if Path::new(video) == Path::new(out) || Path::new(audio) == Path::new(out) {
            return Err("Tujuan ekspor harus berbeda dari input".into());
        }
        let workspace = TempOutput::new(out)?;
        let check = || {
            if cancel.is_some_and(|f| f.load(Ordering::Relaxed)) {
                Err("Ekspor dibatalkan".to_string())
            } else {
                Ok(())
            }
        };
        check()?;
        let source = File::open(video).map_err(err)?;
        let size = source.metadata().map_err(err)?.len();
        let mut reader = mp4::Mp4Reader::read_header(BufReader::new(source), size).map_err(err)?;
        let (&id, track) = reader
            .tracks()
            .iter()
            .find(|(_, t)| t.track_type().ok() == Some(mp4::TrackType::Video))
            .ok_or("Track video tidak ada")?;
        let mut video_cfg = mp4::TrackConfig::from(mp4::AvcConfig {
            width: track.width(),
            height: track.height(),
            seq_param_set: track.sequence_parameter_set().map_err(err)?.to_vec(),
            pic_param_set: track.picture_parameter_set().map_err(err)?.to_vec(),
        });
        video_cfg.timescale = track.timescale();
        let frames = track.sample_count();
        let duration = track.duration().as_secs_f64();
        let mut pcm =
            crate::native_audio::decode_format(File::open(audio).map_err(err)?, 2, 48000, cancel)?;
        check()?;
        crate::native_audio::normalise_format(&mut pcm, 2, 48000)?;
        let count = (duration * 48000.0).round() as usize;
        if count > 48000 * 3600 {
            return Err("Ekspor audio maksimal satu jam".into());
        }
        pcm.resize(count * 2, 0.0);
        let mut writer = mp4::Mp4Writer::write_start(
            BufWriter::new(File::create(&workspace.0.join("final.mp4")).map_err(err)?),
            &crate::native_video::config(),
        )
        .map_err(err)?;
        writer.add_track(&video_cfg).map_err(err)?;
        let mut cfg = mp4::TrackConfig::from(mp4::AacConfig {
            bitrate: 192000,
            profile: mp4::AudioObjectType::AacLowComplexity,
            freq_index: mp4::SampleFreqIndex::Freq48000,
            chan_conf: mp4::ChannelConfig::Stereo,
        });
        cfg.timescale = 48000;
        writer.add_track(&cfg).map_err(err)?;
        for n in 1..=frames {
            check()?;
            let sample = reader
                .read_sample(id, n)
                .map_err(err)?
                .ok_or("Frame MP4 hilang")?;
            writer.write_sample(1, &sample).map_err(err)?;
        }
        use fdk_aac::enc::*;
        let encoder = Encoder::new(EncoderParams {
            bit_rate: BitRate::Cbr(192000),
            sample_rate: 48000,
            transport: Transport::Raw,
            channels: ChannelMode::Stereo,
            audio_object_type: AudioObjectType::Mpeg4LowComplexity,
        })
        .map_err(err)?;
        let info = encoder.info().map_err(err)?;
        let frame_len = info.frameLength as usize;
        let delay = info.nDelay as usize;
        let mut input = vec![0i16; frame_len * 2];
        let mut output = vec![0u8; 8192];
        let target = (count + frame_len - 1) / frame_len;
        let mut produced = 0usize;
        let mut consumed = 0usize;
        let mut dropped = 0usize;
        for _ in 0..target + delay / frame_len + 16 {
            check()?;
            for (i, s) in input.iter_mut().enumerate() {
                *s = (pcm
                    .get(consumed + i)
                    .copied()
                    .unwrap_or(0.0)
                    .clamp(-1.0, 1.0)
                    * 32767.0)
                    .round() as i16;
            }
            let encoded = encoder.encode(&input, &mut output).map_err(err)?;
            if encoded.input_consumed == 0 && encoded.output_size == 0 {
                return Err("Encoder AAC tidak maju".into());
            }
            consumed += encoded.input_consumed;
            if encoded.output_size > 0 {
                if dropped < delay / frame_len {
                    dropped += 1;
                    continue;
                }
                let start = produced * frame_len;
                let length = frame_len.min(count.saturating_sub(start));
                if length == 0 {
                    break;
                }
                writer
                    .write_sample(
                        2,
                        &mp4::Mp4Sample {
                            start_time: start as u64,
                            duration: length as u32,
                            rendering_offset: 0,
                            is_sync: true,
                            bytes: output[..encoded.output_size].to_vec().into(),
                        },
                    )
                    .map_err(err)?;
                produced += 1;
                if produced == target {
                    break;
                }
            }
        }
        if produced != target {
            return Err("Encoder AAC belum menyelesaikan audio".into());
        }
        check()?;
        writer.write_end().map_err(err)?;
        let mut file = writer.into_writer();
        file.flush().map_err(err)?;
        file.get_ref().sync_all().map_err(err)?;
        drop(file);
        check()?;
        crate::worker::replace_output(&workspace.0.join("final.mp4"), Path::new(out))?;
        Ok(())
    })();
    match result {
        Ok(()) => MuxReport {
            ok: true,
            log: format!("MP4 H.264 + AAC selesai: {out}"),
        },
        Err(e) => MuxReport { ok: false, log: e },
    }
}
pub fn measure_lufs(path: &str) -> Option<(f32, f32, f32)> {
    let pcm = crate::native_audio::file(path, None).ok()?;
    let mut m = ebur128::EbuR128::new(
        1,
        24000,
        ebur128::Mode::I | ebur128::Mode::LRA | ebur128::Mode::TRUE_PEAK,
    )
    .ok()?;
    m.add_frames_f32(&pcm).ok()?;
    Some((
        m.loudness_global().ok()? as f32,
        m.loudness_range().unwrap_or(0.0) as f32,
        (20.0 * m.true_peak(0).ok()?.max(1e-12).log10()) as f32,
    ))
}
