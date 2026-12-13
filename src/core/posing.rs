use crate::{
    bodyparts,
    skeleton::{BoneRole, Skeleton},
};
pub fn move_joint(sk: &mut Skeleton, joint: usize, x: f32, y: f32) -> bool {
    let Some(bone) = sk.bones.get(joint) else {
        return false;
    };
    if bone.locked || !x.is_finite() || !y.is_finite() {
        return false;
    }
    let parent = bone.parent;
    let end = matches!(
        bone.role,
        BoneRole::HandL | BoneRole::HandR | BoneRole::FootL | BoneRole::FootR
    );
    if end {
        if let Some(lower) = parent {
            if let Some(upper) = sk.bones[lower].parent {
                if sk.bones[upper].locked || sk.bones[lower].locked {
                    return false;
                }
                let (ox, oy) = sk.world(upper);
                let l1 = sk.bones[upper].len.max(0.01);
                let l2 = sk.bones[lower].len.max(0.01);
                let dx = x - ox;
                let dy = y - oy;
                let distance = dx.hypot(dy).clamp((l1 - l2).abs() + 0.001, l1 + l2 - 0.001);
                let alpha = ((l1 * l1 + distance * distance - l2 * l2) / (2.0 * l1 * distance))
                    .clamp(-1.0, 1.0)
                    .acos();
                let old = sk.world_angle(lower) - sk.world_angle(upper);
                let bend = if old < 0.0 { -1.0 } else { 1.0 };
                let a1 = dy.atan2(dx) - bend * alpha;
                let ex = ox + a1.cos() * l1;
                let ey = oy + a1.sin() * l1;
                let tx = ox + dx / dx.hypot(dy).max(0.001) * distance;
                let ty = oy + dy / dx.hypot(dy).max(0.001) * distance;
                let a2 = (ty - ey).atan2(tx - ex);
                let ancestor = sk.bones[upper]
                    .parent
                    .map(|p| sk.world_angle(p))
                    .unwrap_or(0.0);
                let base = if sk.bones[upper].dir < 0.0 {
                    std::f32::consts::FRAC_PI_2
                } else {
                    -std::f32::consts::FRAC_PI_2
                };
                sk.bones[upper].angle = a1 - base - ancestor;
                let lower_base = if sk.bones[lower].dir < 0.0 {
                    std::f32::consts::FRAC_PI_2
                } else {
                    -std::f32::consts::FRAC_PI_2
                };
                sk.bones[lower].angle = a2 - lower_base - sk.world_angle(upper);
                return true;
            }
        }
    }
    if let Some(parent) = parent {
        if sk.bones[parent].locked {
            return false;
        }
        sk.bones[parent].angle = bodyparts::aim_angle(sk, parent, x, y);
        true
    } else {
        false
    }
}
pub fn rotate_delta(sk: &mut Skeleton, joint: usize, dx: f32, precise: bool, flip: bool) -> bool {
    let Some(b) = sk.bones.get_mut(joint) else {
        return false;
    };
    if b.locked {
        return false;
    }
    b.angle += dx * if precise { 0.002 } else { 0.012 } * if flip { -1.0 } else { 1.0 };
    true
}
