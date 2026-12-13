use crate::export::Canvas;
use crate::rig::{EyeArc, HairStyle, Hero, Leg, Limb, Palette, Pose, Prop, PropKind};
pub fn rgba(hex: &str, alpha: u8) -> [u8; 4] {
    let t = hex.trim().trim_start_matches('#');
    let p = |i: usize| u8::from_str_radix(t.get(i..i + 2).unwrap_or("ff"), 16).unwrap_or(255);
    if t.len() >= 6 {
        [p(0), p(2), p(4), alpha]
    } else {
        [255, 0, 255, alpha]
    }
}
fn shade(c: [u8; 4], k: f32) -> [u8; 4] {
    let f = |v: u8| (v as f32 * (1.0 - k)).clamp(0.0, 255.0) as u8;
    [f(c[0]), f(c[1]), f(c[2]), c[3]]
}
#[derive(Clone, Copy)]
struct Xf {
    ox: f32,
    oy: f32,
    s: f32,
}
impl Xf {
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (self.ox + x * self.s, self.oy + y * self.s)
    }
    fn v(&self, v: f32) -> f32 {
        v * self.s
    }
}
fn rotp(x: f32, y: f32, px: f32, py: f32, a: f32) -> (f32, f32) {
    let (c, s) = (a.cos(), a.sin());
    let dx = x - px;
    let dy = y - py;
    (px + dx * c - dy * s, py + dx * s + dy * c)
}
pub fn draw_hero(c: &mut Canvas, hero: &Hero, pose: &Pose, x: f32, y: f32, scale: f32, flip: bool) {
    let pal: &Palette = &hero.palette;
    let pr = &hero.proportions;
    let xf = Xf {
        ox: x,
        oy: y,
        s: if flip { -scale } else { scale },
    };
    let ol = rgba(&pal.outline, 255);
    let skin = rgba(&pal.skin, 255);
    let skin_d = rgba(&pal.skin_dark, 255);
    let hair = rgba(&pal.hair, 255);
    let shirt = rgba(&pal.shirt, 255);
    let shirt_d = rgba(&pal.shirt_dark, 255);
    let pants = rgba(&pal.pants, 255);
    let shoe = rgba(&pal.shoe, 255);
    let lw = xf.v(6.0);
    draw_leg(
        c,
        &xf,
        pose.leg_back,
        -pr.hip_x,
        pr.hip_y,
        pr.thigh,
        pr.shin,
        pants,
        ol,
        skin,
        shoe,
        lw,
        true,
    );
    draw_leg(
        c,
        &xf,
        pose.leg_front,
        pr.hip_x,
        pr.hip_y,
        pr.thigh,
        pr.shin,
        pants,
        ol,
        skin,
        shoe,
        lw,
        false,
    );
    let sh_back = torso_point(
        &xf,
        pose,
        -(pr.shoulder_x.max(pr.torso_w) + 4.0),
        pr.shoulder_y + 14.0,
    );
    draw_arm(
        c,
        &xf,
        pose.arm_back,
        sh_back,
        pr.upper_arm,
        pr.fore_arm,
        pr.hand_r,
        shade(shirt, 0.10),
        shade(shirt_d, 0.10),
        ol,
        skin,
        lw,
    );
    draw_torso(c, &xf, pose, pr, shirt, shirt_d, ol, lw);
    let neck_top = xf.p(0.0, pr.neck_y - 24.0);
    let neck_bot = xf.p(0.0, pr.neck_y + 32.0);
    c.line(neck_top, neck_bot, xf.v(42.0), ol);
    c.line(neck_top, neck_bot, xf.v(35.0), skin_d);
    let cs = xf.p(0.0, pr.neck_y + 24.0);
    c.ellipse(cs.0, cs.1, xf.v(20.0), xf.v(8.0), shade(skin_d, 0.12), None);
    let head = xf.p(pose.head_turn * 12.0, pr.head_y);
    draw_head(
        c,
        &xf,
        hero,
        pose,
        head,
        pr.head_r,
        pr.head_ry_ratio,
        skin,
        skin_d,
        hair,
        ol,
        lw,
    );
    let sh_front = torso_point(
        &xf,
        pose,
        pr.shoulder_x.max(pr.torso_w) + 4.0,
        pr.shoulder_y + 14.0,
    );
    draw_arm(
        c,
        &xf,
        pose.arm_front,
        sh_front,
        pr.upper_arm,
        pr.fore_arm,
        pr.hand_r,
        shirt,
        shirt_d,
        ol,
        skin,
        lw,
    );
}
fn torso_point(xf: &Xf, pose: &Pose, x: f32, y: f32) -> (f32, f32) {
    let twist_x = pose.spine_twist * 14.0;
    xf.p(0.0, 0.0);
    let (px, py) = (x + twist_x, y);
    let (cx, cy) = rotp(px, py, 0.0, 0.0, pose.spine_lean);
    xf.p(cx, cy)
}
pub fn draw_hero_rigged(
    c: &mut Canvas,
    hero: &Hero,
    pose: &Pose,
    x: f32,
    y: f32,
    scale: f32,
    flip: bool,
    lib: &crate::parts::PartLibrary,
) {
    use crate::parts::Slot;
    use crate::skeleton::BoneRole;
    if flip {
        let mut layer = c.clone();
        for py in 0..c.h {
            for px in 0..c.w {
                let mirrored = (2.0 * x - 1.0 - px as f32).round() as i32;
                if !(0..c.w as i32).contains(&mirrored) {
                    continue;
                }
                let source = ((py * c.w + mirrored as u32) * 4) as usize;
                let target = ((py * c.w + px) * 4) as usize;
                layer.px[target..target + 4].copy_from_slice(&c.px[source..source + 4]);
            }
        }
        draw_hero_rigged(&mut layer, hero, pose, x, y, scale.abs(), false, lib);
        for py in 0..c.h {
            for px in 0..c.w {
                let mirrored = (2.0 * x - 1.0 - px as f32).round() as i32;
                if !(0..c.w as i32).contains(&mirrored) {
                    continue;
                }
                let source = ((py * c.w + px) * 4) as usize;
                let target = ((py * c.w + mirrored as u32) * 4) as usize;
                c.px[target..target + 4].copy_from_slice(&layer.px[source..source + 4]);
            }
        }
        return;
    }
    if hero.custom_art {
        crate::image_asset::draw_rig(c, hero, x, y, scale.abs());
        crate::avatar_art::draw(c, hero, x, y, scale.abs());
        return;
    }
    let pal = &hero.palette;
    let xf = Xf {
        ox: x,
        oy: y,
        s: scale.abs(),
    };
    let sk = &hero.skeleton;
    let ol = rgba(&pal.outline, 255);
    let skin = rgba(&pal.skin, 255);
    let skin_d = rgba(&pal.skin_dark, 255);
    let hair = rgba(&pal.hair, 255);
    let lw = xf.v(6.0);
    let paint = |name: &str, fallback: [u8; 4]| -> [u8; 4] {
        match name {
            "skin" => skin,
            "shirt" => rgba(&pal.shirt, 255),
            "shirt_dark" => rgba(&pal.shirt_dark, 255),
            "pants" => rgba(&pal.pants, 255),
            "shoe" => rgba(&pal.shoe, 255),
            "hair" => hair,
            "" => fallback,
            other => rgba(other, 255),
        }
    };
    let part_of = |slot: Slot| -> Option<&crate::parts::Part> {
        let id = hero.outfit.part_id(slot)?;
        lib.for_slot(id, slot)
    };
    let draw_seg = |c: &mut Canvas, slot: Slot, bone: BoneRole, fallback: [u8; 4], back: bool| {
        draw_bone_segment(c, &xf, sk, hero, lib, slot, bone, fallback, back, ol, lw);
    };
    draw_seg(
        c,
        Slot::ThighL,
        BoneRole::ThighL,
        rgba(&pal.pants, 255),
        false,
    );
    draw_seg(
        c,
        Slot::ShinL,
        BoneRole::ShinL,
        rgba(&pal.pants, 255),
        false,
    );
    draw_seg(c, Slot::FootL, BoneRole::FootL, rgba(&pal.shoe, 255), false);
    draw_seg(
        c,
        Slot::ThighR,
        BoneRole::ThighR,
        rgba(&pal.pants, 255),
        false,
    );
    draw_seg(
        c,
        Slot::ShinR,
        BoneRole::ShinR,
        rgba(&pal.pants, 255),
        false,
    );
    draw_seg(c, Slot::FootR, BoneRole::FootR, rgba(&pal.shoe, 255), false);
    draw_seg(
        c,
        Slot::UpperArmL,
        BoneRole::UpperArmL,
        rgba(&pal.shirt, 255),
        true,
    );
    draw_seg(
        c,
        Slot::LowerArmL,
        BoneRole::LowerArmL,
        rgba(&pal.shirt, 255),
        true,
    );
    draw_seg(c, Slot::HandL, BoneRole::HandL, skin, true);
    if let Some(tid) = sk.find(BoneRole::Torso) {
        let (tx, ty) = sk.world(tid);
        let tw = match part_of(Slot::Torso).map(|p| &p.shape) {
            Some(crate::parts::PartShape::Capsule { w0, .. }) => {
                (w0 * 0.5) * part_of(Slot::Torso).map(|p| p.bulk).unwrap_or(1.0)
            }
            Some(crate::parts::PartShape::Cuffed { w0, .. }) => {
                (w0 * 0.5) * part_of(Slot::Torso).map(|p| p.bulk).unwrap_or(1.0)
            }
            _ => sk.bones[tid].width.max(72.0),
        };
        let (sx, sy) = xf.p(tx, ty);
        let top_y = sy;
        let bot_y = sy + xf.v(sk.bones[tid].len);
        let h = bot_y - top_y;
        let w = xf.v(tw * 2.0);
        let angle = sk.world_angle(tid);
        let local = |px: f32, py: f32| rotp(px, py, sx, sy, angle);
        let pts: Vec<_> = rounded_outline(sx - w * 0.5, top_y, w, h, xf.v(30.0))
            .into_iter()
            .map(|(px, py)| local(px, py))
            .collect();
        let torso_fill = part_of(Slot::Torso)
            .map(|p| paint(&p.fill, rgba(&pal.shirt, 255)))
            .unwrap_or_else(|| rgba(&pal.shirt, 255));
        c.poly(&pts, torso_fill);
        stroke_path(c, &pts, lw, ol, true);
        let dark = rgba(&pal.shirt_dark, 255);
        let collar: Vec<_> = [
            (-34.0, 4.0),
            (0.0, 18.0),
            (34.0, 4.0),
            (30.0, 26.0),
            (-30.0, 26.0),
        ]
        .into_iter()
        .map(|(px, py)| local(sx + xf.v(px), top_y + xf.v(py)))
        .collect();
        c.poly(&collar, dark);
        stroke_path(c, &collar, xf.v(5.0), ol, true);
        let hem: Vec<_> =
            rounded_outline(sx - w * 0.5, bot_y - xf.v(12.0), w, xf.v(14.0), xf.v(6.0))
                .into_iter()
                .map(|(px, py)| local(px, py))
                .collect();
        c.poly(&hem, dark);
        stroke_path(c, &hem, xf.v(4.0), ol, true);
    }
    if let Some(nid) = sk.find(BoneRole::Neck) {
        let (nx, ny) = sk.world(nid);
        let (a, b) = (xf.p(nx, ny - 8.0), xf.p(nx, ny + 22.0));
        c.line(a, b, xf.v(42.0), ol);
        c.line(a, b, xf.v(36.0), skin_d);
    }
    if let Some(hid) = sk.find(BoneRole::Head) {
        let (hx, hy) = sk.world(hid);
        let r = sk.bones[hid].width.max(40.0);
        let head = xf.p(hx + pose.head_turn * 12.0, hy);
        draw_head_at(
            c,
            &xf,
            hero,
            pose,
            head,
            r,
            r * hero.proportions.head_ry_ratio,
            skin,
            skin_d,
            hair,
            ol,
            lw,
            lib,
        );
    }
    draw_seg(
        c,
        Slot::UpperArmR,
        BoneRole::UpperArmR,
        rgba(&pal.shirt, 255),
        false,
    );
    draw_seg(
        c,
        Slot::LowerArmR,
        BoneRole::LowerArmR,
        rgba(&pal.shirt, 255),
        false,
    );
    draw_seg(c, Slot::HandR, BoneRole::HandR, skin, false);
}
#[allow(clippy::too_many_arguments)]
fn draw_head_at(
    c: &mut Canvas,
    xf: &Xf,
    hero: &Hero,
    pose: &Pose,
    head: (f32, f32),
    hr: f32,
    hry: f32,
    skin: [u8; 4],
    skin_d: [u8; 4],
    hair: [u8; 4],
    ol: [u8; 4],
    lw: f32,
    lib: &crate::parts::PartLibrary,
) {
    let _ = lib;
    let ratio = if hr.abs() > 1e-6 {
        (hry / hr).clamp(0.4, 1.4)
    } else {
        0.95
    };
    draw_head(
        c, xf, hero, pose, head, hr, ratio, skin, skin_d, hair, ol, lw,
    );
}
fn draw_torso(
    c: &mut Canvas,
    xf: &Xf,
    pose: &Pose,
    pr: &crate::rig::Proportions,
    shirt: [u8; 4],
    shirt_d: [u8; 4],
    ol: [u8; 4],
    lw: f32,
) {
    let w = pr.torso_w;
    let top = pr.torso_top;
    let bot = pr.torso_bot;
    let mid = (top + bot) * 0.55;
    let sw = w;
    let ww = w * 0.80;
    let hw = w * 0.96;
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for (x, y) in [
        (-sw, top + 8.0),
        (-sw * 0.97, top + 26.0),
        (-ww, mid),
        (-hw, bot - 12.0),
        (-hw * 0.9, bot),
    ] {
        pts.push(torso_point(xf, pose, x, y));
    }
    pts.push(torso_point(xf, pose, 0.0, bot + 8.0));
    for (x, y) in [
        (hw * 0.9, bot),
        (hw, bot - 12.0),
        (ww, mid),
        (sw * 0.97, top + 26.0),
        (sw, top + 8.0),
    ] {
        pts.push(torso_point(xf, pose, x, y));
    }
    pts.push(torso_point(xf, pose, 0.0, top));
    c.poly(&pts, shirt);
    let sh = [
        torso_point(xf, pose, ww * 0.34, mid),
        torso_point(xf, pose, hw * 0.94, bot - 6.0),
        torso_point(xf, pose, hw * 0.94, bot - 14.0),
        torso_point(xf, pose, ww, mid),
        torso_point(xf, pose, sw, top + 22.0),
    ];
    c.poly(&sh, shade(shirt, 0.12));
    for i in 0..pts.len() {
        c.line(pts[i], pts[(i + 1) % pts.len()], lw, ol);
    }
    let c1 = torso_point(xf, pose, -w * 0.30, top + 6.0);
    let c2 = torso_point(xf, pose, 0.0, top + 38.0);
    let c3 = torso_point(xf, pose, w * 0.30, top + 6.0);
    c.line(c1, c2, lw * 0.85, ol);
    c.line(c2, c3, lw * 0.85, ol);
    let h1 = torso_point(xf, pose, -hw * 0.88, bot - 2.0);
    let h2 = torso_point(xf, pose, hw * 0.88, bot - 2.0);
    c.line(h1, h2, lw * 1.2, shade(shirt_d, 0.10));
}
#[allow(clippy::too_many_arguments)]
fn draw_arm(
    c: &mut Canvas,
    xf: &Xf,
    limb: Limb,
    shoulder: (f32, f32),
    upper_len: f32,
    fore_len: f32,
    hand_r: f32,
    fill: [u8; 4],
    fill_d: [u8; 4],
    ol: [u8; 4],
    skin: [u8; 4],
    lw: f32,
) {
    let u = xf.v(upper_len);
    let f = xf.v(fore_len);
    let elbow = (
        shoulder.0 + limb.upper.cos() * u,
        shoulder.1 + limb.upper.sin() * u,
    );
    let hand = (
        elbow.0 + limb.lower.cos() * f,
        elbow.1 + limb.lower.sin() * f,
    );
    taper(c, shoulder, elbow, xf.v(32.0), xf.v(23.0), fill, ol, lw);
    taper(c, elbow, hand, xf.v(23.0), xf.v(16.0), fill, ol, lw);
    taper(
        c,
        shoulder,
        hand,
        xf.v(8.0),
        xf.v(5.0),
        shade(fill_d, 0.22),
        [0, 0, 0, 0],
        0.0,
    );
    let dir = norm(sub(hand, elbow));
    let perp = (-dir.1, dir.0);
    let ch = xf.v(9.0);
    let cc = sub(hand, mul(dir, xf.v(5.0)));
    c.line(
        (cc.0 + perp.0 * ch, cc.1 + perp.1 * ch),
        (cc.0 - perp.0 * ch, cc.1 - perp.1 * ch),
        xf.v(4.0),
        ol,
    );
    c.ellipse(
        hand.0,
        hand.1,
        xf.v(hand_r),
        xf.v(hand_r * 1.05),
        skin,
        Some((ol, lw)),
    );
    let thumb = (
        hand.0 + perp.0 * xf.v(hand_r * 0.82) - dir.0 * xf.v(3.0),
        hand.1 + perp.1 * xf.v(hand_r * 0.82) - dir.1 * xf.v(3.0),
    );
    c.ellipse(
        thumb.0,
        thumb.1,
        xf.v(hand_r * 0.40),
        xf.v(hand_r * 0.60),
        skin,
        Some((ol, lw * 0.7)),
    );
}
fn taper(
    c: &mut Canvas,
    a: (f32, f32),
    b: (f32, f32),
    wa: f32,
    wb: f32,
    fill: [u8; 4],
    ol: [u8; 4],
    lw: f32,
) {
    let d = norm(sub(b, a));
    let p = (-d.1, d.0);
    let q = [
        (a.0 + p.0 * wa * 0.5, a.1 + p.1 * wa * 0.5),
        (b.0 + p.0 * wb * 0.5, b.1 + p.1 * wb * 0.5),
        (b.0 - p.0 * wb * 0.5, b.1 - p.1 * wb * 0.5),
        (a.0 - p.0 * wa * 0.5, a.1 - p.1 * wa * 0.5),
    ];
    c.poly(&q, fill);
    if lw > 0.0 {
        c.ellipse(a.0, a.1, wa * 0.5, wa * 0.5, fill, None);
        c.ellipse(b.0, b.1, wb * 0.5, wb * 0.5, fill, None);
        for i in 0..4 {
            c.line(q[i], q[(i + 1) % 4], lw, ol);
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn draw_leg(
    c: &mut Canvas,
    xf: &Xf,
    leg: Leg,
    hip_x: f32,
    hip_y: f32,
    thigh: f32,
    shin: f32,
    pants: [u8; 4],
    ol: [u8; 4],
    skin: [u8; 4],
    shoe: [u8; 4],
    lw: f32,
    back: bool,
) {
    let hip = xf.p(hip_x, hip_y);
    let thigh_a = std::f32::consts::FRAC_PI_2 + leg.hip;
    let knee = (
        hip.0 + thigh_a.cos() * xf.v(thigh),
        hip.1 + thigh_a.sin() * xf.v(thigh),
    );
    let shin_a = thigh_a - leg.knee;
    let ankle = (
        knee.0 + shin_a.cos() * xf.v(shin),
        knee.1 + shin_a.sin() * xf.v(shin),
    );
    let dim = |col: [u8; 4]| if back { shade(col, 0.07) } else { col };
    let p = dim(pants);
    taper(c, hip, knee, xf.v(36.0), xf.v(27.0), p, ol, lw);
    taper(c, knee, ankle, xf.v(27.0), xf.v(22.0), p, ol, lw);
    let fwd = (-shin_a.sin(), shin_a.cos());
    let toe = (
        ankle.0 + fwd.0 * xf.v(15.0),
        ankle.1 + fwd.1 * xf.v(15.0) + xf.v(2.0),
    );
    c.ellipse(
        (ankle.0 + toe.0) * 0.5,
        (ankle.1 + toe.1) * 0.5 - xf.v(3.0),
        xf.v(27.0),
        xf.v(13.0),
        dim(shoe),
        Some((ol, lw)),
    );
    c.ellipse(
        ankle.0,
        ankle.1 - xf.v(3.0),
        xf.v(10.0),
        xf.v(8.0),
        dim(skin),
        None,
    );
}
#[allow(clippy::too_many_arguments)]
fn draw_head(
    c: &mut Canvas,
    xf: &Xf,
    hero: &Hero,
    pose: &Pose,
    head: (f32, f32),
    head_r: f32,
    ry_ratio: f32,
    skin: [u8; 4],
    skin_d: [u8; 4],
    hair: [u8; 4],
    ol: [u8; 4],
    lw: f32,
) {
    let pal = &hero.palette;
    let hr = xf.v(head_r);
    let hry = xf.v(head_r * ry_ratio);
    let tilt = pose.head_tilt + head_bone_angle(c, xf, hero);
    let (hx, hy) = head;
    let _guard = (hr > 0.0).then_some(()).unwrap_or(());
    let pts: Vec<_> = (0..64)
        .map(|i| {
            let a = i as f32 / 64.0 * std::f32::consts::TAU;
            rotp(hx + a.cos() * hr, hy + a.sin() * hry, hx, hy, tilt)
        })
        .collect();
    c.poly(&pts, skin);
    stroke_path(c, &pts, lw * 1.0833, ol, true);
    draw_hair(c, hero, hx, hy, hr, hry, hair, ol, lw, tilt);
    draw_fitted_accessories(c, xf, hero, hx, hy, hr, hry, tilt);
    let lift = pose.brow * xf.v(12.0);
    for (dx, dir) in [(-0.35f32, 1.0f32), (0.35, -1.0)] {
        let bx = hx + hr * dx;
        let by = hy - hry * 0.44 + lift;
        let inner = rotp(
            bx + dir * hr * 0.07,
            by + xf.v(3.0) * pose.brow,
            hx,
            hy,
            tilt,
        );
        let peak = rotp(
            bx,
            by - xf.v(4.0) * pose.brow.abs() - xf.v(2.0),
            hx,
            hy,
            tilt,
        );
        let outer = rotp(
            bx - dir * hr * 0.11,
            by + if pose.brow < 0.0 { xf.v(3.0) } else { 0.0 },
            hx,
            hy,
            tilt,
        );
        let brow_w = xf.v(7.0);
        c.line(outer, peak, brow_w, ol);
        c.line(peak, inner, brow_w, ol);
        c.line(outer, peak, brow_w * 0.62, rgba(&pal.hair_light, 255));
        c.line(peak, inner, brow_w * 0.62, rgba(&pal.hair_light, 255));
    }
    for (dx, open) in [(-0.35f32, pose.eye_l), (0.35, pose.eye_r)] {
        let ex = hx + hr * dx + pose.look.0 * xf.s;
        let ey = hy - hry * 0.05 + pose.look.1 * xf.s;
        let (rx, ry) = rotp(ex, ey, hx, hy, tilt);
        let er = xf.v(20.0) * open;
        let erh = xf.v(23.0) * open;
        match pose.arc {
            EyeArc::Happy | EyeArc::Proud if pose.blink <= 0.5 && open >= 0.15 => {
                let a1 = rotp(ex - xf.v(21.0), ey, hx, hy, tilt);
                let m1 = rotp(ex, ey - xf.v(17.0), hx, hy, tilt);
                let b1 = rotp(ex + xf.v(21.0), ey, hx, hy, tilt);
                c.line(a1, m1, xf.v(7.0), ol);
                c.line(m1, b1, xf.v(7.0), ol);
            }
            _ => {
                if pose.blink > 0.5 || open < 0.15 {
                    let a1 = rotp(ex - xf.v(16.0), ey, hx, hy, tilt);
                    let b1 = rotp(ex + xf.v(16.0), ey, hx, hy, tilt);
                    c.line(a1, b1, xf.v(7.0), ol);
                } else {
                    c.ellipse(rx, ry, er, erh, ol, None);
                    let hi = rotp(ex + xf.v(6.0), ey - xf.v(9.0), hx, hy, tilt);
                    c.ellipse(
                        hi.0,
                        hi.1,
                        er * 0.31,
                        erh * 0.28,
                        [255, 255, 255, 255],
                        None,
                    );
                    if pose.arc == EyeArc::Smirk {
                        let a1 = rotp(ex - xf.v(24.0), ey - xf.v(20.0), hx, hy, tilt);
                        let b1 = rotp(ex + xf.v(24.0), ey - xf.v(26.0), hx, hy, tilt);
                        c.line(a1, b1, xf.v(6.0), ol);
                    }
                    if pose.arc == EyeArc::Curious {
                        let a1 = rotp(ex - xf.v(24.0), ey - xf.v(26.0), hx, hy, tilt);
                        let b1 = rotp(ex + xf.v(24.0), ey - xf.v(31.0), hx, hy, tilt);
                        c.line(a1, b1, xf.v(5.0), ol);
                    }
                }
            }
        }
    }
    let n = rotp(hx, hy + hry * (40.0 / 142.5), hx, hy, tilt);
    c.ellipse(n.0, n.1, xf.v(9.0), xf.v(7.0), skin_d, None);
    let mouth = rotp(hx, hy + hry * (68.0 / 142.5), hx, hy, tilt);
    draw_mouth(c, hero, pose, mouth.0, mouth.1, tilt, xf);
    for dx in [-0.60f32, 0.60] {
        let b = rotp(hx + hr * dx, hy + hry * 0.20, hx, hy, tilt);
        c.ellipse(
            b.0,
            b.1,
            xf.v(17.0),
            xf.v(10.0),
            [240, 160, 144, (pose.blush * 185.0) as u8],
            None,
        );
    }
}
fn draw_hair(
    c: &mut Canvas,
    hero: &Hero,
    hx: f32,
    hy: f32,
    hr: f32,
    hry: f32,
    hair: [u8; 4],
    ol: [u8; 4],
    lw: f32,
    tilt: f32,
) {
    let brow_line = -0.52;
    let point = |px: f32, py: f32| rotp(hx + px * hr, hy + py * hry, hx, hy, tilt);
    match hero.hair {
        HairStyle::Quiff => {
            let shell = [
                (-150.0, 0.0),
                (-146.0, -90.0),
                (-90.0, -136.0),
                (0.0, -148.0),
                (90.0, -136.0),
                (146.0, -90.0),
                (150.0, 0.0),
                (120.0, 18.0),
                (60.0, 0.0),
                (0.0, 12.0),
                (-60.0, 0.0),
                (-120.0, 18.0),
            ];
            let fringe = [
                (-146.0, -50.0),
                (-80.0, -114.0),
                (10.0, -126.0),
                (110.0, -96.0),
                (168.0, -42.0),
                (110.0, -64.0),
                (30.0, -58.0),
                (-60.0, -64.0),
            ];
            for raw in [&shell[..], &fringe[..]] {
                let pts: Vec<_> = raw
                    .iter()
                    .map(|&(px, py)| point(px / 150.0, py / 142.5))
                    .collect();
                c.poly(&smooth_path(&pts, true), hair);
            }
            let shine: Vec<_> = [
                (-110.0, -70.0),
                (-30.0, -120.0),
                (70.0, -114.0),
                (140.0, -62.0),
            ]
            .into_iter()
            .map(|(px, py)| point(px / 150.0, py / 142.5))
            .collect();
            stroke_path(
                c,
                &smooth_path(&shine, false),
                hr * 7.0 / 150.0,
                rgba(&hero.palette.hair_light, 255),
                false,
            );
        }
        HairStyle::Bob => {
            let mut pts = Vec::new();
            for (px, py) in [
                (-1.04, -0.10),
                (-1.00, -0.62),
                (-0.60, -1.02),
                (0.0, -1.14),
                (0.60, -1.02),
                (1.00, -0.62),
                (1.04, -0.10),
                (1.10, 0.34),
                (0.80, 0.30),
                (0.70, brow_line),
                (-0.70, brow_line),
                (-0.80, 0.30),
                (-1.10, 0.34),
            ] {
                pts.push(point(px, py));
            }
            c.poly(&pts, hair);
            for i in 0..pts.len() {
                c.line(pts[i], pts[(i + 1) % pts.len()], lw * 0.9, ol);
            }
        }
        HairStyle::Crew => {
            let w = hr * 1.92;
            let top = hy - hry * 1.14;
            let h = (hy + hry * brow_line) - top;
            c.rect(
                hx - w * 0.5,
                top,
                w,
                h.max(4.0),
                h * 0.28,
                hair,
                Some((ol, lw)),
            );
        }
        HairStyle::None => {}
    }
}
fn draw_mouth(c: &mut Canvas, hero: &Hero, pose: &Pose, hx: f32, my: f32, tilt: f32, xf: &Xf) {
    let pal = &hero.palette;
    let ol = rgba(&pal.outline, 255);
    let m = pose.mouth;
    let open_h = xf.v(4.0 + m.jaw * 30.0);
    let half_w = xf.v((10.0 + m.wide * 20.0) * (1.0 - m.round * 0.42));
    if m.jaw < 0.06 {
        let a = rotp(hx - half_w, my, hx, my, tilt);
        let b = rotp(hx, my + xf.v(4.0 + m.curve * 6.0), hx, my, tilt);
        let d = rotp(hx + half_w, my, hx, my, tilt);
        c.line(a, b, xf.v(5.0), ol);
        c.line(b, d, xf.v(5.0), ol);
    } else {
        let pts = [
            (hx - half_w, my - xf.v(2.0 + m.curve * 3.0)),
            (hx - half_w * 0.45, my - open_h * 0.55),
            (hx + half_w * 0.45, my - open_h * 0.55),
            (hx + half_w, my - xf.v(2.0 + m.curve * 3.0)),
            (hx + half_w * 0.55, my + open_h),
            (hx - half_w * 0.55, my + open_h),
        ];
        let rp: Vec<(f32, f32)> = pts
            .iter()
            .map(|(x, y)| rotp(*x, *y, hx, my, tilt))
            .collect();
        c.poly(&rp, rgba(&pal.mouth, 255));
        for i in 0..rp.len() {
            c.line(rp[i], rp[(i + 1) % rp.len()], xf.v(5.0), ol);
        }
        if m.jaw > 0.3 {
            let t = rotp(hx, my + open_h * 0.62, hx, my, tilt);
            c.ellipse(
                t.0,
                t.1,
                half_w * 0.45,
                open_h * 0.26,
                [232, 131, 122, 255],
                None,
            );
        }
        if m.teeth > 0.05 {
            let th = xf.v(3.0 + m.teeth * 7.0);
            let t = rotp(hx - half_w * 0.72, my - open_h * 0.5, hx, my, tilt);
            c.rect(
                t.0,
                t.1,
                half_w * 1.44,
                th,
                xf.v(3.0),
                [255, 255, 255, 255],
                Some((ol, xf.v(3.0))),
            );
        }
    }
}
pub fn draw_prop_transformed(
    c: &mut Canvas,
    prop: &Prop,
    x: f32,
    y: f32,
    scale: f32,
    rotation: f32,
    flip: bool,
) {
    if !scale.is_finite() || scale <= 0.0 || !rotation.is_finite() {
        return;
    }
    let bounds = crate::attachment::bounds(prop);
    let width = ((bounds[2] - bounds[0]) * scale + 8.0)
        .ceil()
        .clamp(1.0, 8192.0) as u32;
    let height = ((bounds[3] - bounds[1]) * scale + 8.0)
        .ceil()
        .clamp(1.0, 8192.0) as u32;
    let origin = (4.0 - bounds[0] * scale, 4.0 - bounds[1] * scale);
    let mut layer = Canvas::new(width, height, [0, 0, 0]);
    layer.px.fill(0);
    draw_prop(&mut layer, prop, origin.0, origin.1, scale);
    let (sin, cos) = rotation.sin_cos();
    let facing = if flip { -1.0 } else { 1.0 };
    let corners = [
        (0.0, 0.0),
        (width as f32, 0.0),
        (0.0, height as f32),
        (width as f32, height as f32),
    ];
    let mut bb = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    for (px, py) in corners {
        let dx = (px - origin.0) * facing;
        let dy = py - origin.1;
        let xx = x + dx * cos - dy * sin;
        let yy = y + dx * sin + dy * cos;
        bb[0] = bb[0].min(xx);
        bb[1] = bb[1].min(yy);
        bb[2] = bb[2].max(xx);
        bb[3] = bb[3].max(yy);
    }
    for py in (bb[1].floor().max(0.0) as i32)..(bb[3].ceil().min(c.h as f32) as i32) {
        for px in (bb[0].floor().max(0.0) as i32)..(bb[2].ceil().min(c.w as f32) as i32) {
            let dx = px as f32 + 0.5 - x;
            let dy = py as f32 + 0.5 - y;
            let sx = ((dx * cos + dy * sin) * facing + origin.0).floor() as i32;
            let sy = (-dx * sin + dy * cos + origin.1).floor() as i32;
            if sx >= 0 && sy >= 0 && sx < width as i32 && sy < height as i32 {
                let i = ((sy as u32 * width + sx as u32) * 4) as usize;
                c.blend(px, py, layer.px[i..i + 4].try_into().unwrap());
            }
        }
    }
}
pub fn draw_prop_scaled(c: &mut Canvas, prop: &Prop, x: f32, y: f32, scale: f32) {
    draw_prop(c, prop, x, y, scale)
}
pub fn draw_prop(c: &mut Canvas, prop: &Prop, x: f32, y: f32, scale: f32) {
    for sh in &prop.shapes {
        if let Some(image) = &sh.image {
            let layer = crate::image_asset::Layer::new(image.clone(), 0.0, 0.0, sh.w);
            let layer = crate::image_asset::Layer {
                height: sh.h,
                ..layer
            };
            crate::image_asset::draw(
                c,
                &layer,
                x + sh.x * scale,
                y + sh.y * scale,
                scale,
                scale,
                sh.rotation,
                false,
            );
            continue;
        }
        if sh.rotation.abs() > 1e-6 {
            let mut shape = sh.clone();
            shape.x = 0.0;
            shape.y = 0.0;
            shape.rotation = 0.0;
            let local = Prop {
                name: String::new(),
                shapes: vec![shape],
            };
            draw_prop_transformed(
                c,
                &local,
                x + sh.x * scale,
                y + sh.y * scale,
                scale,
                sh.rotation,
                false,
            );
            continue;
        }
        let cx = x + sh.x * scale;
        let cy = y + sh.y * scale;
        let w = sh.w * scale;
        let h = sh.h * scale;
        let fill = rgba(&sh.fill, 255);
        let stroke = if sh.line > 0.0 {
            Some((rgba(&sh.line_color, 255), sh.line * scale))
        } else {
            None
        };
        match sh.kind {
            PropKind::Rect => c.rect(cx - w * 0.5, cy - h * 0.5, w, h, 0.0, fill, stroke),
            PropKind::RoundRect => {
                c.rect(cx - w * 0.5, cy - h * 0.5, w, h, 12.0 * scale, fill, stroke)
            }
            PropKind::Ellipse => c.ellipse(cx, cy, w * 0.5, h * 0.5, fill, stroke),
            PropKind::Text => {
                let face = crate::text::Face::Jost;
                let size = h.min(h * w / crate::text::measure(&sh.label, face, h).max(1.0));
                crate::text::draw(c, &sh.label, cx, cy + size * 0.35, face, size, fill, 0.5);
            }
        }
    }
}
fn stroke_path(c: &mut Canvas, pts: &[(f32, f32)], width: f32, color: [u8; 4], closed: bool) {
    for pair in pts.windows(2) {
        c.line(pair[0], pair[1], width, color);
    }
    if closed && pts.len() > 1 {
        c.line(*pts.last().unwrap(), pts[0], width, color);
    }
}
fn rounded_outline(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let mut pts = Vec::new();
    for (cx, cy, start) in [
        (x + w - r, y + r, -90.0f32),
        (x + w - r, y + h - r, 0.0),
        (x + r, y + h - r, 90.0),
        (x + r, y + r, 180.0),
    ] {
        for i in 0..=8 {
            let a = (start + i as f32 * 11.25).to_radians();
            pts.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    pts
}
fn smooth_path(pts: &[(f32, f32)], closed: bool) -> Vec<(f32, f32)> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let count = pts.len() as isize;
    let get = |i: isize| {
        pts[if closed {
            i.rem_euclid(count)
        } else {
            i.clamp(0, count - 1)
        } as usize]
    };
    let mut out = Vec::new();
    for i in 0..if closed { count } else { count - 1 } {
        let (a, b, d, e) = (get(i - 1), get(i), get(i + 1), get(i + 2));
        for step in 0..8 {
            let t = step as f32 / 8.0;
            let v = |a: f32, b: f32, d: f32, e: f32| {
                0.5 * ((2.0 * b)
                    + (-a + d) * t
                    + (2.0 * a - 5.0 * b + 4.0 * d - e) * t * t
                    + (-a + 3.0 * b - 3.0 * d + e) * t * t * t)
            };
            out.push((v(a.0, b.0, d.0, e.0), v(a.1, b.1, d.1, e.1)));
        }
    }
    if !closed {
        out.push(*pts.last().unwrap());
    }
    out
}
fn draw_fitted_accessories(
    c: &mut Canvas,
    xf: &Xf,
    hero: &Hero,
    hx: f32,
    hy: f32,
    hr: f32,
    hry: f32,
    tilt: f32,
) {
    let fit = &hero.outfit.accessory_fit;
    let scale = fit.scale.clamp(0.2, 3.0);
    let (hx, hy) = rotp(
        hx + xf.v(fit.offset[0]),
        hy + xf.v(fit.offset[1]),
        hx,
        hy,
        tilt,
    );
    let hr = hr * scale;
    let hry = hry * scale;
    let tilt = tilt + fit.rotation;
    let local = Xf {
        s: xf.s * scale,
        ..*xf
    };
    let xf = &local;
    let pal = &hero.palette;
    if hero.glasses {
        let gy = hy - hr * (11.0 / 150.0);
        let gw = hr * (86.0 / 150.0);
        let gh = hr * (62.0 / 150.0);
        for dx in [-65.0f32 / 150.0, 65.0 / 150.0] {
            let lens: Vec<_> =
                rounded_outline(hx + hr * dx - gw * 0.5, gy - gh * 0.5, gw, gh, hr / 15.0)
                    .into_iter()
                    .map(|(px, py)| rotp(px, py, hx, hy, tilt))
                    .collect();
            c.poly(&lens, rgba(&pal.lens, 140));
            stroke_path(c, &lens, hr * 11.0 / 150.0, rgba(&pal.frame, 255), true);
        }
        let b1 = rotp(hx - hr * 0.11, gy, hx, hy, tilt);
        let b2 = rotp(hx + hr * 0.11, gy, hx, hy, tilt);
        c.line(b1, b2, xf.v(10.0), rgba(&pal.frame, 255));
        for sgn in [-1.0f32, 1.0] {
            let t1 = rotp(hx + hr * 0.72 * sgn, gy, hx, hy, tilt);
            let t2 = rotp(hx + hr * 1.00 * sgn, gy - hry * 0.10, hx, hy, tilt);
            c.line(t1, t2, xf.v(9.0), rgba(&pal.frame, 255));
        }
    }
    draw_accessory(c, xf, hero, hx, hy, hr, hry, tilt);
}
fn draw_accessory(
    c: &mut Canvas,
    xf: &Xf,
    hero: &Hero,
    hx: f32,
    hy: f32,
    hr: f32,
    hry: f32,
    tilt: f32,
) {
    use crate::parts::Slot;
    let point = |x: f32, y: f32| rotp(hx + x * hr, hy + y * hry, hx, hy, tilt);
    let ol = rgba(&hero.palette.outline, 255);
    match hero.outfit.part_id(Slot::Accessory) {
        Some("acc.hat") => {
            let pts: Vec<_> = [
                (-0.8, -0.65),
                (-0.7, -1.25),
                (0.65, -1.25),
                (0.8, -0.65),
                (1.05, -0.55),
                (-1.05, -0.55),
            ]
            .into_iter()
            .map(|(x, y)| point(x, y))
            .collect();
            c.poly(&pts, rgba(&hero.palette.shirt, 255));
            stroke_path(c, &pts, xf.v(6.0), ol, true);
            c.line(
                point(-0.77, -0.72),
                point(0.77, -0.72),
                xf.v(12.0),
                rgba(&hero.palette.shirt_dark, 255),
            );
        }
        Some("acc.headset") => {
            let arc: Vec<_> = (0..=32)
                .map(|i| {
                    let a = std::f32::consts::PI + i as f32 / 32.0 * std::f32::consts::PI;
                    point(a.cos() * 1.03, a.sin() * 1.10)
                })
                .collect();
            stroke_path(c, &arc, xf.v(15.0), ol, false);
            for side in [-1.0, 1.0] {
                let p = point(side * 0.99, 0.0);
                c.ellipse(
                    p.0,
                    p.1,
                    hr * 0.12,
                    hry * 0.25,
                    rgba(&hero.palette.frame, 255),
                    Some((ol, xf.v(4.0))),
                );
            }
            let mic = [point(1.02, 0.12), point(0.84, 0.49), point(0.38, 0.50)];
            stroke_path(c, &mic, xf.v(6.0), ol, false);
        }
        _ => {}
    }
}
fn sub(a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    (a.0 - b.0, a.1 - b.1)
}
fn mul(a: (f32, f32), k: f32) -> (f32, f32) {
    (a.0 * k, a.1 * k)
}
fn norm(a: (f32, f32)) -> (f32, f32) {
    let l = (a.0 * a.0 + a.1 * a.1).sqrt().max(1e-6);
    (a.0 / l, a.1 / l)
}
#[allow(clippy::too_many_arguments)]
fn head_bone_angle(_c: &Canvas, _xf: &Xf, hero: &crate::rig::Hero) -> f32 {
    use crate::skeleton::BoneRole;
    hero.skeleton
        .find(BoneRole::Head)
        .map(|i| hero.skeleton.bones[i].angle)
        .unwrap_or(0.0)
}
fn draw_bone_segment(
    c: &mut Canvas,
    xf: &Xf,
    sk: &crate::skeleton::Skeleton,
    hero: &crate::rig::Hero,
    lib: &crate::parts::PartLibrary,
    slot: crate::parts::Slot,
    bone: crate::skeleton::BoneRole,
    fallback: [u8; 4],
    back: bool,
    ol: [u8; 4],
    lw: f32,
) {
    use crate::parts::PartShape;
    let pal = &hero.palette;
    let Some(bid) = sk.find(bone) else { return };
    let (ax, ay) = sk.world(bid);
    let tip = sk.bone_tip_world(bid);
    let a = xf.p(ax, ay);
    let b = xf.p(tip.0, tip.1);
    let dim = |col: [u8; 4]| if back { shade(col, 0.07) } else { col };
    let part = hero
        .outfit
        .part_id(slot)
        .and_then(|id| lib.for_slot(id, slot));
    let paint = |name: &str, fb: [u8; 4]| -> [u8; 4] {
        match name {
            "skin" => rgba(&pal.skin, 255),
            "shirt" => rgba(&pal.shirt, 255),
            "shirt_dark" => rgba(&pal.shirt_dark, 255),
            "pants" => rgba(&pal.pants, 255),
            "shoe" => rgba(&pal.shoe, 255),
            "hair" => rgba(&pal.hair, 255),
            "" => fb,
            other => rgba(other, 255),
        }
    };
    let fill = part
        .map(|p| dim(paint(&p.fill, fallback)))
        .unwrap_or_else(|| dim(fallback));
    let bulk = part.map(|p| p.bulk).unwrap_or(1.0);
    if part.map(|p| p.id.as_str()) == Some("foot.shoe") {
        let angle = sk.world_angle(bid);
        let center = rotp(a.0 + xf.v(4.0), a.1 - xf.v(4.0), a.0, a.1, angle);
        let pts: Vec<_> = (0..48)
            .map(|i| {
                let rad = i as f32 / 48.0 * std::f32::consts::TAU;
                rotp(
                    center.0 + xf.v(26.0 * bulk) * rad.cos(),
                    center.1 + xf.v(14.0 * bulk) * rad.sin(),
                    center.0,
                    center.1,
                    angle,
                )
            })
            .collect();
        c.poly(&pts, fill);
        stroke_path(c, &pts, xf.v(5.0), ol, true);
        return;
    }
    if part.map(|p| p.id.as_str()) == Some("uparm.short") {
        taper(
            c,
            a,
            b,
            xf.v(24.0),
            xf.v(20.0),
            rgba(&pal.skin, 255),
            ol,
            lw,
        );
        let end = (a.0 + (b.0 - a.0) * 0.48, a.1 + (b.1 - a.1) * 0.48);
        taper(
            c,
            a,
            end,
            xf.v(30.0 * bulk),
            xf.v(26.0 * bulk),
            fill,
            ol,
            lw,
        );
        return;
    }
    match part.map(|p| &p.shape) {
        Some(PartShape::Capsule { w0, w1 }) => {
            taper(c, a, b, xf.v(w0 * bulk), xf.v(w1 * bulk), fill, ol, lw);
        }
        Some(PartShape::Cuffed { w0, w1, band }) => {
            taper(c, a, b, xf.v(w0 * bulk), xf.v(w1 * bulk), fill, ol, lw);
            let d = norm(sub(b, a));
            let p = (-d.1, d.0);
            let bc = sub(b, mul(d, xf.v(band * 0.5)));
            let hw = xf.v(w1 * 0.62);
            c.line(
                (bc.0 + p.0 * hw, bc.1 + p.1 * hw),
                (bc.0 - p.0 * hw, bc.1 - p.1 * hw),
                xf.v(band * 0.55),
                ol,
            );
        }
        Some(PartShape::Blocky { w0, w1, round }) => {
            taper(c, a, b, xf.v(w0 * bulk), xf.v(w1 * bulk), fill, ol, lw);
            c.ellipse(
                b.0,
                b.1,
                xf.v(w1 * 0.62),
                xf.v(round * 0.72),
                fill,
                Some((ol, lw)),
            );
        }
        Some(PartShape::Disc { r }) => {
            c.ellipse(
                b.0,
                b.1,
                xf.v(r * bulk),
                xf.v(r * bulk * 0.92),
                fill,
                Some((ol, lw)),
            );
            let d = norm(sub(b, a));
            let p = (-d.1, d.0);
            let ox = b.0 + p.0 * xf.v(r * 0.55) * bulk;
            let oy = b.1 + p.1 * xf.v(r * 0.55) * bulk;
            let r2 = xf.v(r * 0.42) * bulk;
            c.ellipse(ox, oy, r2, r2 * 0.88, fill, Some((ol, lw * 0.8)));
        }
        _ => {
            let bw = sk.bones[bid].width;
            if bw > 0.0 {
                taper(
                    c,
                    a,
                    b,
                    xf.v(bw * 0.5),
                    xf.v(bw * 0.42),
                    dim(fallback),
                    ol,
                    lw,
                );
            }
        }
    }
}
