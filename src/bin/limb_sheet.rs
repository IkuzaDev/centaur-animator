use anim_studio::export::Canvas;
use anim_studio::film;
use anim_studio::heroes;
use anim_studio::project::Project;
use anim_studio::rig::Pose;
use anim_studio::skeleton::BoneRole;
fn render(
    proj: &Project,
    script: &anim_studio::scene::Script,
    hero: &anim_studio::rig::Hero,
    w: u32,
    h: u32,
) -> Canvas {
    let mut p = proj.clone();
    p.heroes[0] = hero.clone();
    p.hero_placements[0].x = p.width as f32 * 0.5;
    p.hero_placements[0].y = p.height as f32 * 0.88;
    p.hero_placements[0].scale = 1.5;
    film::draw_frame(&p, script, 0.5, w, h, |_, _| Pose::default())
}
fn diff(a: &Canvas, b: &Canvas) -> (usize, Option<(u32, u32, u32, u32)>) {
    let mut n = 0;
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0u32, 0u32);
    for y in 0..a.h {
        for x in 0..a.w {
            let i = ((y * a.w + x) * 4) as usize;
            if (0..3).any(|k| (a.px[i + k] as i32 - b.px[i + k] as i32).abs() > 8) {
                n += 1;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    (n, if n > 0 { Some((x0, y0, x1, y1)) } else { None })
}
fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/limbs.png".into());
    let proj = Project::default();
    let script = proj.script.clone();
    let base_hero = heroes::mas_kacamata();
    let (w, h) = (360u32, 640u32);
    let base = render(&proj, &script, &base_hero, w, h);
    let cases: [(BoneRole, f32, &str); 6] = [
        (BoneRole::UpperArmR, 1.1, "lengan atas kanan +63°"),
        (BoneRole::LowerArmR, -1.0, "lengan bawah kanan -57°"),
        (BoneRole::ThighL, 0.7, "paha kiri +40°"),
        (BoneRole::ShinR, 1.0, "betis kanan +57°"),
        (BoneRole::Head, 0.4, "kepala +23°"),
        (BoneRole::HandL, -1.5, "tangan kiri -86°"),
    ];
    let mut frames: Vec<(Canvas, String)> = vec![(base.clone(), "dasar".to_string())];
    println!("lembar rotasi bagian tubuh ({w}x{h})");
    println!("  {:<26} {:>7}  bbox", "bagian", "px");
    let mut total_ok = 0;
    let mut total_bad = 0;
    for (role, delta, label) in cases {
        let mut h2 = base_hero.clone();
        if let Some(i) = h2.skeleton.find(role) {
            h2.skeleton.bones[i].angle += delta;
        }
        let c = render(&proj, &script, &h2, w, h);
        let (n, bb) = diff(&base, &c);
        let ok = n > 150 && n < (w * h) as usize / 2;
        if ok {
            total_ok += 1;
        } else {
            total_bad += 1;
        }
        println!(
            "  {:<26} {:>7}  {}{}",
            label,
            n,
            bb.map(|b| format!("({},{})..({},{})", b.0, b.1, b.2, b.3))
                .unwrap_or_else(|| "-".into()),
            if ok { "" } else { "   <-- PERIKSA" }
        );
        frames.push((c, label.to_string()));
    }
    let cols = frames.len() as u32;
    let gap = 6u32;
    let sw = cols * (w + gap) + gap;
    let mut strip = Canvas::new(sw, h + 26, [24, 22, 30]);
    for (i, (c, _)) in frames.iter().enumerate() {
        let ox = gap + i as u32 * (w + gap);
        for y in 0..h {
            for x in 0..w {
                let si = ((y * w + x) * 4) as usize;
                let di = (((y + 20) * sw + (ox + x)) * 4) as usize;
                strip.px[di..di + 4].copy_from_slice(&c.px[si..si + 4]);
            }
        }
    }
    match strip.to_png() {
        Ok(png) => match std::fs::write(&out, png) {
            Ok(_) => println!("\nlembar: {out}  ({sw}x{})", h + 26),
            Err(e) => println!("\ngagal menulis {out}: {e}"),
        },
        Err(e) => println!("\ngagal encode png: {e}"),
    }
    println!("{total_ok} bagian bergerak wajar, {total_bad} perlu diperiksa");
    if total_bad > 0 {
        std::process::exit(1);
    }
}
