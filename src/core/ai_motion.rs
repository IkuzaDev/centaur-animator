use crate::{
    ai_controls,
    keyframe::{self, Interp, Key2},
    project::Project,
    rig::Pose,
    skeleton::BoneRole,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MotionKey {
    pub time: f32,
    #[serde(default)]
    pub angles: BTreeMap<String, f32>,
    #[serde(default)]
    pub channels: BTreeMap<String, f32>,
    #[serde(default)]
    pub easing: Interp,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TranslationKey {
    pub time: f32,
    pub x: f32,
    pub y: f32,
    #[serde(default)]
    pub easing: Interp,
}
pub fn translate(
    p: &mut Project,
    placement: usize,
    keys: &[TranslationKey],
) -> Result<usize, String> {
    hero(p, placement)?;
    p.validate()?;
    if !(2..=64).contains(&keys.len()) {
        return Err("animate_translation membutuhkan 2–64 titik".into());
    }
    let mut previous = -1.0;
    for k in keys {
        if !k.time.is_finite()
            || k.time < 0.0
            || k.time <= previous
            || k.time > p.duration
            || k.time > 3600.0
            || ![k.x, k.y]
                .iter()
                .all(|v| v.is_finite() && v.abs() <= 32768.0)
        {
            return Err("Titik perpindahan: DETIK berurutan dalam durasi proyek; X/Y finite -32768..32768 piksel".into());
        }
        previous = k.time;
    }
    let first = (keys[0].time * p.fps).round() as usize;
    let last = (keys.last().unwrap().time * p.fps)
        .round()
        .min((p.duration * p.fps).ceil() - 1.0) as usize;
    if first >= last {
        return Err("Perpindahan membutuhkan dua frame berbeda".into());
    }
    let original = p.clone();
    let mut result = p.clone();
    let waypoints: Vec<MotionKey> = keys
        .iter()
        .map(|k| MotionKey {
            time: k.time,
            angles: BTreeMap::new(),
            channels: BTreeMap::new(),
            easing: k.easing,
        })
        .collect();
    animate(&mut result, placement, &waypoints)?;
    let has_future = original.anim.get(&placement).is_some_and(|track| {
        track
            .iter()
            .any(|k| k.t > last as f32 / p.fps && k.position.is_some())
    });
    for (i, frame) in result
        .anim
        .get_mut(&placement)
        .unwrap()
        .iter_mut()
        .enumerate()
    {
        if i < first {
            frame.position =
                crate::anim::placement_at(&original, placement, frame.t).map(|pl| [pl.x, pl.y]);
            continue;
        }
        if i > last && has_future {
            continue;
        }
        let t = frame.t.clamp(keys[0].time, keys.last().unwrap().time);
        let left = keys
            .partition_point(|k| k.time <= t)
            .saturating_sub(1)
            .min(keys.len() - 2);
        let right = left + 1;
        let f = keyframe::ease(
            (t - keys[left].time) / (keys[right].time - keys[left].time),
            keys[right].easing,
        );
        frame.position = Some([
            keys[left].x + (keys[right].x - keys[left].x) * f,
            keys[left].y + (keys[right].y - keys[left].y) * f,
        ]);
    }
    result.validate()?;
    *p = result;
    Ok(last - first + 1)
}
fn hero(p: &Project, placement: usize) -> Result<&crate::rig::Hero, String> {
    p.hero_placements
        .get(placement)
        .and_then(|pl| p.heroes.get(pl.hero_index))
        .ok_or_else(|| "Avatar tidak ditemukan".into())
}
pub fn validate(keys: &[MotionKey], p: &Project, placement: usize) -> Result<(), String> {
    let h = hero(p, placement)?;
    if keys.len() < 2 || keys.len() > 64 {
        return Err("animate_motion membutuhkan 2–64 waypoint".into());
    }
    let mut previous = -1.0;
    for k in keys {
        if !k.time.is_finite()
            || k.time < 0.0
            || k.time <= previous
            || k.time > p.duration.max(0.0)
            || k.time > 3600.0
        {
            return Err("Waypoint memakai DETIK berurutan di dalam durasi proyek".into());
        }
        previous = k.time;
        ai_controls::pose_channels(Pose::default(), &k.channels, None)?;
        for (name, value) in &k.angles {
            let role = BoneRole::ALL
                .into_iter()
                .find(|r| r.lang_key() == name || format!("{r:?}") == *name)
                .ok_or_else(|| format!("Tulang {name} tidak dikenal"))?;
            let b = h
                .skeleton
                .find(role)
                .ok_or_else(|| format!("Tulang {name} tidak ada pada rig"))?;
            if h.skeleton.bones[b].locked
                || !value.is_finite()
                || value.abs() > std::f32::consts::PI
            {
                return Err(format!(
                    "Tulang {name} terkunci atau sudut di luar -PI..PI radian"
                ));
            }
        }
    }
    Ok(())
}
fn canonical(name: &str) -> String {
    BoneRole::ALL
        .into_iter()
        .find(|r| r.lang_key() == name || format!("{r:?}") == name)
        .map(|r| r.lang_key().to_string())
        .unwrap_or_else(|| name.to_string())
}
fn pose_values(p: Pose) -> BTreeMap<String, f32> {
    BTreeMap::from([
        ("brow".into(), p.brow),
        ("eye_l".into(), p.eye_l),
        ("eye_r".into(), p.eye_r),
        ("blink".into(), p.blink),
        ("jaw".into(), p.mouth.jaw),
        ("wide".into(), p.mouth.wide),
        ("round".into(), p.mouth.round),
        ("curve".into(), p.mouth.curve),
        ("teeth".into(), p.mouth.teeth),
        ("blush".into(), p.blush),
        ("head_tilt".into(), p.head_tilt),
        ("head_turn".into(), p.head_turn),
        ("look_x".into(), p.look.0),
        ("look_y".into(), p.look.1),
        ("spine_lean".into(), p.spine_lean),
        ("spine_twist".into(), p.spine_twist),
    ])
}
pub fn animate(p: &mut Project, placement: usize, keys: &[MotionKey]) -> Result<usize, String> {
    validate(keys, p, placement)?;
    let h = hero(p, placement)?.clone();
    let fps = p.fps;
    let first = (keys[0].time * fps).round() as usize;
    let last = (keys.last().unwrap().time * fps)
        .round()
        .min((p.duration * fps).ceil() - 1.0) as usize;
    if first >= last {
        return Err("Gerakan membutuhkan setidaknya dua frame yang berbeda".into());
    }
    let original = p.anim.get(&placement).cloned().unwrap_or_default();
    let count = original
        .len()
        .max(
            original
                .last()
                .map_or(0, |k| (k.t * fps).round() as usize + 1),
        )
        .max(last + 1);
    let other = p
        .anim
        .iter()
        .filter(|(id, _)| **id != placement)
        .map(|(_, v)| v.len())
        .sum::<usize>();
    if count > 108000 || other.saturating_add(count) > 108000 {
        return Err("Batas keyframe 108000 terlampaui".into());
    }
    let sample_pose = |t| {
        keyframe::sample(
            &original,
            |i| {
                h.expressions
                    .get(i)
                    .map(Pose::from_expression)
                    .unwrap_or_default()
            },
            t,
        )
        .unwrap_or_else(|| {
            h.expressions
                .first()
                .map(Pose::from_expression)
                .unwrap_or_default()
        })
    };
    let base_skeleton = keyframe::sample_skeleton(&original, &h.skeleton, keys[0].time)
        .unwrap_or_else(|| h.skeleton.clone());
    let controlled_bones: BTreeSet<String> = keys
        .iter()
        .flat_map(|k| k.angles.keys().map(|n| canonical(n)))
        .collect();
    let controlled_channels: BTreeSet<String> = keys
        .iter()
        .flat_map(|k| k.channels.keys().cloned())
        .collect();
    let mut angles: BTreeMap<String, f32> = base_skeleton
        .bones
        .iter()
        .map(|b| (b.role.lang_key().into(), b.angle))
        .collect();
    let mut channels = pose_values(sample_pose(keys[0].time));
    let mut states = Vec::new();
    for k in keys {
        for (n, v) in &k.angles {
            angles.insert(canonical(n), *v);
        }
        channels.extend(k.channels.clone());
        states.push((angles.clone(), channels.clone()));
    }
    let mut dense = Vec::with_capacity(count);
    for i in 0..count {
        let t = i as f32 / fps;
        if let Some(k) = original.get(i).filter(|k| (k.t - t).abs() < 0.1 / fps) {
            dense.push(k.clone());
            continue;
        }
        let pose = sample_pose(t);
        let mut k = Key2::capture(t, 0, &Pose::default(), &pose);
        ai_controls::write_channels(&mut k, &pose, &pose_values(pose), Some(pose.arc));
        let sk = keyframe::sample_skeleton(&original, &h.skeleton, t)
            .unwrap_or_else(|| h.skeleton.clone());
        k.position = crate::anim::placement_at(p, placement, t).map(|pl| [pl.x, pl.y]);
        k.bones.capture(&sk);
        k.interp = Interp::Step;
        dense.push(k);
    }
    for i in first..=last {
        let t = (i as f32 / fps).clamp(keys[0].time, keys.last().unwrap().time);
        let left = keys
            .partition_point(|k| k.time <= t)
            .saturating_sub(1)
            .min(keys.len() - 2);
        let right = left + 1;
        let f = keyframe::ease(
            (t - keys[left].time) / (keys[right].time - keys[left].time),
            keys[right].easing,
        );
        let k = &mut dense[i];
        k.interp = Interp::Step;
        for name in &controlled_bones {
            let a = states[left].0[name];
            let b = states[right].0[name];
            k.bones.angles.insert(
                name.clone(),
                (a + (b - a) * f).clamp(-std::f32::consts::PI, std::f32::consts::PI),
            );
        }
        let ranges = ai_controls::channel_ranges();
        let values = controlled_channels
            .iter()
            .map(|n| {
                let a = states[left].1[n];
                let b = states[right].1[n];
                let range = ranges[n].as_array().unwrap();
                (
                    n.clone(),
                    (a + (b - a) * f).clamp(
                        range[0].as_f64().unwrap() as f32,
                        range[1].as_f64().unwrap() as f32,
                    ),
                )
            })
            .collect();
        let pose = ai_controls::pose_channels(sample_pose(t), &values, None)?;
        ai_controls::write_channels(k, &pose, &values, None);
    }
    p.anim.insert(placement, dense);
    Ok(last - first + 1)
}
pub fn inspect(
    p: &Project,
    placement: usize,
    start: f32,
    end: f32,
    samples: usize,
) -> Result<serde_json::Value, String> {
    let h = hero(p, placement)?;
    if !start.is_finite()
        || !end.is_finite()
        || start < 0.0
        || end <= start
        || end > p.duration
        || !(2..=120).contains(&samples)
    {
        return Err(
            "inspect_motion membutuhkan rentang DETIK dalam proyek dan 2–120 sampel".into(),
        );
    }
    let keys = p.anim.get(&placement).map(Vec::as_slice).unwrap_or(&[]);
    let mut frames = Vec::new();
    let mut max_speed = 0.0f32;
    let mut previous: Option<Vec<f32>> = None;
    let mut held = 0usize;
    for i in 0..samples {
        let t = start + (end - start) * i as f32 / (samples - 1) as f32;
        let sk =
            keyframe::sample_skeleton(keys, &h.skeleton, t).unwrap_or_else(|| h.skeleton.clone());
        let angles: Vec<f32> = sk.bones.iter().map(|b| b.angle).collect();
        if let Some(a) = &previous {
            let delta = a
                .iter()
                .zip(&angles)
                .map(|(a, b)| (b - a).abs())
                .fold(0.0, f32::max);
            max_speed = max_speed.max(delta * (samples - 1) as f32 / (end - start));
            if delta < 1e-4 {
                held += 1;
            }
        }
        previous = Some(angles);
        let pose = crate::anim::pose_resolved(p, placement, t);
        frames.push(serde_json::json!({"time":t,"position":crate::anim::placement_at(p,placement,t).map(|pl|[pl.x,pl.y]),"channels":pose_values(pose),"bones":sk.bones.iter().enumerate().map(|(i,b)|serde_json::json!({"role":b.role.lang_key(),"angle":b.angle,"world":sk.world(i),"tip":sk.bone_tip_world(i)})).collect::<Vec<_>>()}));
    }
    Ok(
        serde_json::json!({"placement":placement,"samples":frames,"max_sampled_angular_speed_rad_s":max_speed,"held_skeleton_fraction":held as f32/(samples-1) as f32,"review":"Numeric samples, not visual perception. Holds may be intentional; inspect at frame rate for jumps. Face/audio channels reported after actual sampler."}),
    )
}
