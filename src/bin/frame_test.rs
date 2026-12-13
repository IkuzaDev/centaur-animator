use anim_studio::keyframe::{Interp, Key2};
use anim_studio::placement;
use anim_studio::project::{HeroPlacement, Project};
use anim_studio::rig::{Limb, Pose};
fn frame_time(i: usize, fps: f32) -> f32 {
    i as f32 / fps.max(1.0)
}
fn frame_at(t: f32, fps: f32) -> usize {
    (t * fps.max(1.0)).round().max(0.0) as usize
}
fn requantise(keys: &mut [Key2], fps: f32) {
    for (i, k) in keys.iter_mut().enumerate() {
        k.t = frame_time(i, fps);
    }
}
fn insert_frame(
    keys: &mut Vec<Key2>,
    index: usize,
    fps: f32,
    live: &Pose,
    preset: &Pose,
    expression: usize,
) -> usize {
    let at = index.min(keys.len());
    let mut k = Key2::capture(frame_time(at, fps), expression, preset, live);
    k.interp = Interp::Step;
    keys.insert(at, k);
    requantise(keys, fps);
    at
}
fn main() {
    let mut ok = 0u32;
    let mut fail = 0u32;
    macro_rules! check {
        ($name:expr, $cond:expr, $detail:expr) => {{
            if $cond {
                ok += 1;
                println!("  PASS {}: {}", $name, $detail);
            } else {
                fail += 1;
                println!("  FAIL {}: {}", $name, $detail);
            }
        }};
    }
    let fps = 30.0f32;
    let preset = Pose::default();
    let mut worst = 0.0f32;
    for i in 0..60usize {
        let t = frame_time(i, fps);
        worst = worst.max((t * fps - i as f32).abs());
    }
    check!(
        "waktu frame = i/fps",
        worst < 1e-4,
        format!("galat maks {worst:.6}")
    );
    for (t, want) in [
        (0.0f32, 0usize),
        (0.0167, 1),
        (0.5, 15),
        (1.0, 30),
        (0.48, 14),
    ] {
        let got = frame_at(t, fps);
        if got != want {
            check!(
                "snap scrub",
                false,
                format!("t={t} → {got}, harusnya {want}")
            );
            break;
        }
        if want == 14 {
            check!("snap scrub", true, "t=0,48 → frame 14".to_string());
        }
    }
    let mut keys: Vec<Key2> = Vec::new();
    check!(
        "tanpa frame = kosong",
        keys.is_empty(),
        "0 gambar".to_string()
    );
    let mut live = Pose::default();
    for i in 0..5 {
        live.arm_front = Limb {
            upper: -0.3 - i as f32 * 0.2,
            lower: -0.4,
        };
        let end = keys.len();
        insert_frame(&mut keys, end, fps, &live, &preset, 0);
    }
    let contiguous = keys
        .iter()
        .enumerate()
        .all(|(i, k)| (k.t - frame_time(i, fps)).abs() < 1e-5);
    check!(
        "5 frame ditambah, indeks rapat",
        keys.len() == 5 && contiguous,
        format!(
            "{} gambar · t = {:?}",
            keys.len(),
            keys.iter()
                .map(|k| (k.t * fps).round() as i32)
                .collect::<Vec<_>>()
        )
    );
    check!(
        "frame baru = kaku (Step)",
        keys.iter().all(|k| k.interp == Interp::Step),
        format!(
            "{} dari {}",
            keys.iter().filter(|k| k.interp == Interp::Step).count(),
            keys.len()
        )
    );
    let before: Vec<f32> = keys.iter().map(|k| k.t).collect();
    let mid = insert_frame(&mut keys, 2, fps, &live, &preset, 0);
    let after_ok = keys
        .iter()
        .enumerate()
        .all(|(i, k)| (k.t - frame_time(i, fps)).abs() < 1e-5);
    check!(
        "sisip di tengah menggeser & menomori ulang",
        mid == 2 && keys.len() == 6 && after_ok,
        format!("{} → {} gambar", before.len(), keys.len())
    );
    keys.remove(1);
    requantise(&mut keys, fps);
    let after_del = keys
        .iter()
        .enumerate()
        .all(|(i, k)| (k.t - frame_time(i, fps)).abs() < 1e-5);
    check!(
        "hapus frame menomori ulang",
        keys.len() == 5 && after_del,
        format!("{} gambar", keys.len())
    );
    let first_locked = keys[0].locked_count();
    check!(
        "isi frame tidak rusak saat menomori ulang",
        first_locked > 0,
        format!("frame 0 punya {first_locked} channel")
    );
    let mut proj = Project::default();
    proj.hero_placements.clear();
    proj.prop_placements.clear();
    for n in 1..=5 {
        let (x, y, free) = placement::find_hero_slot(&proj);
        proj.hero_placements.push(HeroPlacement {
            hero_index: 0,
            x,
            y,
            scale: 1.16,
            flip: false,
            visible: true,
        });
        check!(
            format!("hero {n} dapat slot bebas").as_str(),
            free,
            format!("({:.0}, {:.0})", x, y)
        );
    }
    let boxes: Vec<placement::Box2> = proj
        .hero_placements
        .iter()
        .map(placement::hero_box)
        .collect();
    let mut worst_overlap = f32::MIN;
    let mut pairs = 0;
    for i in 0..boxes.len() {
        for j in (i + 1)..boxes.len() {
            let a = boxes[i];
            let b = boxes[j];
            let ox = (a.2.min(b.2) - a.0.max(b.0)).max(0.0);
            let oy = (a.3.min(b.3) - a.1.max(b.1)).max(0.0);
            worst_overlap = worst_overlap.max(ox * oy);
            pairs += 1;
        }
    }
    check!(
        "tidak ada hero bertumpuk",
        worst_overlap <= 0.0,
        format!("{pairs} pasang diperiksa, tumpang-tindih maks {worst_overlap:.0} unit²")
    );
    let w = proj.width as f32;
    let h = proj.height as f32;
    let all_inside = boxes
        .iter()
        .all(|b| b.0 >= -60.0 && b.2 <= w + 60.0 && b.1 >= -60.0 && b.3 <= h + 60.0);
    check!(
        "semua hero di dalam kanvas",
        all_inside,
        format!("kanvas {w}x{h}")
    );
    let mut props_ok = true;
    for _ in 0..3 {
        let (px, py, free) = placement::find_prop_slot(&proj);
        if !free {
            props_ok = false;
        }
        proj.prop_placements
            .push(anim_studio::project::PropPlacement {
                prop_index: 0,
                x: px,
                y: py,
                scale: 1.0,
                rotation: 0.0,
                visible: true,
                t_in: 0.0,
                t_out: 10.0,
            });
    }
    check!(
        "properti juga dapat slot bebas",
        props_ok,
        format!("{} properti", proj.prop_placements.len())
    );
    println!("\n{ok} pass, {fail} fail");
    if fail > 0 {
        std::process::exit(1);
    }
}
