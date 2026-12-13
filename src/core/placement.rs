use crate::project::{HeroPlacement, Project, PropPlacement};
pub const HERO_W: f32 = 190.0;
pub const HERO_H: f32 = 640.0;
pub const PAD: f32 = 40.0;
pub type Box2 = (f32, f32, f32, f32);
fn overlaps(a: Box2, b: Box2, pad: f32) -> bool {
    !(a.2 + pad <= b.0 || b.2 + pad <= a.0 || a.3 + pad <= b.1 || b.3 + pad <= a.1)
}
pub fn hero_box(p: &HeroPlacement) -> Box2 {
    let w = HERO_W * p.scale;
    let h = HERO_H * p.scale;
    (p.x - w * 0.5, p.y - h, p.x + w * 0.5, p.y)
}
fn prop_box(pp: &PropPlacement) -> Box2 {
    let w = 240.0 * pp.scale;
    let h = 200.0 * pp.scale;
    (
        pp.x - w * 0.5,
        pp.y - h * 0.5,
        pp.x + w * 0.5,
        pp.y + h * 0.5,
    )
}
pub fn free(project: &Project, cand: &HeroPlacement) -> bool {
    let b = hero_box(cand);
    for (i, p) in project.hero_placements.iter().enumerate() {
        let _ = i;
        if overlaps(b, hero_box(p), PAD) {
            return false;
        }
    }
    for pp in project.prop_placements.iter() {
        if overlaps(b, prop_box(pp), PAD) {
            return false;
        }
    }
    let w = project.width as f32;
    let h = project.height as f32;
    if b.0 < -60.0 || b.2 > w + 60.0 || b.1 < -60.0 || b.3 > h + 60.0 {
        return false;
    }
    true
}
pub fn find_hero_slot(project: &Project) -> (f32, f32, bool) {
    let w = project.width as f32;
    let h = project.height as f32;
    let scale = 1.16f32;
    let ground = h * 0.823;
    let free_at = |x: f32, y: f32| -> bool {
        let cand = HeroPlacement {
            hero_index: 0,
            x,
            y,
            scale,
            flip: false,
            visible: true,
        };
        free(project, &cand)
    };
    if free_at(w * 0.315, ground) {
        return (w * 0.315, ground, true);
    }
    let step = 40.0f32;
    let mut dx = step;
    while dx < w {
        for x in [w * 0.315 + dx, w * 0.315 - dx] {
            if x > 40.0 && x < w - 40.0 && free_at(x, ground) {
                return (x, ground, true);
            }
        }
        dx += step;
    }
    let mut y = ground - step;
    while y > HERO_H * scale * 0.6 {
        let mut x = 40.0;
        while x < w - 40.0 {
            if free_at(x, y) {
                return (x, y, true);
            }
            x += step;
        }
        y -= step;
    }
    let n = project.hero_placements.len() as f32;
    let x = (w * 0.315 + n * 61.8) % (w - 120.0) + 60.0;
    let y = (ground - (n * 34.0) % (h * 0.45)).max(HERO_H * scale * 0.55);
    (x, y, false)
}
pub fn find_prop_slot(project: &Project) -> (f32, f32, bool) {
    let w = project.width as f32;
    let h = project.height as f32;
    let free_at = |x: f32, y: f32| -> bool {
        let cand = HeroPlacement {
            hero_index: 0,
            x,
            y: y + 100.0,
            scale: 1.0,
            flip: false,
            visible: true,
        };
        let b = hero_box(&cand);
        for p in &project.hero_placements {
            if overlaps(b, hero_box(p), PAD * 0.5) {
                return false;
            }
        }
        for pp in &project.prop_placements {
            if overlaps(b, prop_box(pp), PAD * 0.5) {
                return false;
            }
        }
        if b.0 < 0.0 || b.2 > w || b.1 < 0.0 || b.3 > h {
            return false;
        }
        true
    };
    if free_at(w * 0.5, h * 0.5) {
        return (w * 0.5, h * 0.5, true);
    }
    let step = 30.0f32;
    let mut y = h * 0.25;
    while y < h - 40.0 {
        let mut x = 40.0;
        while x < w - 40.0 {
            if free_at(x, y) {
                return (x, y, true);
            }
            x += step;
        }
        y += step;
    }
    (w * 0.5, h * 0.5, false)
}
