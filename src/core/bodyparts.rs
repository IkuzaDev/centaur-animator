use crate::rig::Pose;
use crate::skeleton::{Bone, BoneRole};
use std::collections::BTreeMap;
pub fn pick_bone(sk: &crate::skeleton::Skeleton, x: f32, y: f32, tol: f32) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for (i, b) in sk.bones.iter().enumerate() {
        if !b.visible || b.locked || b.role == BoneRole::Root {
            continue;
        }
        let (ax, ay) = sk.world(i);
        let (bx, by) = sk.bone_tip_world(i);
        let d = seg_dist(x, y, ax, ay, bx, by);
        let half = if b.role == BoneRole::Head {
            b.width
        } else {
            (b.width * 0.5).max(10.0)
        };
        let reach = half + tol;
        if d <= reach {
            let bulk_penalty = match b.role {
                BoneRole::Torso | BoneRole::Pelvis => 1.8,
                BoneRole::Head => 1.4,
                _ => 1.0,
            };
            let score = d / reach * bulk_penalty;
            if best.map(|(bd, _)| score < bd).unwrap_or(true) {
                best = Some((score, i));
            }
        }
    }
    best.map(|(_, i)| i)
}
fn seg_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-6 {
        return ((px - ax).powi(2) + (py - ay).powi(2)).sqrt();
    }
    let t = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
    let (cx, cy) = (ax + dx * t, ay + dy * t);
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BonePose {
    #[serde(default)]
    pub angles: BTreeMap<String, f32>,
    #[serde(default)]
    pub positions: BTreeMap<String, [f32; 2]>,
}
impl BonePose {
    pub fn is_empty(&self) -> bool {
        self.angles.is_empty() && self.positions.is_empty()
    }
    pub fn get(&self, role: BoneRole) -> f32 {
        self.angles.get(role.lang_key()).copied().unwrap_or(0.0)
    }
    pub fn set(&mut self, role: BoneRole, v: f32) {
        if v.abs() < 1e-4 {
            self.angles.remove(role.lang_key());
        } else {
            self.angles.insert(role.lang_key().to_string(), v);
        }
    }
    pub fn add(&mut self, role: BoneRole, dv: f32) {
        let v = self.get(role) + dv;
        self.set(role, v);
    }
    pub fn capture(&mut self, skeleton: &crate::skeleton::Skeleton) {
        self.angles.clear();
        self.positions.clear();
        for bone in &skeleton.bones {
            self.positions
                .insert(bone.role.lang_key().to_string(), [bone.x, bone.y]);
            self.angles
                .insert(bone.role.lang_key().to_string(), bone.angle);
        }
    }
    pub fn clear(&mut self) {
        self.positions.clear();
        self.angles.clear();
    }
    pub fn apply(&self, sk: &mut crate::skeleton::Skeleton) {
        for (key, [x, y]) in &self.positions {
            if let Some(i) = BoneRole::from_key(key).and_then(|role| sk.find(role)) {
                sk.bones[i].x = *x;
                sk.bones[i].y = *y;
            }
        }
        for (key, v) in &self.angles {
            if let Some(role) = BoneRole::from_key(key) {
                if let Some(i) = sk.find(role) {
                    sk.bones[i].angle = *v;
                }
            }
        }
    }
}
pub const DRAG_RAD_PER_PX: f32 = 0.012;
pub fn aim_angle(sk: &crate::skeleton::Skeleton, bone: usize, px: f32, py: f32) -> f32 {
    let (hx, hy) = sk.world(bone);
    let parent_rot = sk
        .bones
        .get(bone)
        .and_then(|b| b.parent)
        .map(|p| sk.world_angle(p))
        .unwrap_or(0.0);
    let world = (py - hy).atan2(px - hx) + std::f32::consts::FRAC_PI_2;
    world - parent_rot
}
pub fn slots_for(role: BoneRole) -> Vec<crate::parts::Slot> {
    use crate::parts::Slot;
    match role {
        BoneRole::Head => vec![Slot::Head, Slot::Hair, Slot::Accessory],
        BoneRole::Neck => vec![Slot::Head],
        BoneRole::Torso => vec![Slot::Torso],
        BoneRole::UpperArmL => vec![Slot::UpperArmL],
        BoneRole::UpperArmR => vec![Slot::UpperArmR],
        BoneRole::LowerArmL => vec![Slot::LowerArmL],
        BoneRole::LowerArmR => vec![Slot::LowerArmR],
        BoneRole::HandL => vec![Slot::HandL],
        BoneRole::HandR => vec![Slot::HandR],
        BoneRole::ThighL => vec![Slot::ThighL],
        BoneRole::ThighR => vec![Slot::ThighR],
        BoneRole::ShinL => vec![Slot::ShinL],
        BoneRole::ShinR => vec![Slot::ShinR],
        BoneRole::FootL => vec![Slot::FootL],
        BoneRole::FootR => vec![Slot::FootR],
        _ => Vec::new(),
    }
}
pub fn is_posable(b: &Bone) -> bool {
    !matches!(b.role, BoneRole::Root | BoneRole::Helper)
}
pub fn describe(sk: &crate::skeleton::Skeleton, i: usize) -> String {
    let Some(b) = sk.bones.get(i) else {
        return String::new();
    };
    format!(
        "{} · {:.0}° · {:.0}u",
        b.role.label(),
        b.angle.to_degrees(),
        b.len
    )
}
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LimbPose {
    #[serde(default)]
    pub bones: BonePose,
}
impl LimbPose {
    pub fn from_pose(_p: &Pose) -> Self {
        LimbPose::default()
    }
}
