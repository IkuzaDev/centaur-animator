use std::collections::HashMap;
use std::sync::Mutex;
use fontdue::{Font, FontSettings};
use crate::export::Canvas;
pub const JOST: &[u8] = include_bytes!("../../assets/fonts/Jost.ttf");
pub const SLAB: &[u8] = include_bytes!("../../assets/fonts/AlfaSlabOne-Regular.ttf");
pub const OLEO: &[u8] = include_bytes!("../../assets/fonts/OleoScript-Regular.ttf");
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    Jost,
    Slab,
    Oleo,
}
impl Face {
    pub fn label(self) -> &'static str {
        match self {
            Face::Jost => "Jost (body)",
            Face::Slab => "Alfa Slab (judul)",
            Face::Oleo => "Oleo (skrip)",
        }
    }
    pub const ALL: [Face; 3] = [Face::Jost, Face::Slab, Face::Oleo];
}
struct Fonts {
    jost: Font,
    slab: Font,
    oleo: Font,
}
static FONTS: Mutex<Option<Fonts>> = Mutex::new(None);
fn with_fonts<R>(f: impl FnOnce(&Fonts) -> R) -> R {
    let mut g = FONTS.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        let mk = |data: &[u8]| {
            Font::from_bytes(data, FontSettings::default())
                .expect("font bawaan harus valid — dibundel dengan binary")
        };
        *g = Some(Fonts {
            jost: mk(JOST),
            slab: mk(SLAB),
            oleo: mk(OLEO),
        });
    }
    f(g.as_ref().unwrap())
}
type GlyphKey = (Face, u32, char);
static CACHE: Mutex<Option<HashMap<GlyphKey, (fontdue::Metrics, Vec<u8>)>>> = Mutex::new(None);
fn glyph(face: Face, px: f32, ch: char) -> (fontdue::Metrics, Vec<u8>) {
    let key: GlyphKey = (face, (px * 10.0).round() as u32, ch);
    {
        let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if g.is_none() {
            *g = Some(HashMap::new());
        }
        if let Some(hit) = g.as_ref().unwrap().get(&key) {
            return hit.clone();
        }
    }
    let made = with_fonts(|f| {
        let font = match face {
            Face::Jost => &f.jost,
            Face::Slab => &f.slab,
            Face::Oleo => &f.oleo,
        };
        font.rasterize(ch, px)
    });
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    g.as_mut().unwrap().insert(key, made.clone());
    made
}
pub fn measure(text: &str, face: Face, px: f32) -> f32 {
    text.chars()
        .map(|c| {
            if c == ' ' {
                px * 0.30
            } else {
                glyph(face, px, c).0.advance_width
            }
        })
        .sum()
}
pub fn wrap(text: &str, face: Face, px: f32, max_w: f32, max_lines: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let trial = if cur.is_empty() {
            word.to_string()
        } else {
            format!("{cur} {word}")
        };
        if measure(&trial, face, px) <= max_w || cur.is_empty() {
            cur = trial;
        } else {
            lines.push(cur);
            cur = word.to_string();
            if lines.len() == max_lines {
                break;
            }
        }
    }
    if lines.len() < max_lines && !cur.is_empty() {
        lines.push(cur);
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
    }
    lines
}
#[allow(clippy::too_many_arguments)]
pub fn draw(
    c: &mut Canvas,
    text: &str,
    x: f32,
    y: f32,
    face: Face,
    px: f32,
    col: [u8; 4],
    align: f32,
) {
    let total = measure(text, face, px);
    let mut pen = x - total * align;
    for ch in text.chars() {
        if ch == ' ' {
            pen += px * 0.30;
            continue;
        }
        let (m, bmp) = glyph(face, px, ch);
        if m.width == 0 || m.height == 0 {
            pen += m.advance_width;
            continue;
        }
        let gx = pen + m.xmin as f32;
        let gy = y - (m.height as f32 + m.ymin as f32);
        let mut i = 0usize;
        for row in 0..m.height {
            for cx in 0..m.width {
                let a = bmp[i];
                i += 1;
                if a > 8 {
                    let alpha = (a as u32 * col[3] as u32 / 255) as u8;
                    c.blend(
                        gx as i32 + cx as i32,
                        gy as i32 + row as i32,
                        [col[0], col[1], col[2], alpha],
                    );
                }
            }
        }
        pen += m.advance_width;
    }
}
#[allow(clippy::too_many_arguments)]
pub fn draw_block(
    c: &mut Canvas,
    text: &str,
    cx: f32,
    y: f32,
    face: Face,
    px: f32,
    line_h: f32,
    max_w: f32,
    col: [u8; 4],
) -> f32 {
    let lines = wrap(text, face, px, max_w, 8);
    for (i, l) in lines.iter().enumerate() {
        draw(c, l, cx, y + i as f32 * line_h, face, px, col, 0.5);
    }
    lines.len() as f32 * line_h
}
