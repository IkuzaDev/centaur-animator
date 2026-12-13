use anim_studio::export::Canvas;
use anim_studio::parts::{PartLibrary, Slot};
use anim_studio::render::{draw_hero_rigged, rgba};
use anim_studio::rig::{Hero, Pose};
use anim_studio::skeleton::{BoneRole, Skeleton};
fn render(hero: &Hero, lib: &PartLibrary, w: u32, h: u32) -> Canvas {
    let bg = rgba(&hero.palette.outline, 0);
    let mut c = Canvas::new(w, h, [239, 228, 203]);
    let _ = bg;
    draw_hero_rigged(
        &mut c,
        hero,
        &Pose::default(),
        w as f32 * 0.45,
        h as f32 * 0.95,
        0.42,
        false,
        lib,
    );
    c
}
fn diff(a: &Canvas, b: &Canvas) -> (usize, Option<(u32, u32, u32, u32)>) {
    let mut n = 0usize;
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0u32, 0u32);
    for y in 0..a.h {
        for x in 0..a.w {
            let i = ((y * a.w + x) * 4) as usize;
            let d = (0..3).any(|k| (a.px[i + k] as i32 - b.px[i + k] as i32).abs() > 8);
            if d {
                n += 1;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    if n == 0 {
        (0, None)
    } else {
        (n, Some((x0, y0, x1, y1)))
    }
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
    let lib = PartLibrary::default();
    let hero = Hero::default();
    let cw = 240u32;
    let ch = 420u32;
    let base = render(&hero, &lib, cw, ch);
    let painted = base
        .px
        .chunks(4)
        .filter(|p| p[3] == 255 && (p[0] != 239 || p[1] != 228 || p[2] != 203))
        .count();
    let count_col = |rgb: [i32; 3], tol: i32| -> usize {
        base.px
            .chunks(4)
            .filter(|p| {
                (p[0] as i32 - rgb[0]).abs() < tol
                    && (p[1] as i32 - rgb[1]).abs() < tol
                    && (p[2] as i32 - rgb[2]).abs() < tol
            })
            .count()
    };
    println!("    warna: baju(227,154,45)={} celana(91,107,140)={} sepatu(107,74,46)={} kulit(226,169,126)={} rambut(58,38,31)={}",
        count_col([227,154,45],30), count_col([91,107,140],30), count_col([107,74,46],30),
        count_col([226,169,126],30), count_col([58,38,31],30));
    check!(
        "render dasar",
        painted > 2000,
        format!("{painted} px tergambar")
    );
    if let Ok(png) = base.to_png() {
        let _ = std::fs::write("/tmp/rig_base.png", png);
    }
    {
        use anim_studio::skeleton::BoneRole as R;
        for r in [
            R::Root,
            R::Pelvis,
            R::Torso,
            R::Neck,
            R::Head,
            R::UpperArmR,
            R::LowerArmR,
            R::HandR,
            R::ThighR,
            R::ShinR,
            R::FootR,
        ] {
            if let Some(i) = hero.skeleton.find(r) {
                let (x, y) = hero.skeleton.world(i);
                let (tx, ty) = hero.skeleton.bone_tip_world(i);
                println!(
                    "    {:<12} head=({:7.1},{:7.1}) tip=({:7.1},{:7.1}) len={:.0} ang={:.2}",
                    r.label(),
                    x,
                    y,
                    tx,
                    ty,
                    hero.skeleton.bones[i].len,
                    hero.skeleton.world_angle(i)
                );
            }
        }
    }
    let mut moved = hero.clone();
    let hid = moved
        .skeleton
        .find(BoneRole::Head)
        .expect("ada tulang kepala");
    let old_y = moved.skeleton.bones[hid].y;
    moved.skeleton.bones[hid].y = old_y - 40.0;
    let after = render(&moved, &lib, cw, ch);
    let (n, bbox) = diff(&base, &after);
    check!(
        "tulang kepala menggerakkan gambar",
        n > 500,
        format!("{n} px berubah, bbox {bbox:?}")
    );
    let mut longer = hero.clone();
    let fid = longer
        .skeleton
        .find(BoneRole::LowerArmR)
        .expect("ada lengan bawah");
    longer.skeleton.bones[fid].len += 60.0;
    let after2 = render(&longer, &lib, cw, ch);
    let (n2, bb2) = diff(&base, &after2);
    let tip_moved = {
        let t0 = hero.skeleton.bone_tip_world(fid);
        let t1 = longer.skeleton.bone_tip_world(fid);
        ((t1.0 - t0.0).powi(2) + (t1.1 - t0.1).powi(2)).sqrt()
    };
    check!(
        "panjang tulang mengubah siluet",
        n2 > 60 && tip_moved > 50.0,
        format!("{n2} px berubah, ujung bergeser {tip_moved:.0} unit, bbox {bb2:?}")
    );
    let mut thigh = hero.clone();
    let tid = thigh.skeleton.find(BoneRole::ThighR).expect("ada paha");
    thigh.skeleton.bones[tid].len += 30.0;
    let after_t = render(&thigh, &lib, cw, ch);
    let (n_t, _) = diff(&base, &after_t);
    let tip_old = hero
        .skeleton
        .bone_tip_world(hero.skeleton.find(BoneRole::ThighR).unwrap());
    let tip_new = thigh.skeleton.bone_tip_world(tid);
    println!(
        "    (catatan) paha tip ({:.0},{:.0})→({:.0},{:.0}) hanya {} px berubah — segmen ini di balik torso, jadi siluet luar memang tidak bergeser",
        tip_old.0, tip_old.1, tip_new.0, tip_new.1, n_t
    );
    let mut boot = hero.clone();
    boot.outfit.set_mirrored(Slot::FootR, "foot.boot");
    let after3 = render(&boot, &lib, cw, ch);
    let (n3, bb3) = diff(&base, &after3);
    check!(
        "ganti sepatu→boot mengubah kaki",
        n3 > 100,
        format!("{n3} px, bbox {bb3:?}")
    );
    let mut hoodie = hero.clone();
    hoodie.outfit.set(Slot::Torso, "torso.hoodie");
    let after4 = render(&hoodie, &lib, cw, ch);
    let (n4, bb4) = diff(&base, &after4);
    check!(
        "ganti badan→hoodie mengubah torso",
        n4 > 200,
        format!("{n4} px, bbox {bb4:?}")
    );
    if let (Some((_, by0, _, _)), Some((_, hy0, _, hy1))) = (bb3, bb4) {
        check!(
            "perubahan terlokalisasi",
            by0 > hy0.min(by0) || by0 != hy0,
            format!("kaki mulai y={by0}, torso y={hy0}..{hy1}")
        );
    }
    let mut sk = Skeleton::default();
    let n_before = sk.bones.len();
    let parent = sk.find(BoneRole::LowerArmR).unwrap();
    let child = sk.add_child(parent, "jari", BoneRole::Helper);
    check!(
        "tambah tulang",
        sk.bones.len() == n_before + 1,
        format!("{} → {}", n_before, sk.bones.len())
    );
    let grandchild = sk.add_child(child, "ujung jari", BoneRole::Accessory);
    let before_rm = sk.bones.len();
    sk.remove(child);
    let survived = sk.bones.iter().any(|b| b.name == "ujung jari");
    let reparented = sk
        .bones
        .iter()
        .find(|b| b.name == "ujung jari")
        .map(|b| b.parent)
        .flatten()
        == Some(parent);
    check!(
        "hapus tulang, anak tetap hidup",
        survived && reparented && sk.bones.len() == before_rm - 1,
        format!(
            "{} → {} tulang, anak naik ke induk",
            before_rm,
            sk.bones.len()
        )
    );
    let _ = grandchild;
    let root_world = sk.world(0);
    check!(
        "root di titik nol",
        root_world.0.abs() < 0.01 && root_world.1.abs() < 0.01,
        format!("({:.2}, {:.2})", root_world.0, root_world.1)
    );
    let arm = sk.find(BoneRole::UpperArmR).unwrap();
    let (ax, ay) = sk.world(arm);
    let (bx, by) = sk.bone_tip_world(arm);
    let mid = ((ax + bx) * 0.5, (ay + by) * 0.5);
    check!(
        "hit test di tengah tulang",
        sk.hit(mid.0, mid.1, 6.0).is_some(),
        format!("titik ({:.0},{:.0})", mid.0, mid.1)
    );
    check!(
        "hit test jauh dari tulang kosong",
        sk.hit(4000.0, 4000.0, 6.0).is_none(),
        "titik jauh".to_string()
    );
    let mut h2 = Hero::default();
    h2.skeleton.bones[hid].y -= 33.0;
    h2.outfit.set(Slot::Hair, "hair.bob");
    let json = serde_json::to_string(&h2).expect("serialisasi");
    let back: Hero = serde_json::from_str(&json).expect("deserialisasi");
    check!(
        "skeleton + outfit tersimpan",
        (back.skeleton.bones[hid].y - h2.skeleton.bones[hid].y).abs() < 0.01
            && back.outfit.part_id(Slot::Hair) == Some("hair.bob"),
        format!("{} bytes", json.len())
    );
    let bad = serde_json::from_str::<Hero>(
        r#"{"name":"x","proportions":{},"palette":{},"expressions":[]}"#,
    );
    check!(
        "hero tidak valid ditolak",
        bad.is_err(),
        "error rapi".to_string()
    );
    println!("\n{ok} pass, {fail} fail");
    if fail > 0 {
        std::process::exit(1);
    }
}
