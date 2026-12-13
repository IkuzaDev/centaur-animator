#[derive(Clone, Debug)]
pub struct Canvas {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}
impl Canvas {
    pub fn new(w: u32, h: u32, bg: [u8; 3]) -> Self {
        let mut canvas = Canvas {
            w,
            h,
            px: vec![0u8; (w as usize) * (h as usize) * 4],
        };
        canvas.clear(bg);
        canvas
    }
    pub fn clear(&mut self, bg: [u8; 3]) {
        for pixel in self.px.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[bg[0], bg[1], bg[2], 255]);
        }
    }
    pub fn blend(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let i = ((y as u32 * self.w + x as u32) * 4) as usize;
        let a = c[3] as u32;
        if a == 0 {
            return;
        }
        if a == 255 {
            self.px[i] = c[0];
            self.px[i + 1] = c[1];
            self.px[i + 2] = c[2];
            self.px[i + 3] = 255;
            return;
        }
        let ia = 255 - a;
        let da = self.px[i + 3] as u32;
        let out = a * 255 + da * ia;
        for k in 0..3 {
            self.px[i + k] =
                ((c[k] as u32 * a * 255 + self.px[i + k] as u32 * da * ia) / out.max(1)) as u8;
        }
        self.px[i + 3] = (out / 255) as u8;
    }
    pub fn rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        fill: [u8; 4],
        stroke: Option<([u8; 4], f32)>,
    ) {
        let x0 = x.floor() as i32;
        let y0 = y.floor() as i32;
        let x1 = (x + w).ceil() as i32;
        let y1 = (y + h).ceil() as i32;
        for py in y0..y1 {
            for px in x0..x1 {
                let cx = px as f32 + 0.5;
                let cy = py as f32 + 0.5;
                if inside_round_rect(cx, cy, x, y, w, h, r) {
                    self.blend(px, py, fill);
                }
            }
        }
        if let Some((sc, sw)) = stroke {
            let half = sw * 0.5;
            for py in (y0 - sw as i32)..(y1 + sw as i32) {
                for px in (x0 - sw as i32)..(x1 + sw as i32) {
                    let cx = px as f32 + 0.5;
                    let cy = py as f32 + 0.5;
                    let inside = inside_round_rect(cx, cy, x, y, w, h, r);
                    let inside_in = inside_round_rect(
                        cx,
                        cy,
                        x + half,
                        y + half,
                        w - sw,
                        h - sw,
                        (r - half).max(0.0),
                    );
                    if inside && !inside_in {
                        self.blend(px, py, sc);
                    }
                }
            }
        }
    }
    pub fn ellipse(
        &mut self,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        fill: [u8; 4],
        stroke: Option<([u8; 4], f32)>,
    ) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let x0 = (cx - rx - 2.0) as i32;
        let x1 = (cx + rx + 2.0) as i32;
        let y0 = (cy - ry - 2.0) as i32;
        let y1 = (cy + ry + 2.0) as i32;
        for py in y0..y1 {
            for px in x0..x1 {
                let dx = (px as f32 + 0.5 - cx) / rx;
                let dy = (py as f32 + 0.5 - cy) / ry;
                let d = dx * dx + dy * dy;
                if d <= 1.0 {
                    self.blend(px, py, fill);
                } else if let Some((sc, sw)) = stroke {
                    let t = sw / rx.min(ry).max(1.0);
                    if d <= (1.0 + t) * (1.0 + t) {
                        self.blend(px, py, sc);
                    }
                }
            }
        }
    }
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, col: [u8; 4]) {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = (dx * dx + dy * dy).sqrt().max(0.001);
        let nx = -dy / len * width * 0.5;
        let ny = dx / len * width * 0.5;
        let quad = [
            (a.0 + nx, a.1 + ny),
            (b.0 + nx, b.1 + ny),
            (b.0 - nx, b.1 - ny),
            (a.0 - nx, a.1 - ny),
        ];
        self.poly(&quad, col);
    }
    pub fn poly(&mut self, pts: &[(f32, f32)], col: [u8; 4]) {
        if pts.len() < 3 {
            return;
        }
        let mut ymin = f32::MAX;
        let mut ymax = f32::MIN;
        let mut xmin = f32::MAX;
        let mut xmax = f32::MIN;
        for (x, y) in pts {
            ymin = ymin.min(*y);
            ymax = ymax.max(*y);
            xmin = xmin.min(*x);
            xmax = xmax.max(*x);
        }
        let y0 = ymin.floor() as i32;
        let y1 = ymax.ceil() as i32;
        for py in y0..y1 {
            let sy = py as f32 + 0.5;
            let mut xs: Vec<f32> = Vec::new();
            for i in 0..pts.len() {
                let (x1, y1_) = pts[i];
                let (x2, y2) = pts[(i + 1) % pts.len()];
                if (y1_ <= sy && y2 > sy) || (y2 <= sy && y1_ > sy) {
                    let t = (sy - y1_) / (y2 - y1_);
                    xs.push(x1 + t * (x2 - x1));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            for pair in xs.chunks(2) {
                if pair.len() < 2 {
                    continue;
                }
                let xa = pair[0].floor() as i32;
                let xb = pair[1].ceil() as i32;
                for px in xa..xb {
                    self.blend(px, py, col);
                }
            }
        }
        let _ = (xmin, xmax);
    }
    pub fn to_png(&self) -> Result<Vec<u8>, String> {
        let mut out: Vec<u8> = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, self.w, self.h);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut writer = enc.write_header().map_err(|e| e.to_string())?;
            writer
                .write_image_data(&self.px)
                .map_err(|e| e.to_string())?;
        }
        Ok(out)
    }
}
fn inside_round_rect(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> bool {
    if w <= 0.0 || h <= 0.0 {
        return false;
    }
    let r = r.min(w * 0.5).min(h * 0.5);
    if px < x || py < y || px > x + w || py > y + h {
        return false;
    }
    if r <= 0.5 {
        return true;
    }
    let lo_x = x + r;
    let hi_x = x + w - r;
    let lo_y = y + r;
    let hi_y = y + h - r;
    let cx = if hi_x <= lo_x {
        x + w * 0.5
    } else {
        px.clamp(lo_x, hi_x)
    };
    let cy = if hi_y <= lo_y {
        y + h * 0.5
    } else {
        py.clamp(lo_y, hi_y)
    };
    let dx = px - cx;
    let dy = py - cy;
    dx * dx + dy * dy <= r * r
}
pub use crate::native_video::Encoder;
