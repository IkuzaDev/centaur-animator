use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Limb {
    pub upper: f32,
    pub lower: f32,
}
impl Default for Limb {
    fn default() -> Self {
        Limb {
            upper: 1.45,
            lower: 1.55,
        }
    }
}
impl Limb {
    pub fn rest_front() -> Self {
        Limb {
            upper: 1.12,
            lower: 1.46,
        }
    }
    pub fn rest_back() -> Self {
        Limb {
            upper: std::f32::consts::PI - 1.12,
            lower: std::f32::consts::PI - 1.46,
        }
    }
    pub fn lerp(a: Limb, b: Limb, t: f32) -> Limb {
        Limb {
            upper: a.upper + (b.upper - a.upper) * t,
            lower: a.lower + (b.lower - a.lower) * t,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Mouth {
    pub jaw: f32,
    pub wide: f32,
    pub round: f32,
    pub curve: f32,
    pub teeth: f32,
}
impl Default for Mouth {
    fn default() -> Self {
        Mouth {
            jaw: 0.0,
            wide: 0.5,
            round: 0.0,
            curve: 0.1,
            teeth: 0.0,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EyeArc {
    Normal,
    Happy,
    Proud,
    Curious,
    Smirk,
}
impl EyeArc {
    pub const ALL: [EyeArc; 5] = [
        EyeArc::Normal,
        EyeArc::Happy,
        EyeArc::Proud,
        EyeArc::Curious,
        EyeArc::Smirk,
    ];
    pub fn label(self) -> &'static str {
        match self {
            EyeArc::Normal => "normal",
            EyeArc::Happy => "happy ^ ^",
            EyeArc::Proud => "proud ^ ^",
            EyeArc::Curious => "curious",
            EyeArc::Smirk => "smirk",
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Expression {
    pub name: String,
    pub brow: f32,
    pub eye: f32,
    pub curve: f32,
    pub blush: f32,
    pub arc: EyeArc,
    pub tilt: f32,
}
impl Expression {
    pub fn defaults() -> Vec<Expression> {
        vec![
            Expression {
                name: "NETRAL · SAPA".into(),
                brow: 0.0,
                eye: 1.00,
                curve: 0.12,
                blush: 0.35,
                arc: EyeArc::Normal,
                tilt: 0.0,
            },
            Expression {
                name: "SENANG · JELAS".into(),
                brow: -0.15,
                eye: 0.92,
                curve: 0.55,
                blush: 0.60,
                arc: EyeArc::Happy,
                tilt: -0.03,
            },
            Expression {
                name: "PENASARAN · FOKUS".into(),
                brow: 0.35,
                eye: 1.06,
                curve: -0.05,
                blush: 0.30,
                arc: EyeArc::Curious,
                tilt: 0.05,
            },
            Expression {
                name: "KAGET · SERIUS".into(),
                brow: 0.75,
                eye: 1.22,
                curve: -0.40,
                blush: 0.50,
                arc: EyeArc::Normal,
                tilt: 0.0,
            },
            Expression {
                name: "BANGGA · HANGAT".into(),
                brow: -0.20,
                eye: 0.85,
                curve: 0.62,
                blush: 0.75,
                arc: EyeArc::Proud,
                tilt: 0.04,
            },
            Expression {
                name: "SENYUM MIRING".into(),
                brow: 0.10,
                eye: 0.72,
                curve: 0.75,
                blush: 0.35,
                arc: EyeArc::Smirk,
                tilt: -0.05,
            },
        ]
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proportions {
    pub head_r: f32,
    pub head_y: f32,
    pub head_ry_ratio: f32,
    pub neck_y: f32,
    pub shoulder_y: f32,
    pub shoulder_x: f32,
    pub upper_arm: f32,
    pub fore_arm: f32,
    pub hand_r: f32,
    pub hip_y: f32,
    pub hip_x: f32,
    pub thigh: f32,
    pub shin: f32,
    pub torso_top: f32,
    pub torso_bot: f32,
    pub torso_w: f32,
}
impl Default for Proportions {
    fn default() -> Self {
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
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Palette {
    pub outline: String,
    pub skin: String,
    pub skin_dark: String,
    pub hair: String,
    pub hair_light: String,
    pub shirt: String,
    pub shirt_dark: String,
    pub pants: String,
    pub shoe: String,
    pub lens: String,
    pub frame: String,
    pub mouth: String,
    pub tooth: String,
}
impl Default for Palette {
    fn default() -> Self {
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
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hero {
    pub name: String,
    pub proportions: Proportions,
    pub palette: Palette,
    pub glasses: bool,
    pub hair: HairStyle,
    pub expressions: Vec<Expression>,
    #[serde(default)]
    pub skeleton: crate::skeleton::Skeleton,
    #[serde(default)]
    pub outfit: crate::parts::Outfit,
    #[serde(default)]
    pub custom_art: bool,
    #[serde(default)]
    pub image_layers: Vec<crate::image_asset::RigLayer>,
    #[serde(default)]
    pub vector_layers: Vec<crate::avatar_art::Part>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HairStyle {
    Quiff,
    Bob,
    Crew,
    None,
}
impl HairStyle {
    pub const ALL: [HairStyle; 4] = [
        HairStyle::Quiff,
        HairStyle::Bob,
        HairStyle::Crew,
        HairStyle::None,
    ];
    pub fn label(self) -> &'static str {
        match self {
            HairStyle::Quiff => "quiff (jambul samping)",
            HairStyle::Bob => "bob",
            HairStyle::Crew => "crew cut",
            HairStyle::None => "tanpa rambut",
        }
    }
}
impl Default for Hero {
    fn default() -> Self {
        Hero {
            name: "Mas Kacamata".into(),
            proportions: Proportions::default(),
            palette: Palette::default(),
            glasses: true,
            hair: HairStyle::Quiff,
            expressions: Expression::defaults(),
            skeleton: crate::skeleton::Skeleton::default(),
            outfit: crate::parts::Outfit::default(),
            custom_art: false,
            image_layers: Vec::new(),
            vector_layers: Vec::new(),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Leg {
    pub hip: f32,
    pub knee: f32,
}
impl Default for Leg {
    fn default() -> Self {
        Leg {
            hip: 0.0,
            knee: 0.0,
        }
    }
}
impl Leg {
    pub fn lerp(a: Leg, b: Leg, t: f32) -> Leg {
        Leg {
            hip: a.hip + (b.hip - a.hip) * t,
            knee: a.knee + (b.knee - a.knee) * t,
        }
    }
    pub fn rest(side: f32) -> Leg {
        Leg {
            hip: side * 0.045,
            knee: 0.06,
        }
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Pose {
    pub mouth: Mouth,
    pub brow: f32,
    pub eye_l: f32,
    pub eye_r: f32,
    pub arc: EyeArc,
    pub blush: f32,
    pub head_tilt: f32,
    pub head_turn: f32,
    pub arm_front: Limb,
    pub arm_back: Limb,
    pub blink: f32,
    pub look: (f32, f32),
    pub spine_lean: f32,
    pub spine_twist: f32,
    pub leg_front: Leg,
    pub leg_back: Leg,
}
impl Default for Pose {
    fn default() -> Self {
        Pose {
            mouth: Mouth::default(),
            brow: 0.0,
            eye_l: 1.0,
            eye_r: 1.0,
            arc: EyeArc::Normal,
            blush: 0.5,
            head_tilt: 0.0,
            head_turn: 0.0,
            arm_front: Limb::rest_front(),
            arm_back: Limb::rest_back(),
            blink: 0.0,
            look: (0.0, 0.0),
            spine_lean: 0.0,
            spine_twist: 0.0,
            leg_front: Leg::default(),
            leg_back: Leg::default(),
        }
    }
}
impl Pose {
    pub fn lerp(a: Pose, b: Pose, t: f32) -> Pose {
        let l = |x: f32, y: f32| x + (y - x) * t;
        Pose {
            mouth: Mouth {
                jaw: l(a.mouth.jaw, b.mouth.jaw),
                wide: l(a.mouth.wide, b.mouth.wide),
                round: l(a.mouth.round, b.mouth.round),
                curve: l(a.mouth.curve, b.mouth.curve),
                teeth: l(a.mouth.teeth, b.mouth.teeth),
            },
            brow: l(a.brow, b.brow),
            eye_l: l(a.eye_l, b.eye_l),
            eye_r: l(a.eye_r, b.eye_r),
            arc: if t > 0.5 { b.arc } else { a.arc },
            blush: l(a.blush, b.blush),
            head_tilt: l(a.head_tilt, b.head_tilt),
            head_turn: l(a.head_turn, b.head_turn),
            arm_front: Limb::lerp(a.arm_front, b.arm_front, t),
            arm_back: Limb::lerp(a.arm_back, b.arm_back, t),
            blink: l(a.blink, b.blink),
            look: (l(a.look.0, b.look.0), l(a.look.1, b.look.1)),
            spine_lean: l(a.spine_lean, b.spine_lean),
            spine_twist: l(a.spine_twist, b.spine_twist),
            leg_front: Leg::lerp(a.leg_front, b.leg_front, t),
            leg_back: Leg::lerp(a.leg_back, b.leg_back, t),
        }
    }
    pub fn from_expression(e: &Expression) -> Pose {
        Pose {
            mouth: Mouth {
                jaw: 0.35,
                wide: 0.55,
                round: 0.2,
                curve: e.curve,
                teeth: 0.0,
            },
            brow: e.brow,
            eye_l: e.eye,
            eye_r: e.eye,
            arc: e.arc,
            blush: e.blush,
            head_tilt: e.tilt * 0.8,
            head_turn: 0.0,
            ..Pose::default()
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prop {
    pub name: String,
    pub shapes: Vec<PropShape>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropShape {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<crate::image_asset::ImageAsset>,
    pub kind: PropKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub fill: String,
    pub line: f32,
    pub line_color: String,
    pub rotation: f32,
    pub label: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PropKind {
    Rect,
    RoundRect,
    Ellipse,
    Text,
}
impl PropKind {
    pub const ALL: [PropKind; 4] = [
        PropKind::Rect,
        PropKind::RoundRect,
        PropKind::Ellipse,
        PropKind::Text,
    ];
    pub fn label(self) -> &'static str {
        match self {
            PropKind::Rect => "kotak",
            PropKind::RoundRect => "kotak bulat",
            PropKind::Ellipse => "elips",
            PropKind::Text => "teks",
        }
    }
}
impl Default for Prop {
    fn default() -> Self {
        Prop {
            name: "Properti Baru".into(),
            shapes: vec![PropShape {
                image: None,
                kind: PropKind::RoundRect,
                x: 0.0,
                y: 0.0,
                w: 240.0,
                h: 140.0,
                fill: "#F7EBD0".into(),
                line: 6.0,
                line_color: "#2B1B33".into(),
                rotation: 0.0,
                label: "PROP".into(),
            }],
        }
    }
}
