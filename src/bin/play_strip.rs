use anim_studio::export::Canvas;
use anim_studio::film;
use anim_studio::heroes;
use anim_studio::keyframe::{self, Interp, Key2};
use anim_studio::project::Project;
use anim_studio::rig::Pose;
use anim_studio::skeleton::BoneRole;
fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/play.png".into());
    let fps = 30.0f32;
    let (w, h) = (300u32, 520u32);
    let mut proj = Project::default();
    proj.hero_placements[0].x = proj.width as f32 * 0.5;
    proj.hero_placements[0].y = proj.height as f32 * 0.88;
    proj.hero_placements[0].scale = 1.45;
    let script = proj.script.clone();
    let hero = heroes::mas_kacamata();
    let mut keys: Vec<Key2> = Vec::new();
    for i in 0..6 {
        let mut k = Key2::new(i as f32 / fps, 0);
        k.interp = Interp::Step;
        let angle = -0.27 + i as f32 * 0.34;
        k.bones.set(BoneRole::UpperArmR, angle);
        k.bones.set(BoneRole::LowerArmR, -0.07 + i as f32 * 0.12);
        keys.push(k);
    }
    println!("strip flipbook: {} frame, lengan berputar", keys.len());
    println!("  {:<6} {:>8} {:>8}  bbox", "frame", "arm", "px Δ");
    let mut canvases: Vec<Canvas> = Vec::new();
    let mut prev: Option<Canvas> = None;
    let mut all_ok = true;
    for (i, k) in keys.iter().enumerate() {
        let t = k.t;
        let sk = keyframe::sample_skeleton(&keys, &hero.skeleton, t).unwrap();
        let arm = sk
            .find(BoneRole::UpperArmR)
            .map(|b| sk.bones[b].angle)
            .unwrap_or(0.0);
        let c = film::draw_frame_sk(
            &proj,
            &script,
            t,
            w,
            h,
            |_, _| Pose::default(),
            |_| Some(sk.clone()),
        );
        let mut n = 0;
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0u32, 0u32);
        if let Some(p) = &prev {
            for y in 0..h {
                for x in 0..w {
                    let idx = ((y * w + x) * 4) as usize;
                    if (0..3).any(|c2| (p.px[idx + c2] as i32 - c.px[idx + c2] as i32).abs() > 8) {
                        n += 1;
                        x0 = x0.min(x);
                        y0 = y0.min(y);
                        x1 = x1.max(x);
                        y1 = y1.max(y);
                    }
                }
            }
        }
        let bb = if n > 0 {
            format!("({x0},{y0})..({x1},{y1})")
        } else {
            "-".into()
        };
        if i > 0 && n < 200 {
            all_ok = false;
            println!("  {i:<6} {arm:>7.2}° {n:>7}  {bb}   <-- TIDAK BERGERAK");
        } else {
            println!("  {i:<6} {arm:>7.2}° {n:>7}  {bb}");
        }
        canvases.push(c.clone());
        prev = Some(c);
    }
    let gap = 6u32;
    let sw = canvases.len() as u32 * (w + gap) + gap;
    let mut strip = Canvas::new(sw, h + 24, [24, 22, 30]);
    for (i, c) in canvases.iter().enumerate() {
        let ox = gap + i as u32 * (w + gap);
        for y in 0..h {
            for x in 0..w {
                let si = ((y * w + x) * 4) as usize;
                let di = (((y + 18) * sw + (ox + x)) * 4) as usize;
                strip.px[di..di + 4].copy_from_slice(&c.px[si..si + 4]);
            }
        }
    }
    match strip
        .to_png()
        .map_err(|e| e.to_string())
        .and_then(|png| std::fs::write(&out, png).map_err(|e| e.to_string()))
    {
        Ok(_) => println!("\nstrip: {out}  ({sw}x{})", h + 24),
        Err(e) => println!("\ngagal: {e}"),
    }
    println!(
        "{}",
        if all_ok {
            "setiap frame berbeda — flipbook berjalan"
        } else {
            "ADA FRAME YANG TIDAK BERGERAK"
        }
    );
    if !all_ok {
        std::process::exit(1);
    }
}
