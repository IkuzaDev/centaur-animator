use crate::parts::{Outfit, PartLibrary, Slot};
use crate::rig::{Expression, EyeArc, HairStyle, Hero, Palette, Proportions};
use crate::skeleton::Skeleton;
pub struct HeroPreset {
    pub name: &'static str,
    pub blurb: &'static str,
    pub make: fn() -> Hero,
}
pub fn all() -> Vec<HeroPreset> {
    vec![
        HeroPreset {
            name: "Mas Kacamata",
            blurb: "karakter utama film Lemo-Opuscar — sweater mustard, kacamata kotak",
            make: mas_kacamata,
        },
        HeroPreset {
            name: "Mas Kacamata (tanpa kacamata)",
            blurb: "variasi: kacamata dilepas, rambut sama",
            make: mas_no_glasses,
        },
        HeroPreset {
            name: "Mas Kacamata (kaos)",
            blurb: "variasi: kaos pendek, tangan terbuka",
            make: mas_tshirt,
        },
        HeroPreset {
            name: "Mbak Kacamata",
            blurb: "basis Mas Kacamata, rambut bob dan sweater plum",
            make: mbak_kacamata,
        },
        HeroPreset {
            name: "Kosong (chibi dasar)",
            blurb: "kerangka polos untuk membuat hero sendiri dari nol",
            make: blank,
        },
    ]
}
pub fn palette() -> Palette {
    Palette {
        outline: "#2B1B33".into(),
        skin: "#E2A97E".into(),
        skin_dark: "#D49A6E".into(),
        hair: "#3A261F".into(),
        hair_light: "#6A4A3A".into(),
        shirt: "#E39A2D".into(),
        shirt_dark: "#C47F1B".into(),
        pants: "#5B6B8C".into(),
        shoe: "#6B4A2E".into(),
        lens: "#BFE3F0".into(),
        frame: "#161218".into(),
        mouth: "#B8452B".into(),
        tooth: "#FFFFFF".into(),
    }
}
pub fn proportions() -> Proportions {
    Proportions {
        head_r: 150.0,
        head_y: -470.0,
        head_ry_ratio: 0.95,
        neck_y: -356.0,
        shoulder_y: -318.0,
        shoulder_x: 60.0,
        upper_arm: 46.0,
        fore_arm: 42.0,
        hand_r: 14.0,
        hip_y: -150.0,
        hip_x: 26.0,
        thigh: 70.0,
        shin: 66.0,
        torso_top: -330.0,
        torso_bot: -120.0,
        torso_w: 72.0,
    }
}
fn expressions() -> Vec<Expression> {
    vec![
        Expression {
            name: "netral".into(),
            brow: 0.0,
            eye: 1.0,
            curve: 0.18,
            blush: 0.35,
            arc: EyeArc::Normal,
            tilt: 0.0,
        },
        Expression {
            name: "senang".into(),
            brow: 0.35,
            eye: 1.05,
            curve: 0.72,
            blush: 0.55,
            arc: EyeArc::Happy,
            tilt: 0.06,
        },
        Expression {
            name: "penasaran".into(),
            brow: 0.55,
            eye: 1.12,
            curve: 0.05,
            blush: 0.3,
            arc: EyeArc::Curious,
            tilt: -0.12,
        },
        Expression {
            name: "kaget".into(),
            brow: 0.9,
            eye: 1.35,
            curve: -0.15,
            blush: 0.2,
            arc: EyeArc::Normal,
            tilt: 0.10,
        },
        Expression {
            name: "serius".into(),
            brow: -0.45,
            eye: 0.88,
            curve: -0.22,
            blush: 0.15,
            arc: EyeArc::Proud,
            tilt: -0.05,
        },
        Expression {
            name: "senyum miring".into(),
            brow: 0.28,
            eye: 0.95,
            curve: 0.5,
            blush: 0.45,
            arc: EyeArc::Smirk,
            tilt: 0.14,
        },
    ]
}
fn outfit() -> Outfit {
    let mut o = Outfit::default();
    o.set(Slot::Hair, "hair.quiff");
    o.set(Slot::Head, "head.round");
    o.set(Slot::Torso, "torso.sweater");
    o.set_mirrored(Slot::UpperArmL, "uparm.sleeve");
    o.set_mirrored(Slot::LowerArmL, "lowarm.cuff");
    o.set_mirrored(Slot::HandL, "hand.palm");
    o.set_mirrored(Slot::ThighL, "thigh.pants");
    o.set_mirrored(Slot::ShinL, "shin.pants");
    o.set_mirrored(Slot::FootL, "foot.shoe");
    o.set(Slot::Accessory, "acc.glasses");
    o
}
fn base_hero(name: &str) -> Hero {
    Hero {
        name: name.into(),
        proportions: proportions(),
        palette: palette(),
        glasses: true,
        hair: HairStyle::Quiff,
        expressions: expressions(),
        skeleton: Skeleton::default(),
        outfit: outfit(),
        custom_art: false,
        image_layers: Vec::new(),
        vector_layers: Vec::new(),
    }
}
pub fn mas_kacamata() -> Hero {
    base_hero("Mas Kacamata")
}
pub fn mbak_kacamata() -> Hero {
    let mut hero = base_hero("Mbak Kacamata");
    hero.hair = HairStyle::Bob;
    hero.outfit.set(Slot::Hair, "hair.bob");
    hero.palette.shirt = "#9A648B".into();
    hero.palette.shirt_dark = "#784B6E".into();
    hero
}
pub fn mas_no_glasses() -> Hero {
    let mut h = base_hero("Mas Kacamata (tanpa kacamata)");
    h.glasses = false;
    h.outfit.set(Slot::Accessory, "acc.none");
    h
}
pub fn mas_tshirt() -> Hero {
    let mut h = base_hero("Mas Kacamata (kaos)");
    h.outfit.set(Slot::Torso, "torso.shirt");
    h.outfit.set_mirrored(Slot::UpperArmL, "uparm.short");
    h.outfit.set_mirrored(Slot::LowerArmL, "lowarm.bare");
    h.palette.shirt = "#3FA78F".into();
    h.palette.shirt_dark = "#2E8571".into();
    h
}
pub fn blank() -> Hero {
    let mut h = base_hero("Hero Baru");
    h.glasses = false;
    h.name = "Hero Baru".into();
    h.palette.shirt = "#C9C4CC".into();
    h.palette.shirt_dark = "#ADA7B2".into();
    h.palette.pants = "#5B6B8C".into();
    h.palette.hair = "#4A3C36".into();
    h.outfit.set(Slot::Accessory, "acc.none");
    h
}
pub fn validate(lib: &PartLibrary) -> Vec<String> {
    let h = mas_kacamata();
    let mut missing = Vec::new();
    for (slot, id) in &h.outfit.slots {
        if id.is_empty() {
            continue;
        }
        match lib.get(id) {
            Some(_) if lib.for_slot(id, *slot).is_some() => {}
            Some(_) => missing.push(format!("{id}: slot salah")),
            None => missing.push(format!("{id}: tidak ada di pustaka")),
        }
    }
    missing
}
