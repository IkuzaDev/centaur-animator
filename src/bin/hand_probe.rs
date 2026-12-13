use anim_studio::heroes;
use anim_studio::parts::Slot;
use anim_studio::skeleton::BoneRole;
fn main() {
    let h = heroes::mas_kacamata();
    let sk = &h.skeleton;
    println!("tulang di kerangka: {}", sk.bones.len());
    for role in [
        BoneRole::HandL,
        BoneRole::HandR,
        BoneRole::LowerArmL,
        BoneRole::LowerArmR,
    ] {
        match sk.find(role) {
            Some(i) => {
                let b = &sk.bones[i];
                let head = sk.world(i);
                let tip = sk.bone_tip_world(i);
                let d = ((tip.0 - head.0).powi(2) + (tip.1 - head.1).powi(2)).sqrt();
                println!(
                    "  {:<14} id={i:<2} len={:<6.1} width={:<5.1} dir={:+.1} angle={:+.3}  head=({:.1},{:.1}) tip=({:.1},{:.1}) jarak={:.2}",
                    b.role.lang_key(), b.len, b.width, b.dir, b.angle,
                    head.0, head.1, tip.0, tip.1, d
                );
            }
            None => println!("  {:<14} TIDAK ADA di kerangka", role.lang_key()),
        }
    }
    println!("\nslot outfit:");
    for slot in [Slot::HandL, Slot::HandR, Slot::LowerArmL, Slot::LowerArmR] {
        let id = h.outfit.part_id(slot);
        let lib = anim_studio::parts::PartLibrary::default();
        let resolved = id.and_then(|i| lib.for_slot(i, slot)).map(|p| p.id.clone());
        println!(
            "  {:<10?} part_id={:<12?} resolve={:<12?}",
            slot, id, resolved
        );
    }
    println!("\nrotasi tip terhadap sudut:");
    if let Some(i) = sk.find(BoneRole::HandL) {
        let base = sk.bone_tip_world(i);
        for delta in [0.3f32, 0.8, 1.5, 2.5] {
            let mut s2 = sk.clone();
            s2.bones[i].angle += delta;
            let t = s2.bone_tip_world(i);
            let d = ((t.0 - base.0).powi(2) + (t.1 - base.1).powi(2)).sqrt();
            println!("  +{delta:.1} rad → tip bergeser {d:.2} unit");
        }
    }
}
