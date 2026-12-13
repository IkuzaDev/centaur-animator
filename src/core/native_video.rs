use crate::export::Canvas;
use openh264::{
    encoder::{EncoderConfig, FrameRate},
    formats::{RgbaSliceU8, YUVBuffer},
};
use std::{
    fs::File,
    io::BufWriter,
    sync::atomic::{AtomicBool, Ordering},
};
pub struct Encoder {
    codec: openh264::encoder::Encoder,
    yuv: YUVBuffer,
    writer: mp4::Mp4Writer<BufWriter<File>>,
    size: (u32, u32),
    fps: f64,
    frame: u64,
    track: bool,
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub fn config() -> mp4::Mp4Config {
    mp4::Mp4Config {
        major_brand: "isom".parse().unwrap(),
        minor_version: 512,
        compatible_brands: vec![
            "isom".parse().unwrap(),
            "avc1".parse().unwrap(),
            "mp42".parse().unwrap(),
        ],
        timescale: 90000,
    }
}
impl Encoder {
    pub fn new(out: &str, w: u32, h: u32, fps: f32) -> Result<Self, String> {
        if w < 2
            || h < 2
            || w % 2 != 0
            || h % 2 != 0
            || w > 4096
            || h > 4096
            || !fps.is_finite()
            || fps <= 0.0
            || fps > 240.0
        {
            return Err("MP4 membutuhkan ukuran genap 2..4096 dan FPS 0..240".into());
        }
        let cfg = EncoderConfig::new()
            .skip_frames(false)
            .max_frame_rate(FrameRate::from_hz(fps))
            .num_threads(2);
        let codec =
            openh264::encoder::Encoder::with_api_config(openh264::OpenH264API::from_source(), cfg)
                .map_err(err)?;
        let writer =
            mp4::Mp4Writer::write_start(BufWriter::new(File::create(out).map_err(err)?), &config())
                .map_err(err)?;
        Ok(Self {
            codec,
            yuv: YUVBuffer::new(w as usize, h as usize),
            writer,
            size: (w, h),
            fps: fps as f64,
            frame: 0,
            track: false,
        })
    }
    pub fn write(&mut self, c: &Canvas) -> Result<(), String> {
        if (c.w, c.h) != self.size || c.px.len() != c.w as usize * c.h as usize * 4 {
            return Err("Ukuran frame berubah saat ekspor".into());
        }
        self.yuv
            .read_rgba8(RgbaSliceU8::new(&c.px, (c.w as usize, c.h as usize)));
        let bits = self.codec.encode(&self.yuv).map_err(err)?.to_vec();
        let nals: Vec<&[u8]> = openh264::nal_units(&bits).collect();
        let strip = |n: &[u8]| {
            let off = if n.starts_with(&[0, 0, 0, 1]) {
                4
            } else if n.starts_with(&[0, 0, 1]) {
                3
            } else {
                0
            };
            off
        };
        if !self.track {
            let find = |kind| -> Result<Vec<u8>, String> {
                nals.iter()
                    .find_map(|n| {
                        let n = &n[strip(n)..];
                        (n.first().map(|b| b & 31) == Some(kind)).then(|| n.to_vec())
                    })
                    .ok_or_else(|| "Encoder tidak menghasilkan SPS/PPS".into())
            };
            let mut cfg = mp4::TrackConfig::from(mp4::AvcConfig {
                width: c.w as u16,
                height: c.h as u16,
                seq_param_set: find(7)?,
                pic_param_set: find(8)?,
            });
            cfg.timescale = 90000;
            self.writer.add_track(&cfg).map_err(err)?;
            self.track = true;
        }
        let mut data = Vec::with_capacity(bits.len());
        let mut sync = false;
        for n in nals {
            let n = &n[strip(n)..];
            if n.is_empty() {
                continue;
            }
            let kind = n[0] & 31;
            if kind == 7 || kind == 8 {
                continue;
            }
            sync |= kind == 5;
            data.extend_from_slice(&(n.len() as u32).to_be_bytes());
            data.extend_from_slice(n);
        }
        if data.is_empty() {
            return Err("Encoder melewatkan frame".into());
        }
        let start = (self.frame as f64 * 90000.0 / self.fps).round() as u64;
        let end = ((self.frame + 1) as f64 * 90000.0 / self.fps).round() as u64;
        self.writer
            .write_sample(
                1,
                &mp4::Mp4Sample {
                    start_time: start,
                    duration: (end - start) as u32,
                    rendering_offset: 0,
                    is_sync: sync,
                    bytes: data.into(),
                },
            )
            .map_err(err)?;
        self.frame += 1;
        Ok(())
    }
    pub fn finish(self) -> Result<(), String> {
        self.finish_cancellable(None)
    }
    pub fn finish_cancellable(mut self, cancel: Option<&AtomicBool>) -> Result<(), String> {
        if cancel.is_some_and(|f| f.load(Ordering::Relaxed)) {
            return Err("Ekspor dibatalkan".into());
        }
        if self.frame == 0 {
            return Err("Tidak ada frame untuk diekspor".into());
        }
        self.writer.write_end().map_err(err)?;
        use std::io::Write;
        let mut w = self.writer.into_writer();
        w.flush().map_err(err)?;
        w.get_ref().sync_all().map_err(err)
    }
}
