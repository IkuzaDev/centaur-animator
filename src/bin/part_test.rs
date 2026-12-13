use anim_studio::bodyparts::{self, BonePose};
use anim_studio::skeleton::{BoneRole, Skeleton};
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
    let sk = Skeleton::default();
    let tol = 8.0 / 0.42;
    let mut wrong = Vec::new();
    for (role, name) in [
        (BoneRole::Head, "kepala"),
        (BoneRole::Torso, "badan"),
        (BoneRole::UpperArmR, "lengan atas kanan"),
        (BoneRole::LowerArmR, "lengan bawah kanan"),
        (BoneRole::ThighR, "paha kanan"),
        (BoneRole::ShinR, "betis kanan"),
        (BoneRole::FootR, "kaki kanan"),
    ] {
        let want = sk.find(role).unwrap();
        let (ax, ay) = sk.world(want);
        let (bx, by) = sk.bone_tip_world(want);
        let mx = (ax + bx) * 0.5;
        let my = (ay + by) * 0.5;
        match bodyparts::pick_bone(&sk, mx, my, tol) {
            Some(got) if got == want => {}
            Some(got) => wrong.push(format!("{name} → {}", sk.bones[got].role.label())),
            None => wrong.push(format!("{name} → tidak kena")),
        }
    }
    check!(
        "tiap bagian bisa dipilih di titik tengahnya",
        wrong.is_empty(),
        if wrong.is_empty() {
            "7 bagian tepat".to_string()
        } else {
            wrong.join(", ")
        }
    );
    let head = sk.find(BoneRole::Head).unwrap();
    let (hx, hy) = sk.world(head);
    let edge = (hx + 120.0, hy);
    let got = bodyparts::pick_bone(&sk, edge.0, edge.1, tol);
    check!(
        "klik di tepi kepala tetap memilih kepala",
        got == Some(head),
        format!("{:?}", got.map(|i| sk.bones[i].role.label()))
    );
    check!(
        "klik jauh di luar = tidak ada",
        bodyparts::pick_bone(&sk, 900.0, 900.0, tol).is_none(),
        "tidak kena".to_string()
    );
    let arm = sk.find(BoneRole::UpperArmR).unwrap();
    let (ax, ay) = sk.world(arm);
    let a = bodyparts::aim_angle(&sk, arm, ax + 100.0, ay);
    let deg = a.to_degrees();
    let want = 90.0;
    check!(
        "aim ke kanan = +90°",
        (deg - want).abs() < 8.0,
        format!("{deg:.1}° (harap ~{want}°)")
    );
    let up = bodyparts::aim_angle(&sk, arm, ax, ay - 100.0);
    check!(
        "aim ke atas = 0°",
        up.to_degrees().abs() < 8.0,
        format!("{:.1}°", up.to_degrees())
    );
    let fore = sk.find(BoneRole::LowerArmR).unwrap();
    let mut sk2 = sk.clone();
    let before = sk2.world(fore);
    sk2.bones[arm].angle += 0.8;
    let after = sk2.world(fore);
    let moved = ((after.0 - before.0).powi(2) + (after.1 - before.1).powi(2)).sqrt();
    check!(
        "putar lengan atas menggeser lengan bawah",
        moved > 20.0,
        format!("ujung lengan bawah bergeser {moved:.0} unit")
    );
    let mut bp = BonePose::default();
    bp.set(BoneRole::UpperArmR, 0.75);
    bp.set(BoneRole::Head, -0.2);
    let json = serde_json::to_string(&bp).unwrap();
    let back: BonePose = serde_json::from_str(&json).unwrap();
    check!(
        "pose per-tulang bolak-balik JSON",
        back == bp && bp.get(BoneRole::UpperArmR) == 0.75,
        json.clone()
    );
    check!(
        "kunci stabil, bukan label UI",
        json.contains("upperarm_r") && !json.contains("lengan"),
        "kunci ASCII".to_string()
    );
    let mut sk3 = sk.clone();
    back.apply(&mut sk3);
    check!(
        "apply menulis sudut ke kerangka",
        (sk3.bones[arm].angle - 0.75).abs() < 1e-5,
        format!("{:.2} rad", sk3.bones[arm].angle)
    );
    let mut bp2 = bp.clone();
    bp2.set(BoneRole::UpperArmR, 0.0);
    check!(
        "set 0 menghapus channel",
        !bp2.angles.contains_key("upperarm_r") && bp2.angles.contains_key("head"),
        format!("sisa {} channel", bp2.angles.len())
    );
    check!(
        "pemetaan tulang → slot",
        bodyparts::slots_for(BoneRole::LowerArmR).len() == 1
            && bodyparts::slots_for(BoneRole::Head).len() == 3,
        format!("kepala {} slot", bodyparts::slots_for(BoneRole::Head).len())
    );
    let posable = sk.bones.iter().filter(|b| bodyparts::is_posable(b)).count();
    check!(
        "tulang yang bisa dipose",
        posable >= 14,
        format!("{posable} tulang dari {}", sk.bones.len())
    );
    let torso_y = sk.world(sk.find(BoneRole::Torso).unwrap()).1;
    let mut bad_arms = Vec::new();
    for role in [
        BoneRole::UpperArmL,
        BoneRole::UpperArmR,
        BoneRole::LowerArmL,
        BoneRole::LowerArmR,
        BoneRole::HandL,
        BoneRole::HandR,
    ] {
        let i = sk.find(role).unwrap();
        let (_hx, hy) = sk.world(i);
        let (_tx, ty) = sk.bone_tip_world(i);
        if ty <= hy {
            bad_arms.push(format!("{} naik ({:.0}→{:.0})", role.lang_key(), hy, ty));
        }
        if hy < -400.0 || ty < -400.0 {
            bad_arms.push(format!("{} di kepala (y={:.0})", role.lang_key(), ty));
        }
    }
    check!(
        "lengan menggantung ke bawah, bukan ke kepala",
        bad_arms.is_empty(),
        if bad_arms.is_empty() {
            format!("6 sendi turun · badan y={torso_y:.0}")
        } else {
            bad_arms.join(", ")
        }
    );
    let head_c = sk.world(sk.find(BoneRole::Head).unwrap());
    let mut inside = Vec::new();
    for role in [BoneRole::HandL, BoneRole::HandR] {
        let i = sk.find(role).unwrap();
        let (hx, hy) = sk.world(i);
        let d = ((hx - head_c.0).powi(2) + (hy - head_c.1).powi(2)).sqrt();
        if d < 165.0 {
            inside.push(format!(
                "{} hanya {d:.0} dari pusat kepala",
                role.lang_key()
            ));
        }
    }
    check!(
        "tangan di luar siluet kepala",
        inside.is_empty(),
        if inside.is_empty() {
            "kedua tangan jelas".to_string()
        } else {
            inside.join(", ")
        }
    );
    println!("\n{ok} pass, {fail} fail");
    if fail > 0 {
        std::process::exit(1);
    }
}
