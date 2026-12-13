use crate::project::{Key, Project};
use crate::rig::Pose;
pub fn placement_at(p: &Project, index: usize, t: f32) -> Option<crate::project::HeroPlacement> {
    let mut pl = p.hero_placements.get(index)?.clone();
    if !t.is_finite() {
        return Some(pl);
    }
    if let Some(keys) = p.anim.get(&index) {
        let split = keys.partition_point(|k| k.t <= t);
        let before = keys[..split].iter().rev().find(|k| k.position.is_some());
        let after = keys[split..].iter().find(|k| k.position.is_some());
        if let Some(a) = before.or(after) {
            let mut xy = a.position?;
            if let Some(b) = after.filter(|b| b.t > a.t) {
                let f = crate::keyframe::ease((t - a.t) / (b.t - a.t), b.interp);
                let target = b.position?;
                xy = [
                    xy[0] + (target[0] - xy[0]) * f,
                    xy[1] + (target[1] - xy[1]) * f,
                ];
            }
            pl.x = xy[0];
            pl.y = xy[1];
        }
    }
    Some(pl)
}
pub fn set_position_at(p: &mut Project, index: usize, t: f32, xy: [f32; 2]) -> Result<(), String> {
    if !t.is_finite() || t < 0.0 || xy.iter().any(|v| !v.is_finite() || v.abs() > 32768.0) {
        return Err("Posisi frame tidak valid".into());
    }
    let pl = p
        .hero_placements
        .get_mut(index)
        .ok_or("Avatar tidak ditemukan")?;
    if let Some(keys) = p.anim.get_mut(&index).filter(|v| !v.is_empty()) {
        if keys.iter().all(|k| k.position.is_none()) {
            for k in keys.iter_mut() {
                k.position = Some([pl.x, pl.y]);
            }
        }
        let i = keys
            .partition_point(|k| k.t <= t + 0.00001)
            .saturating_sub(1);
        keys[i].position = Some(xy);
    } else {
        pl.x = xy[0];
        pl.y = xy[1];
    }
    Ok(())
}
pub fn pose_at(project: &Project, placement: usize, t: f32) -> Pose {
    let Some(track) = project.tracks.iter().find(|tr| tr.placement == placement) else {
        return Pose::default();
    };
    if track.keys.is_empty() {
        return Pose::default();
    }
    let mut ka: Option<&Key> = None;
    let mut kb: Option<&Key> = None;
    for k in &track.keys {
        if k.t <= t {
            ka = Some(k);
        } else {
            kb = Some(k);
            break;
        }
    }
    let ka = ka.unwrap_or(&track.keys[0]);
    let Some(pl) = project.hero_placements.get(placement) else {
        return Pose::default();
    };
    let ea = project.expression_of(pl, ka.expression);
    let mut pa = Pose::from_expression(&ea);
    apply(&mut pa, ka);
    if let Some(kb) = kb {
        let eb = project.expression_of(pl, kb.expression);
        let mut pb = Pose::from_expression(&eb);
        apply(&mut pb, kb);
        let span = (kb.t - ka.t).max(0.001);
        let mut f = ((t - ka.t) / span).clamp(0.0, 1.0);
        f = f * f * (3.0 - 2.0 * f);
        return Pose::lerp(pa, pb, f);
    }
    pa
}
pub fn apply(p: &mut Pose, k: &Key) {
    if let Some(v) = k.brow {
        p.brow = v;
    }
    if let Some(v) = k.eye {
        p.eye_l = v;
        p.eye_r = v;
    }
    if let Some(v) = k.curve {
        p.mouth.curve = v;
    }
    if let Some(v) = k.blush {
        p.blush = v;
    }
    if let Some(v) = k.tilt {
        p.head_tilt = v * 0.8;
    }
    if let Some(v) = k.jaw {
        p.mouth.jaw = v;
    }
    if let Some(v) = k.arm_front {
        p.arm_front = crate::rig::Limb {
            upper: v[0],
            lower: v[1],
        };
    }
    if let Some(v) = k.arm_back {
        p.arm_back = crate::rig::Limb {
            upper: v[0],
            lower: v[1],
        };
    }
    if let Some(v) = k.leg_front {
        p.leg_front = crate::rig::Leg {
            hip: v[0],
            knee: v[1],
        };
    }
    if let Some(v) = k.leg_back {
        p.leg_back = crate::rig::Leg {
            hip: v[0],
            knee: v[1],
        };
    }
    if let Some(v) = k.spine_lean {
        p.spine_lean = v;
    }
    if let Some(v) = k.spine_twist {
        p.spine_twist = v;
    }
    if let Some(v) = k.head_turn {
        p.head_turn = v;
    }
    if let Some(v) = k.wide {
        p.mouth.wide = v;
    }
    if let Some(v) = k.round {
        p.mouth.round = v;
    }
    if let Some(v) = k.teeth {
        p.mouth.teeth = v;
    }
    if let Some(v) = k.arc {
        p.arc = v;
    }
}
pub fn with_envelope(project: &Project, mut p: Pose, t: f32) -> Pose {
    if !project.envelope.jaw.is_empty() {
        let (jaw, wide, round) = project.envelope.sample(t);
        p.mouth.jaw = jaw;
        p.mouth.wide = wide;
        p.mouth.round = round;
        p.mouth.teeth = if jaw > 0.45 { 0.55 } else { 0.0 };
    }
    p
}
pub fn pose_resolved(project: &Project, placement: usize, t: f32) -> Pose {
    let Some(pl) = project.hero_placements.get(placement) else {
        return Pose::default();
    };
    let hero = project.heroes.get(pl.hero_index);
    if let Some(keys) = project.anim.get(&placement) {
        if !keys.is_empty() {
            let preset_of = |i: usize| -> Pose {
                hero.and_then(|h| h.expressions.get(i))
                    .map(Pose::from_expression)
                    .unwrap_or_default()
            };
            if let Some(p) = crate::keyframe::sample(keys, preset_of, t) {
                return with_envelope(project, p, t);
            }
        }
    }
    let p = pose_at(project, placement, t);
    with_envelope(project, p, t)
}
