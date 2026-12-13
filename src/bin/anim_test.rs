use anim_studio::export::Canvas;
use anim_studio::film;
use anim_studio::heroes;
use anim_studio::keyframe::{self, Interp, Key2};
use anim_studio::parts::Slot;
use anim_studio::project::Project;
use anim_studio::rig::{Limb, Pose};
fn pose_diff(a: &Pose, b: &Pose) -> f32 {
    (a.arm_front.upper - b.arm_front.upper).abs()
        + (a.arm_front.lower - b.arm_front.lower).abs()
        + (a.head_turn - b.head_turn).abs()
        + (a.brow - b.brow).abs()
        + (a.mouth.curve - b.mouth.curve).abs()
        + (a.spine_lean - b.spine_lean).abs()
}
fn px_diff(a: &Canvas, b: &Canvas) -> usize {
    let mut n = 0;
    for i in (0..a.px.len().min(b.px.len())).step_by(4) {
        if (0..3).any(|k| (a.px[i + k] as i32 - b.px[i + k] as i32).abs() > 8) {
            n += 1;
        }
    }
    n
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
    let preset = Pose::default();
    let preset_of = |_i: usize| preset;
    check!(
        "track kosong",
        keyframe::sample(&[], preset_of, 1.0).is_none(),
        "tidak ada pose".to_string()
    );
    let mut a = Key2::new(0.0, 0);
    a.arm_front = Some([-1.4, -1.5]);
    let mut b = Key2::new(1.0, 0);
    b.arm_front = Some([0.9, 1.1]);
    b.head_turn = Some(0.4);
    let keys = vec![a.clone(), b.clone()];
    let p0 = keyframe::sample(&keys, preset_of, 0.0).unwrap();
    let p1 = keyframe::sample(&keys, preset_of, 1.0).unwrap();
    let mid = keyframe::sample(&keys, preset_of, 0.5).unwrap();
    check!(
        "pose awal",
        (p0.arm_front.upper + 1.4).abs() < 1e-4,
        format!("arm {:.2}", p0.arm_front.upper)
    );
    check!(
        "pose akhir",
        (p1.arm_front.upper - 0.9).abs() < 1e-4,
        format!("arm {:.2}", p1.arm_front.upper)
    );
    check!(
        "tengah berbeda dari kedua ujung",
        pose_diff(&mid, &p0) > 0.3 && pose_diff(&mid, &p1) > 0.3,
        format!(
            "beda {:.2} / {:.2}",
            pose_diff(&mid, &p0),
            pose_diff(&mid, &p1)
        )
    );
    let mut proj = Project::default();
    proj.duration = 2.0;
    let script = proj.script.clone();
    let render_at =
        |p: &Pose| -> Canvas { film::draw_frame(&proj, &script, 1.0, 270, 480, |_pi, _t| *p) };
    let ca = render_at(&p0);
    let cb = render_at(&p1);
    let cm = render_at(&mid);
    let na = px_diff(&ca, &cb);
    check!(
        "piksel bergerak antar key",
        na > 300,
        format!("{na} px beda antara pose awal & akhir")
    );
    check!(
        "frame tengah bukan duplikat",
        px_diff(&ca, &cm) > 100 && px_diff(&cb, &cm) > 100,
        format!("{} / {} px", px_diff(&ca, &cm), px_diff(&cb, &cm))
    );
    let mut bs = b.clone();
    bs.interp = Interp::Step;
    let ks = vec![a.clone(), bs];
    let s_mid = keyframe::sample(&ks, preset_of, 0.99).unwrap();
    check!(
        "Step = frame-by-frame murni",
        (s_mid.arm_front.upper + 1.4).abs() < 1e-4,
        format!("di t=0.99 masih pose awal ({:.2})", s_mid.arm_front.upper)
    );
    let mut bp = b.clone();
    bp.interp = Interp::Pop;
    let kp = vec![a.clone(), bp];
    let mut maxv = f32::MIN;
    for i in 0..=100 {
        let t = i as f32 / 100.0;
        let p = keyframe::sample(&kp, preset_of, t).unwrap();
        maxv = maxv.max(p.arm_front.upper);
    }
    check!(
        "Pop melewati target",
        maxv > 0.9 + 0.01,
        format!("puncak {maxv:.3} vs target 0.900")
    );
    let mut order = vec![Key2::new(2.0, 0), Key2::new(0.0, 0)];
    keyframe::upsert(&mut order, Key2::new(1.0, 0), 0.01);
    let sorted = order.windows(2).all(|w| w[0].t <= w[1].t);
    check!(
        "key terurut",
        sorted && order.len() == 3,
        format!("{:?}", order.iter().map(|k| k.t).collect::<Vec<_>>())
    );
    let h = heroes::mas_kacamata();
    let dp = &h.proportions;
    let prop_ok = (dp.head_r - 150.0).abs() < 1e-4
        && (dp.head_y + 470.0).abs() < 1e-4
        && (dp.upper_arm - 46.0).abs() < 1e-4
        && (dp.fore_arm - 42.0).abs() < 1e-4
        && (dp.thigh - 70.0).abs() < 1e-4
        && (dp.shin - 66.0).abs() < 1e-4
        && (dp.shoulder_x - 60.0).abs() < 1e-4
        && (dp.torso_w - 72.0).abs() < 1e-4;
    check!(
        "preset Mas Kacamata sesuai DIMS",
        prop_ok,
        format!(
            "headR {} arm {}+{} leg {}+{}",
            dp.head_r, dp.upper_arm, dp.fore_arm, dp.thigh, dp.shin
        )
    );
    check!(
        "palet sesuai RIG_C",
        h.palette.shirt == "#E39A2D" && h.palette.pants == "#5B6B8C" && h.palette.skin == "#E2A97E",
        format!(
            "sweater {} · pants {} · skin {}",
            h.palette.shirt, h.palette.pants, h.palette.skin
        )
    );
    check!(
        "outfit lengkap",
        h.outfit.part_id(Slot::Torso) == Some("torso.sweater")
            && h.outfit.part_id(Slot::Accessory) == Some("acc.glasses")
            && h.glasses,
        format!(
            "{} slot terisi",
            h.outfit.slots.iter().filter(|(_, i)| !i.is_empty()).count()
        )
    );
    check!(
        "6 ekspresi",
        h.expressions.len() == 6,
        format!("{}", h.expressions.len())
    );
    let mut copy = heroes::mas_kacamata();
    copy.proportions.head_r = 200.0;
    copy.palette.shirt = "#000000".into();
    let fresh = heroes::mas_kacamata();
    check!(
        "preset bisa diubah tanpa merusak aslinya",
        (copy.proportions.head_r - 200.0).abs() < 1e-4
            && (fresh.proportions.head_r - 150.0).abs() < 1e-4,
        format!(
            "copy {} vs asli {}",
            copy.proportions.head_r, fresh.proportions.head_r
        )
    );
    let lib = anim_studio::parts::PartLibrary::default();
    let missing = heroes::validate(&lib);
    check!(
        "semua bagian preset ada di pustaka",
        missing.is_empty(),
        if missing.is_empty() {
            "lengkap".into()
        } else {
            missing.join(", ")
        }
    );
    let preset_pose = Pose::default();
    let mut live = preset_pose;
    live.arm_front = Limb {
        upper: 0.7,
        lower: 0.8,
    };
    let cap = Key2::capture(0.5, 0, &preset_pose, &live);
    check!(
        "capture hanya merekam channel yang berubah",
        cap.locked_count() == 1 && cap.arm_front.is_some(),
        format!("{} channel terkunci", cap.locked_count())
    );
    println!("\n{ok} pass, {fail} fail");
    if fail > 0 {
        std::process::exit(1);
    }
}
