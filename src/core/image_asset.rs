use crate::{export::Canvas, skeleton::BoneRole};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    sync::{Arc, OnceLock},
};
type Pixels = Result<Arc<[u8]>, String>;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImageAsset {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub png: String,
    #[serde(skip)]
    cache: Arc<OnceLock<Pixels>>,
}
impl ImageAsset {
    pub fn import(path: &Path) -> Result<Self, String> {
        let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
        if meta.len() > 16 * 1024 * 1024 {
            return Err("Gambar maksimal 16 MiB".into());
        }
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let format = image::guess_format(&bytes).map_err(|e| e.to_string())?;
        if !matches!(
            format,
            image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP
        ) {
            return Err("Gunakan PNG, JPEG atau WebP".into());
        }
        let mut reader = image::ImageReader::with_format(std::io::Cursor::new(bytes), format);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(4096);
        limits.max_image_height = Some(4096);
        limits.max_alloc = Some(96 * 1024 * 1024);
        reader.limits(limits);
        let rgba = reader.decode().map_err(|e| e.to_string())?.to_rgba8();
        Self::from_rgba(
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
            rgba.width(),
            rgba.height(),
            rgba.into_raw(),
        )
    }
    pub fn from_rgba(
        name: String,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    ) -> Result<Self, String> {
        if width == 0
            || height == 0
            || width > 4096
            || height > 4096
            || pixels.len() != width as usize * height as usize * 4
        {
            return Err("Dimensi gambar tidak valid (maks 4096 × 4096)".into());
        }
        let mut encoded = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut encoded, width, height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder
                .write_header()
                .map_err(|e| e.to_string())?
                .write_image_data(&pixels)
                .map_err(|e| e.to_string())?;
        }
        let cache = Arc::new(OnceLock::new());
        let _ = cache.set(Ok(pixels.into()));
        Ok(Self {
            name,
            width,
            height,
            png: STANDARD.encode(encoded),
            cache,
        })
    }
    pub fn pixels(&self) -> Result<&[u8], String> {
        self.cache
            .get_or_init(|| {
                if self.png.len() > 24 * 1024 * 1024 {
                    return Err("Aset gambar terlalu besar".into());
                }
                let bytes = STANDARD.decode(&self.png).map_err(|e| e.to_string())?;
                let mut reader = image::ImageReader::with_format(
                    std::io::Cursor::new(bytes),
                    image::ImageFormat::Png,
                );
                let mut limits = image::Limits::default();
                limits.max_image_width = Some(4096);
                limits.max_image_height = Some(4096);
                limits.max_alloc = Some(96 * 1024 * 1024);
                reader.limits(limits);
                let decoded = reader.decode().map_err(|e| e.to_string())?.to_rgba8();
                if decoded.width() != self.width || decoded.height() != self.height {
                    return Err("Dimensi aset tidak cocok".into());
                }
                Ok(decoded.into_raw().into())
            })
            .as_ref()
            .map(|p| p.as_ref())
            .map_err(Clone::clone)
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.width == 0 || self.height == 0 || self.width > 4096 || self.height > 4096 {
            return Err("Ukuran aset tidak valid".into());
        }
        self.pixels().map(|_| ())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Layer {
    pub image: ImageAsset,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub rotation: f32,
    pub pivot: [f32; 2],
    pub visible: bool,
    pub opacity: f32,
}
impl Layer {
    pub fn new(image: ImageAsset, x: f32, y: f32, width: f32) -> Self {
        let height = width * image.height as f32 / image.width as f32;
        Self {
            image,
            x,
            y,
            width,
            height,
            rotation: 0.0,
            pivot: [0.5, 0.5],
            visible: true,
            opacity: 1.0,
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if [
            self.x,
            self.y,
            self.width,
            self.height,
            self.rotation,
            self.pivot[0],
            self.pivot[1],
            self.opacity,
        ]
        .iter()
        .any(|v| !v.is_finite())
            || self.width <= 0.0
            || self.height <= 0.0
            || self.width > 16384.0
            || self.height > 16384.0
            || self.pivot.iter().any(|v| !(0.0..=1.0).contains(v))
            || !(0.0..=1.0).contains(&self.opacity)
        {
            return Err("Transform layer gambar tidak valid".into());
        }
        self.image.validate()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RigLayer {
    pub bone: BoneRole,
    pub layer: Layer,
}
pub fn draw(
    c: &mut Canvas,
    l: &Layer,
    x: f32,
    y: f32,
    scale_x: f32,
    scale_y: f32,
    rotation: f32,
    flip: bool,
) {
    if !l.visible || l.opacity <= 0.0 || scale_x <= 0.0 || scale_y <= 0.0 {
        return;
    }
    let Ok(pixels) = l.image.pixels() else { return };
    let w = l.width * scale_x;
    let h = l.height * scale_y;
    if !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 {
        return;
    }
    let (s, co) = rotation.sin_cos();
    let mut lo = [f32::INFINITY; 2];
    let mut hi = [f32::NEG_INFINITY; 2];
    for u in [0.0, 1.0] {
        for v in [0.0, 1.0] {
            let dx = (u - l.pivot[0]) * w;
            let dy = (v - l.pivot[1]) * h;
            let p = [x + dx * co - dy * s, y + dx * s + dy * co];
            for i in 0..2 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
    }
    for py in (lo[1].floor().max(0.0) as u32)..(hi[1].ceil().min(c.h as f32).max(0.0) as u32) {
        for px in (lo[0].floor().max(0.0) as u32)..(hi[0].ceil().min(c.w as f32).max(0.0) as u32) {
            let dx = px as f32 + 0.5 - x;
            let dy = py as f32 + 0.5 - y;
            let mut u = (dx * co + dy * s) / w + l.pivot[0];
            let v = (-dx * s + dy * co) / h + l.pivot[1];
            if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                continue;
            }
            if flip {
                u = 1.0 - u;
            }
            let ix = ((u * l.image.width as f32) as u32).min(l.image.width - 1);
            let iy = ((v * l.image.height as f32) as u32).min(l.image.height - 1);
            let i = ((iy * l.image.width + ix) * 4) as usize;
            c.blend(
                px as i32,
                py as i32,
                [
                    pixels[i],
                    pixels[i + 1],
                    pixels[i + 2],
                    (pixels[i + 3] as f32 * l.opacity) as u8,
                ],
            );
        }
    }
}
pub fn draw_rig(c: &mut Canvas, hero: &crate::rig::Hero, x: f32, y: f32, scale: f32) {
    for item in &hero.image_layers {
        let Some(id) = hero.skeleton.find(item.bone) else {
            continue;
        };
        if !hero.skeleton.bones[id].visible {
            continue;
        }
        let (bx, by) = hero.skeleton.world(id);
        let angle = hero.skeleton.world_angle(id);
        let (s, co) = angle.sin_cos();
        let l = &item.layer;
        draw(
            c,
            l,
            x + (bx + l.x * co - l.y * s) * scale,
            y + (by + l.x * s + l.y * co) * scale,
            scale,
            scale,
            angle + l.rotation,
            false,
        );
    }
}
