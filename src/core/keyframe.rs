use serde::{Deserialize, Serialize};
use crate::rig::Pose;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Interp {
    Smooth,
    Step,
    Snap,
    Pop,
}
impl Default for Interp {
    fn default() -> Self {
        Interp::Smooth
    }
}
impl Interp {
    pub const ALL: [Interp; 4] = [Interp::Smooth, Interp::Step, Interp::Snap, Interp::Pop];
    pub fn label(self) -> &'static str {
        match self {
            Interp::Smooth => "halus",
            Interp::Step => "kaku (frame-by-frame)",
            Interp::Snap => "hentak",
            Interp::Pop => "lebih (overshoot)",
        }
    }
    pub fn hint(self) -> &'static str {
        match self {
            Interp::Smooth => "meluncur halus antara dua pose",
            Interp::Step => "tidak ada tween: pose berganti tepat di key ini",
            Interp::Snap => "diam lalu bergerak cepat, mendarat tanpa memantul",
            Interp::Pop => "melewati target 8% dulu, lalu kembali",
        }
    }
}
pub fn blend(a: Pose, b: Pose, t: f32, interp: Interp) -> Pose {
    Pose::lerp(a, b, ease(t, interp))
}
pub fn ease(t: f32, interp: Interp) -> f32 {
    let u = t.clamp(0.0, 1.0);
    if u >= 1.0 {
        return 1.0;
    }
    match interp {
        Interp::Step => 0.0,
        Interp::Smooth => u * u * (3.0 - 2.0 * u),
        Interp::Snap => {
            let s = 1.0 - (1.0 - u).powi(3);
            s
        }
        Interp::Pop => {
            let s = u * u * (3.0 - 2.0 * u);
            let bell = {
                let x = (u - 0.85) / 0.15;
                if x.abs() >= 1.0 {
                    0.0
                } else {
                    (1.0 - x * x).powi(2)
                }
            };
            s + bell * 0.12
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Key2 {
    #[serde(default)]
    pub position: Option<[f32; 2]>,
    pub t: f32,
    pub expression: usize,
    pub interp: Interp,
    #[serde(default)]
    pub brow: Option<f32>,
    #[serde(default)]
    pub eye: Option<f32>,
    #[serde(default)]
    pub eye_l: Option<f32>,
    #[serde(default)]
    pub eye_r: Option<f32>,
    #[serde(default)]
    pub blink: Option<f32>,
    #[serde(default)]
    pub look: Option<[f32; 2]>,
    #[serde(default)]
    pub curve: Option<f32>,
    #[serde(default)]
    pub blush: Option<f32>,
    #[serde(default)]
    pub tilt: Option<f32>,
    #[serde(default)]
    pub jaw: Option<f32>,
    #[serde(default)]
    pub arm_front: Option<[f32; 2]>,
    #[serde(default)]
    pub arm_back: Option<[f32; 2]>,
    #[serde(default)]
    pub leg_front: Option<[f32; 2]>,
    #[serde(default)]
    pub leg_back: Option<[f32; 2]>,
    #[serde(default)]
    pub spine_lean: Option<f32>,
    #[serde(default)]
    pub spine_twist: Option<f32>,
    #[serde(default)]
    pub head_turn: Option<f32>,
    #[serde(default)]
    pub wide: Option<f32>,
    #[serde(default)]
    pub round: Option<f32>,
    #[serde(default)]
    pub teeth: Option<f32>,
    #[serde(default)]
    pub arc: Option<crate::rig::EyeArc>,
    #[serde(default)]
    pub bones: crate::bodyparts::BonePose,
}
impl Key2 {
    pub fn new(t: f32, expression: usize) -> Self {
        Key2 {
            position: None,
            t,
            expression,
            interp: Interp::Smooth,
            brow: None,
            eye: None,
            eye_l: None,
            eye_r: None,
            blink: None,
            look: None,
            curve: None,
            blush: None,
            tilt: None,
            jaw: None,
            arm_front: None,
            arm_back: None,
            leg_front: None,
            leg_back: None,
            spine_lean: None,
            spine_twist: None,
            head_turn: None,
            wide: None,
            round: None,
            teeth: None,
            arc: None,
            bones: crate::bodyparts::BonePose::default(),
        }
    }
    pub fn capture(t: f32, expression: usize, preset: &Pose, live: &Pose) -> Self {
        let eps = 1e-4;
        let diff = |a: f32, b: f32| (a - b).abs() > eps;
        let mut k = Key2::new(t, expression);
        if diff(live.brow, preset.brow) {
            k.brow = Some(live.brow);
        }
        if diff(live.eye_l, preset.eye_l) {
            k.eye_l = Some(live.eye_l);
        }
        if diff(live.eye_r, preset.eye_r) {
            k.eye_r = Some(live.eye_r);
        }
        if diff(live.blink, preset.blink) {
            k.blink = Some(live.blink);
        }
        if diff(live.look.0, preset.look.0) || diff(live.look.1, preset.look.1) {
            k.look = Some([live.look.0, live.look.1]);
        }
        if diff(live.mouth.curve, preset.mouth.curve) {
            k.curve = Some(live.mouth.curve);
        }
        if diff(live.blush, preset.blush) {
            k.blush = Some(live.blush);
        }
        if diff(live.head_tilt, preset.head_tilt) {
            k.tilt = Some(live.head_tilt);
        }
        if diff(live.mouth.jaw, preset.mouth.jaw) {
            k.jaw = Some(live.mouth.jaw);
        }
        if diff(live.mouth.wide, preset.mouth.wide) {
            k.wide = Some(live.mouth.wide);
        }
        if diff(live.mouth.round, preset.mouth.round) {
            k.round = Some(live.mouth.round);
        }
        if diff(live.mouth.teeth, preset.mouth.teeth) {
            k.teeth = Some(live.mouth.teeth);
        }
        if live.arc != preset.arc {
            k.arc = Some(live.arc);
        }
        if diff(live.arm_front.upper, preset.arm_front.upper)
            || diff(live.arm_front.lower, preset.arm_front.lower)
        {
            k.arm_front = Some([live.arm_front.upper, live.arm_front.lower]);
        }
        if diff(live.arm_back.upper, preset.arm_back.upper)
            || diff(live.arm_back.lower, preset.arm_back.lower)
        {
            k.arm_back = Some([live.arm_back.upper, live.arm_back.lower]);
        }
        if diff(live.leg_front.hip, preset.leg_front.hip)
            || diff(live.leg_front.knee, preset.leg_front.knee)
        {
            k.leg_front = Some([live.leg_front.hip, live.leg_front.knee]);
        }
        if diff(live.leg_back.hip, preset.leg_back.hip)
            || diff(live.leg_back.knee, preset.leg_back.knee)
        {
            k.leg_back = Some([live.leg_back.hip, live.leg_back.knee]);
        }
        if diff(live.spine_lean, preset.spine_lean) {
            k.spine_lean = Some(live.spine_lean);
        }
        if diff(live.spine_twist, preset.spine_twist) {
            k.spine_twist = Some(live.spine_twist);
        }
        if diff(live.head_turn, preset.head_turn) {
            k.head_turn = Some(live.head_turn);
        }
        k
    }
    pub fn capture_bones(&mut self, hero: &crate::rig::Hero) {
        self.bones.capture(&hero.skeleton);
    }
    pub fn apply(&self, p: &mut Pose) {
        if let Some(v) = self.brow {
            p.brow = v;
        }
        if let Some(v) = self.eye {
            p.eye_l = v;
            p.eye_r = v;
        }
        if let Some(v) = self.eye_l {
            p.eye_l = v;
        }
        if let Some(v) = self.eye_r {
            p.eye_r = v;
        }
        if let Some(v) = self.blink {
            p.blink = v;
        }
        if let Some(v) = self.look {
            p.look = (v[0], v[1]);
        }
        if let Some(v) = self.curve {
            p.mouth.curve = v;
        }
        if let Some(v) = self.blush {
            p.blush = v;
        }
        if let Some(v) = self.tilt {
            p.head_tilt = v;
        }
        if let Some(v) = self.jaw {
            p.mouth.jaw = v;
        }
        if let Some(v) = self.wide {
            p.mouth.wide = v;
        }
        if let Some(v) = self.round {
            p.mouth.round = v;
        }
        if let Some(v) = self.teeth {
            p.mouth.teeth = v;
        }
        if let Some(v) = self.arc {
            p.arc = v;
        }
        if let Some(v) = self.arm_front {
            p.arm_front = crate::rig::Limb {
                upper: v[0],
                lower: v[1],
            };
        }
        if let Some(v) = self.arm_back {
            p.arm_back = crate::rig::Limb {
                upper: v[0],
                lower: v[1],
            };
        }
        if let Some(v) = self.leg_front {
            p.leg_front = crate::rig::Leg {
                hip: v[0],
                knee: v[1],
            };
        }
        if let Some(v) = self.leg_back {
            p.leg_back = crate::rig::Leg {
                hip: v[0],
                knee: v[1],
            };
        }
        if let Some(v) = self.spine_lean {
            p.spine_lean = v;
        }
        if let Some(v) = self.spine_twist {
            p.spine_twist = v;
        }
        if let Some(v) = self.head_turn {
            p.head_turn = v;
        }
    }
    pub fn locked_count(&self) -> usize {
        [
            self.position.is_some(),
            self.brow.is_some(),
            self.eye.is_some(),
            self.eye_l.is_some(),
            self.eye_r.is_some(),
            self.blink.is_some(),
            self.look.is_some(),
            self.curve.is_some(),
            self.blush.is_some(),
            self.tilt.is_some(),
            self.jaw.is_some(),
            self.arm_front.is_some(),
            self.arm_back.is_some(),
            self.leg_front.is_some(),
            self.leg_back.is_some(),
            self.spine_lean.is_some(),
            self.spine_twist.is_some(),
            self.head_turn.is_some(),
            self.wide.is_some(),
            self.round.is_some(),
            self.teeth.is_some(),
            self.arc.is_some(),
        ]
        .iter()
        .filter(|x| **x)
        .count()
            + self.bones.angles.len()
    }
}
pub fn sample_skeleton(
    keys: &[Key2],
    base: &crate::skeleton::Skeleton,
    t: f32,
) -> Option<crate::skeleton::Skeleton> {
    if keys.is_empty() {
        return None;
    }
    let pick = |k: &Key2| -> crate::skeleton::Skeleton {
        let mut sk = base.clone();
        k.bones.apply(&mut sk);
        sk
    };
    if t <= keys[0].t {
        return Some(pick(&keys[0]));
    }
    let last = keys.last().unwrap();
    if t >= last.t {
        return Some(pick(last));
    }
    let i = keys.partition_point(|k| k.t <= t).saturating_sub(1);
    let a = &keys[i];
    let b = &keys[(i + 1).min(keys.len() - 1)];
    if b.interp == Interp::Step {
        return Some(pick(a));
    }
    let sa = pick(a);
    let sb = pick(b);
    let span = (b.t - a.t).max(1e-4);
    let u = ((t - a.t) / span).clamp(0.0, 1.0);
    let f = ease(u, b.interp);
    let mut out = base.clone();
    for (bi, bone) in out.bones.iter_mut().enumerate() {
        let va = sa.bones.get(bi).map(|b| b.angle).unwrap_or(bone.angle);
        let vb = sb.bones.get(bi).map(|b| b.angle).unwrap_or(bone.angle);
        bone.angle = va + (vb - va) * f;
        if let (Some(a), Some(b)) = (sa.bones.get(bi), sb.bones.get(bi)) {
            bone.x = a.x + (b.x - a.x) * f;
            bone.y = a.y + (b.y - a.y) * f;
        }
    }
    Some(out)
}
pub fn sample(keys: &[Key2], preset_of: impl Fn(usize) -> Pose, t: f32) -> Option<Pose> {
    if keys.is_empty() {
        return None;
    }
    if t <= keys[0].t {
        let mut p = preset_of(keys[0].expression);
        keys[0].apply(&mut p);
        return Some(p);
    }
    let last = keys.last().unwrap();
    if t >= last.t {
        let mut p = preset_of(last.expression);
        last.apply(&mut p);
        return Some(p);
    }
    let i = keys.partition_point(|k| k.t <= t).saturating_sub(1);
    let a = &keys[i];
    let b = &keys[(i + 1).min(keys.len() - 1)];
    if b.interp == Interp::Step {
        let mut p = preset_of(a.expression);
        a.apply(&mut p);
        return Some(p);
    }
    let mut pa = preset_of(a.expression);
    a.apply(&mut pa);
    let mut pb = preset_of(b.expression);
    b.apply(&mut pb);
    let span = (b.t - a.t).max(1e-4);
    let u = ((t - a.t) / span).clamp(0.0, 1.0);
    Some(blend(pa, pb, u, b.interp))
}
pub fn upsert(keys: &mut Vec<Key2>, key: Key2, tolerance: f32) -> usize {
    let at = key.t;
    if let Some(i) = keys.iter().position(|k| (k.t - at).abs() <= tolerance) {
        keys[i] = key;
        return i;
    }
    keys.push(key);
    keys.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    keys.iter()
        .position(|k| (k.t - at).abs() < 1e-5)
        .unwrap_or(0)
}
pub fn key_at(keys: &[Key2], t: f32, tolerance: f32) -> Option<usize> {
    keys.iter().position(|k| (k.t - t).abs() <= tolerance)
}
pub fn differs(a: &Key2, b: &Key2) -> bool {
    a.position != b.position
        || a.expression != b.expression
        || a.brow != b.brow
        || a.eye != b.eye
        || a.eye_l != b.eye_l
        || a.eye_r != b.eye_r
        || a.blink != b.blink
        || a.look != b.look
        || a.curve != b.curve
        || a.blush != b.blush
        || a.tilt != b.tilt
        || a.jaw != b.jaw
        || a.arm_front != b.arm_front
        || a.arm_back != b.arm_back
        || a.leg_front != b.leg_front
        || a.leg_back != b.leg_back
        || a.spine_lean != b.spine_lean
        || a.spine_twist != b.spine_twist
        || a.head_turn != b.head_turn
        || a.wide != b.wide
        || a.round != b.round
        || a.teeth != b.teeth
        || a.arc != b.arc
}
