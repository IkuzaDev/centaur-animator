use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Slot {
    Hair,
    Head,
    Torso,
    UpperArmL,
    UpperArmR,
    LowerArmL,
    LowerArmR,
    HandL,
    HandR,
    ThighL,
    ThighR,
    ShinL,
    ShinR,
    FootL,
    FootR,
    Accessory,
}
impl Slot {
    pub const ALL: [Slot; 16] = [
        Slot::Hair,
        Slot::Head,
        Slot::Torso,
        Slot::UpperArmL,
        Slot::UpperArmR,
        Slot::LowerArmL,
        Slot::LowerArmR,
        Slot::HandL,
        Slot::HandR,
        Slot::ThighL,
        Slot::ThighR,
        Slot::ShinL,
        Slot::ShinR,
        Slot::FootL,
        Slot::FootR,
        Slot::Accessory,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Slot::Hair => "rambut",
            Slot::Head => "kepala",
            Slot::Torso => "badan / baju",
            Slot::UpperArmL => "lengan atas kiri",
            Slot::UpperArmR => "lengan atas kanan",
            Slot::LowerArmL => "lengan bawah kiri",
            Slot::LowerArmR => "lengan bawah kanan",
            Slot::HandL => "tangan kiri",
            Slot::HandR => "tangan kanan",
            Slot::ThighL => "paha kiri",
            Slot::ThighR => "paha kanan",
            Slot::ShinL => "betis kiri",
            Slot::ShinR => "betis kanan",
            Slot::FootL => "kaki kiri",
            Slot::FootR => "kaki kanan",
            Slot::Accessory => "aksesoris",
        }
    }
    pub fn mirror(self) -> Option<Slot> {
        Some(match self {
            Slot::UpperArmL => Slot::UpperArmR,
            Slot::UpperArmR => Slot::UpperArmL,
            Slot::LowerArmL => Slot::LowerArmR,
            Slot::LowerArmR => Slot::LowerArmL,
            Slot::HandL => Slot::HandR,
            Slot::HandR => Slot::HandL,
            Slot::ThighL => Slot::ThighR,
            Slot::ThighR => Slot::ThighL,
            Slot::ShinL => Slot::ShinR,
            Slot::ShinR => Slot::ShinL,
            Slot::FootL => Slot::FootR,
            Slot::FootR => Slot::FootL,
            _ => return None,
        })
    }
    pub fn group(self) -> &'static str {
        match self {
            Slot::Hair | Slot::Head | Slot::Accessory => "kepala",
            Slot::Torso => "badan",
            s if matches!(
                s,
                Slot::UpperArmL
                    | Slot::UpperArmR
                    | Slot::LowerArmL
                    | Slot::LowerArmR
                    | Slot::HandL
                    | Slot::HandR
            ) =>
            {
                "lengan"
            }
            _ => "kaki",
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PartShape {
    Capsule { w0: f32, w1: f32 },
    Cuffed { w0: f32, w1: f32, band: f32 },
    Blocky { w0: f32, w1: f32, round: f32 },
    Disc { r: f32 },
    Hair { style: String },
    Empty,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Part {
    pub id: String,
    pub name: String,
    pub slot: Slot,
    pub shape: PartShape,
    pub fill: String,
    pub accent: String,
    pub line: f32,
    pub bulk: f32,
}
impl Part {
    fn new(id: &str, name: &str, slot: Slot, shape: PartShape, fill: &str) -> Self {
        Part {
            id: id.into(),
            name: name.into(),
            slot,
            shape,
            fill: fill.into(),
            accent: String::new(),
            line: 1.0,
            bulk: 1.0,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartLibrary {
    pub parts: Vec<Part>,
}
impl Default for PartLibrary {
    fn default() -> Self {
        let mut parts = Vec::new();
        let add = |parts: &mut Vec<Part>, p: Part| parts.push(p);
        add(
            &mut parts,
            Part::new(
                "hair.quiff",
                "jambul samping",
                Slot::Hair,
                PartShape::Hair {
                    style: "quiff".into(),
                },
                "",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "hair.bob",
                "bob",
                Slot::Hair,
                PartShape::Hair {
                    style: "bob".into(),
                },
                "",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "hair.crew",
                "cepol",
                Slot::Hair,
                PartShape::Hair {
                    style: "crew".into(),
                },
                "",
            ),
        );
        add(
            &mut parts,
            Part::new("hair.none", "botak", Slot::Hair, PartShape::Empty, ""),
        );
        add(
            &mut parts,
            Part::new(
                "head.round",
                "bulat",
                Slot::Head,
                PartShape::Disc { r: 150.0 },
                "",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "head.egg",
                "lonjong",
                Slot::Head,
                PartShape::Disc { r: 158.0 },
                "",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "torso.sweater",
                "sweater",
                Slot::Torso,
                PartShape::Capsule {
                    w0: 144.0,
                    w1: 138.0,
                },
                "shirt",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "torso.shirt",
                "kaos pendek",
                Slot::Torso,
                PartShape::Cuffed {
                    w0: 140.0,
                    w1: 128.0,
                    band: 12.0,
                },
                "shirt",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "torso.hoodie",
                "hoodie baggy",
                Slot::Torso,
                PartShape::Capsule {
                    w0: 156.0,
                    w1: 150.0,
                },
                "shirt",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "uparm.sleeve",
                "lengan panjang",
                Slot::UpperArmL,
                PartShape::Capsule { w0: 32.0, w1: 23.0 },
                "shirt",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "uparm.short",
                "lengan pendek",
                Slot::UpperArmL,
                PartShape::Capsule { w0: 34.0, w1: 26.0 },
                "shirt",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "uparm.bare",
                "tanpa lengan",
                Slot::UpperArmL,
                PartShape::Capsule { w0: 26.0, w1: 22.0 },
                "skin",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "lowarm.sleeve",
                "lengan bawah",
                Slot::LowerArmL,
                PartShape::Capsule { w0: 23.0, w1: 16.0 },
                "shirt",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "lowarm.cuff",
                "manset",
                Slot::LowerArmL,
                PartShape::Cuffed {
                    w0: 23.0,
                    w1: 17.0,
                    band: 9.0,
                },
                "shirt",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "lowarm.bare",
                "kulit",
                Slot::LowerArmL,
                PartShape::Capsule { w0: 20.0, w1: 16.0 },
                "skin",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "hand.palm",
                "telapak",
                Slot::HandL,
                PartShape::Disc { r: 14.0 },
                "skin",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "hand.glove",
                "sarung tangan",
                Slot::HandL,
                PartShape::Disc { r: 15.0 },
                "shoe",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "hand.mitten",
                "mitten",
                Slot::HandL,
                PartShape::Blocky {
                    w0: 26.0,
                    w1: 22.0,
                    round: 10.0,
                },
                "shoe",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "thigh.pants",
                "celana",
                Slot::ThighL,
                PartShape::Capsule { w0: 36.0, w1: 27.0 },
                "pants",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "thigh.shorts",
                "celana pendek",
                Slot::ThighL,
                PartShape::Capsule { w0: 38.0, w1: 30.0 },
                "pants",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "thigh.bare",
                "kulit",
                Slot::ThighL,
                PartShape::Capsule { w0: 30.0, w1: 25.0 },
                "skin",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "shin.pants",
                "celana",
                Slot::ShinL,
                PartShape::Capsule { w0: 27.0, w1: 22.0 },
                "pants",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "shin.sock",
                "kaos kaki",
                Slot::ShinL,
                PartShape::Cuffed {
                    w0: 27.0,
                    w1: 22.0,
                    band: 10.0,
                },
                "pants",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "shin.bare",
                "kulit",
                Slot::ShinL,
                PartShape::Capsule { w0: 24.0, w1: 20.0 },
                "skin",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "foot.shoe",
                "sepatu",
                Slot::FootL,
                PartShape::Blocky {
                    w0: 54.0,
                    w1: 44.0,
                    round: 13.0,
                },
                "shoe",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "foot.boot",
                "boot",
                Slot::FootL,
                PartShape::Blocky {
                    w0: 58.0,
                    w1: 50.0,
                    round: 8.0,
                },
                "shoe",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "foot.bare",
                "telanjang",
                Slot::FootL,
                PartShape::Disc { r: 15.0 },
                "skin",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "acc.glasses",
                "kacamata kotak",
                Slot::Accessory,
                PartShape::Empty,
                "",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "acc.hat",
                "topi",
                Slot::Accessory,
                PartShape::Blocky {
                    w0: 190.0,
                    w1: 150.0,
                    round: 26.0,
                },
                "#C0392B",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "acc.headset",
                "headset",
                Slot::Accessory,
                PartShape::Blocky {
                    w0: 172.0,
                    w1: 120.0,
                    round: 60.0,
                },
                "#2B1B33",
            ),
        );
        add(
            &mut parts,
            Part::new(
                "acc.none",
                "tanpa aksesoris",
                Slot::Accessory,
                PartShape::Empty,
                "",
            ),
        );
        PartLibrary { parts }
    }
}
impl PartLibrary {
    pub fn get(&self, id: &str) -> Option<&Part> {
        self.parts.iter().find(|p| p.id == id)
    }
    pub fn for_slot(&self, id: &str, slot: Slot) -> Option<&Part> {
        let p = self.get(id)?;
        if p.slot == slot || p.slot.mirror() == Some(slot) {
            Some(p)
        } else {
            None
        }
    }
    pub fn of_slot(&self, slot: Slot) -> Vec<&Part> {
        self.parts.iter().filter(|p| p.slot == slot).collect()
    }
    pub fn by_id(&self, id: &str) -> Option<usize> {
        self.parts.iter().position(|p| p.id == id)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessoryFit {
    pub scale: f32,
    pub offset: [f32; 2],
    pub rotation: f32,
}
impl Default for AccessoryFit {
    fn default() -> Self {
        Self {
            scale: 1.0,
            offset: [0.0, 0.0],
            rotation: 0.0,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Outfit {
    pub slots: Vec<(Slot, String)>,
    #[serde(default)]
    pub accessory_fit: AccessoryFit,
}
impl Default for Outfit {
    fn default() -> Self {
        let mut slots = vec![
            (Slot::Hair, "hair.quiff".to_string()),
            (Slot::Head, "head.round".to_string()),
            (Slot::Torso, "torso.sweater".to_string()),
            (Slot::UpperArmL, "uparm.sleeve".to_string()),
            (Slot::UpperArmR, "uparm.sleeve".to_string()),
            (Slot::LowerArmL, "lowarm.cuff".to_string()),
            (Slot::LowerArmR, "lowarm.cuff".to_string()),
            (Slot::HandL, "hand.palm".to_string()),
            (Slot::HandR, "hand.palm".to_string()),
            (Slot::ThighL, "thigh.pants".to_string()),
            (Slot::ThighR, "thigh.pants".to_string()),
            (Slot::ShinL, "shin.pants".to_string()),
            (Slot::ShinR, "shin.pants".to_string()),
            (Slot::FootL, "foot.shoe".to_string()),
            (Slot::FootR, "foot.shoe".to_string()),
            (Slot::Accessory, "acc.glasses".to_string()),
        ];
        for s in Slot::ALL {
            if !slots.iter().any(|(k, _)| *k == s) {
                slots.push((s, String::new()));
            }
        }
        Outfit {
            slots,
            accessory_fit: AccessoryFit::default(),
        }
    }
}
impl Outfit {
    pub fn part_id(&self, slot: Slot) -> Option<&str> {
        self.slots
            .iter()
            .find(|(s, _)| *s == slot)
            .map(|(_, id)| id.as_str())
            .filter(|s| !s.is_empty())
    }
    pub fn set(&mut self, slot: Slot, part_id: &str) {
        if let Some(entry) = self.slots.iter_mut().find(|(s, _)| *s == slot) {
            entry.1 = part_id.to_string();
        } else {
            self.slots.push((slot, part_id.to_string()));
        }
    }
    pub fn set_mirrored(&mut self, slot: Slot, part_id: &str) {
        self.set(slot, part_id);
        if let Some(m) = slot.mirror() {
            self.set(m, part_id);
        }
    }
}
#[derive(Debug, Clone)]
pub struct PartDrag {
    pub part_id: String,
    pub slot: Slot,
}
