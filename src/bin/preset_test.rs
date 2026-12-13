use anim_studio::preset::{self, PresetKind};
use anim_studio::rig::{Hero, Limb, Pose, Prop};
fn main() {
    let tmp = std::env::temp_dir().join("anim-studio-preset-test");
    std::fs::create_dir_all(&tmp).expect("tmp dir");
    std::env::set_var("ANIM_STUDIO_PRESETS", &tmp);
    println!("preset root = {}", preset::preset_root().display());
    let mut ok = 0;
    let mut fail = 0;
    let mut check = |name: &str, cond: bool, detail: String| {
        if cond {
            ok += 1;
            println!("  PASS {name}: {detail}");
        } else {
            fail += 1;
            println!("  FAIL {name}: {detail}");
        }
    };
    let mut hero = Hero::default();
    hero.name = "Test Hero".into();
    hero.proportions.upper_arm = 61.0;
    hero.palette.shirt = "#123456".into();
    let p = preset::save_hero("Test_Hero", &hero).expect("save hero");
    let back = preset::load_hero(&p).expect("load hero");
    check(
        "hero",
        back.name == hero.name
            && (back.proportions.upper_arm - 61.0).abs() < 1e-6
            && back.palette.shirt == "#123456",
        format!(
            "{} expr, {} bytes",
            back.expressions.len(),
            std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0)
        ),
    );
    let mut prop = Prop::default();
    prop.name = "Test Prop".into();
    prop.shapes.push(anim_studio::rig::PropShape {
        image: None,
        kind: anim_studio::rig::PropKind::Ellipse,
        x: 40.0,
        y: -20.0,
        w: 300.0,
        h: 120.0,
        fill: "#AABBCC".into(),
        line: 7.0,
        line_color: "#000000".into(),
        rotation: 0.0,
        label: "HI".into(),
    });
    let p = preset::save_prop("Test_Prop", &prop).expect("save prop");
    let back = preset::load_prop(&p).expect("load prop");
    check(
        "prop",
        back.shapes.len() == 2 && back.shapes[1].fill == "#AABBCC",
        format!("{} shapes", back.shapes.len()),
    );
    let pose = Pose {
        arm_front: Limb {
            upper: -0.62,
            lower: -0.71,
        },
        arm_back: Limb {
            upper: 2.55,
            lower: 2.71,
        },
        leg_front: anim_studio::rig::Leg {
            hip: 0.33,
            knee: 0.77,
        },
        leg_back: anim_studio::rig::Leg {
            hip: -0.21,
            knee: 0.12,
        },
        spine_lean: 0.14,
        spine_twist: -0.42,
        head_turn: 0.31,
        brow: 0.72,
        ..Pose::default()
    };
    let p = preset::save_pose("Test_Pose", pose).expect("save pose");
    let back = preset::load_pose(&p).expect("load pose");
    let body_ok = (back.arm_front.upper + 0.62).abs() < 1e-6
        && (back.leg_front.knee - 0.77).abs() < 1e-6
        && (back.spine_twist + 0.42).abs() < 1e-6
        && (back.head_turn - 0.31).abs() < 1e-6;
    check(
        "pose",
        body_ok,
        format!(
            "arm {:.2} leg {:.2} spine {:.2}",
            back.arm_front.upper, back.leg_front.knee, back.spine_twist
        ),
    );
    let e = anim_studio::rig::Expression {
        name: "Test Expr".into(),
        brow: 0.9,
        eye: 1.15,
        curve: -0.3,
        blush: 0.8,
        arc: anim_studio::rig::EyeArc::Smirk,
        tilt: 0.07,
    };
    let p = preset::save_expression("Test_Expr", &e).expect("save expr");
    let back = preset::load_expression(&p).expect("load expr");
    check(
        "expression",
        back.arc == anim_studio::rig::EyeArc::Smirk && (back.brow - 0.9).abs() < 1e-6,
        back.name.clone(),
    );
    let list = preset::list(PresetKind::Pose);
    check(
        "list",
        !list.is_empty(),
        format!("{} pose tersimpan", list.len()),
    );
    let bad = tmp.join("poses").join("rusak.json");
    std::fs::write(&bad, "{not json").expect("write bad");
    check(
        "korup ditolak",
        preset::load_pose(&bad).is_err(),
        "error rapi, bukan panic".into(),
    );
    std::fs::remove_dir_all(tmp.join("heroes")).ok();
    std::fs::remove_dir_all(tmp.join("poses")).ok();
    let n = preset::seed_defaults().expect("seed");
    let np = preset::list(PresetKind::Pose).len();
    check(
        "seed bawaan",
        n >= 3 && np >= 5,
        format!("{n} preset dibuat, {np} pose"),
    );
    let s = preset::safe_stem("../../etc/passwd");
    check(
        "nama aman",
        !s.contains('/') && !s.contains(".."),
        format!("'{s}'"),
    );
    println!("\n{ok} pass, {fail} fail");
    if fail > 0 {
        std::process::exit(1);
    }
}
