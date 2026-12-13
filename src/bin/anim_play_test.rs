use anim_studio::bodyparts::BonePose;
use anim_studio::export::Canvas;
use anim_studio::film;
use anim_studio::heroes;
use anim_studio::keyframe::{self, Interp, Key2};
use anim_studio::project::Project;
use anim_studio::rig::Pose;
use anim_studio::skeleton::BoneRole;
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
    let fps = 30.0f32;
    let base_hero = heroes::mas_kacamata();
    let mut k = Key2::new(0.0, 0);
    let mut bp = BonePose::default();
    bp.set(BoneRole::UpperArmR, 0.9);
    k.bones = bp.clone();
    check!(
        "key menyimpan angle tulang",
        !k.bones.is_empty() && k.bones.get(BoneRole::UpperArmR) == 0.9,
        format!("{} tulang", k.bones.angles.len())
    );
    check!(
        "locked_count menghitung tulang",
        k.locked_count() >= 1,
        format!("{} channel", k.locked_count())
    );
    let mut k0 = Key2::new(0.0, 0);
    k0.interp = Interp::Step;
    k0.bones.set(BoneRole::UpperArmR, -0.27);
    let mut k1 = Key2::new(frame_t(1, fps), 0);
    k1.interp = Interp::Step;
    k1.bones.set(BoneRole::UpperArmR, 1.2);
    let keys = vec![k0.clone(), k1.clone()];
    let sk0 = keyframe::sample_skeleton(&keys, &base_hero.skeleton, 0.0).unwrap();
    let sk1 = keyframe::sample_skeleton(&keys, &base_hero.skeleton, frame_t(1, fps)).unwrap();
    let arm0 = sk0
        .find(BoneRole::UpperArmR)
        .map(|i| sk0.bones[i].angle)
        .unwrap_or(0.0);
    let arm1 = sk1
        .find(BoneRole::UpperArmR)
        .map(|i| sk1.bones[i].angle)
        .unwrap_or(0.0);
    check!(
        "dua frame punya sudut lengan berbeda",
        (arm1 - arm0).abs() > 1.0,
        format!("{arm0:.2} rad vs {arm1:.2} rad")
    );
    let proj = Project::default();
    let script = proj.script.clone();
    let c0 = film::draw_frame_sk(
        &proj,
        &script,
        0.5,
        300,
        520,
        |_, _| Pose::default(),
        |_| Some(sk0.clone()),
    );
    let c1 = film::draw_frame_sk(
        &proj,
        &script,
        0.5,
        300,
        520,
        |_, _| Pose::default(),
        |_| Some(sk1.clone()),
    );
    let n = px_diff(&c0, &c1);
    check!(
        "piksel berbeda antar frame",
        n > 300,
        format!("{n} px beda")
    );
    let same0 = film::draw_frame_sk(
        &proj,
        &script,
        0.5,
        300,
        520,
        |_, _| Pose::default(),
        |_| Some(base_hero.skeleton.clone()),
    );
    let same1 = film::draw_frame_sk(
        &proj,
        &script,
        0.5,
        300,
        520,
        |_, _| Pose::default(),
        |_| Some(base_hero.skeleton.clone()),
    );
    let n_same = px_diff(&same0, &same1);
    check!(
        "tanpa override skeleton = gambar sama",
        n_same == 0,
        format!("{n_same} px (kontrol negatif)")
    );
    let mid =
        keyframe::sample_skeleton(&keys, &base_hero.skeleton, frame_t(1, fps) * 0.99).unwrap();
    let mid_arm = mid
        .find(BoneRole::UpperArmR)
        .map(|i| mid.bones[i].angle)
        .unwrap_or(0.0);
    check!(
        "Step: frame 0 bertahan sampai frame 1",
        (mid_arm - arm0).abs() < 1e-4,
        format!("{mid_arm:.3} rad (frame 0 = {arm0:.3})")
    );
    let mut s0 = k0.clone();
    s0.interp = Interp::Smooth;
    let mut s1 = k1.clone();
    s1.interp = Interp::Smooth;
    let sk_smooth = vec![s0, s1];
    let half =
        keyframe::sample_skeleton(&sk_smooth, &base_hero.skeleton, frame_t(1, fps) * 0.5).unwrap();
    let half_arm = half
        .find(BoneRole::UpperArmR)
        .map(|i| half.bones[i].angle)
        .unwrap_or(0.0);
    check!(
        "halus: frame tengah di antara keduanya",
        half_arm > arm0 + 0.2 && half_arm < arm1 - 0.2,
        format!("{half_arm:.2} rad di antara {arm0:.2} dan {arm1:.2}")
    );
    let mut posed = base_hero.clone();
    if let Some(i) = posed.skeleton.find(BoneRole::ThighL) {
        posed.skeleton.bones[i].angle = 0.55;
    }
    let mut kk = Key2::new(0.0, 0);
    kk.capture_bones(&posed);
    check!(
        "capture_bones merekam kerangka nyata",
        kk.bones.get(BoneRole::ThighL) > 0.5,
        format!("ThighL = {:.2} rad", kk.bones.get(BoneRole::ThighL))
    );
    let json = serde_json::to_string(&kk).unwrap();
    let back: Key2 = serde_json::from_str(&json).unwrap();
    check!(
        "tulang selamat lewat JSON",
        back.bones.get(BoneRole::ThighL) == kk.bones.get(BoneRole::ThighL),
        format!("{:.2} rad", back.bones.get(BoneRole::ThighL))
    );
    println!("\n{ok} pass, {fail} fail");
    if fail > 0 {
        std::process::exit(1);
    }
}
fn frame_t(i: usize, fps: f32) -> f32 {
    i as f32 / fps.max(1.0)
}
