use crate::{
    keyframe::{Interp, Key2},
    project::Project,
    rig::{EyeArc, Pose},
};
use std::collections::BTreeMap;
pub fn merge_known(
    target: &mut serde_json::Value,
    patch: &serde_json::Value,
    path: &str,
) -> Result<(), String> {
    if let (Some(dst), Some(src)) = (target.as_object_mut(), patch.as_object()) {
        for (key, value) in src {
            let child = dst
                .get_mut(key)
                .ok_or_else(|| format!("Field {path}.{key} tidak dikenal"))?;
            merge_known(child, value, &format!("{path}.{key}"))?;
        }
    } else {
        *target = patch.clone();
    }
    Ok(())
}
pub fn validate_hero(h: &crate::rig::Hero) -> Result<(), String> {
    let values = serde_json::to_value(&h.proportions).map_err(|e| e.to_string())?;
    for (name, v) in values.as_object().ok_or("Proporsi tidak valid")? {
        let n = v.as_f64().ok_or("Proporsi harus finite")?;
        if n.abs() > 8192.0 {
            return Err(format!("Proporsi {name} terlalu besar"));
        }
    }
    if [
        h.proportions.head_r,
        h.proportions.head_ry_ratio,
        h.proportions.upper_arm,
        h.proportions.fore_arm,
        h.proportions.hand_r,
        h.proportions.thigh,
        h.proportions.shin,
        h.proportions.torso_w,
    ]
    .iter()
    .any(|v| !v.is_finite() || *v <= 0.0)
    {
        return Err("Dimensi rig harus positif dan finite".into());
    }
    let palette = serde_json::to_value(&h.palette).map_err(|e| e.to_string())?;
    for v in palette.as_object().ok_or("Palet tidak valid")?.values() {
        let s = v.as_str().ok_or("Warna palet tidak valid")?;
        if s.len() != 7 || !s.starts_with('#') || !s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("Warna palet harus #RRGGBB".into());
        }
    }
    if h.expressions.is_empty() || h.expressions.len() > 128 {
        return Err("Avatar membutuhkan 1–128 ekspresi".into());
    }
    for e in &h.expressions {
        if e.name.len() > 240
            || [e.brow, e.eye, e.curve, e.blush, e.tilt]
                .iter()
                .any(|v| !v.is_finite())
            || !(-1.0..=1.0).contains(&e.brow)
            || !(0.0..=1.6).contains(&e.eye)
            || !(-1.0..=1.0).contains(&e.curve)
            || !(0.0..=1.0).contains(&e.blush)
            || e.tilt.abs() > 0.75
        {
            return Err("Parameter ekspresi tidak valid".into());
        }
    }
    if h.skeleton.bones.iter().any(|b| {
        b.name.len() > 240
            || !b.dir.is_finite()
            || ![-1.0, 1.0].contains(&b.dir)
            || b.x.abs() > 8192.0
            || b.y.abs() > 8192.0
            || b.angle.abs() > std::f32::consts::TAU
    }) {
        return Err("Parameter tulang tidak valid".into());
    }
    let library = crate::parts::PartLibrary::default();
    for (slot, id) in &h.outfit.slots {
        if !id.is_empty() && library.for_slot(id, *slot).is_none() {
            return Err(format!("Part {id} tidak kompatibel dengan {slot:?}"));
        }
    }
    Ok(())
}
pub fn validate_script(p: &Project, script: &crate::scene::Script) -> Result<(), String> {
    if script.lines.len() > 2400 || script.scenes.len() > 1200 {
        return Err("Naskah terlalu besar".into());
    }
    for line in &script.lines {
        if line.text.len() > 16000
            || line.say.len() > 16000
            || !line.dur.is_finite()
            || line.dur < 0.0
            || line.dur > 3600.0
        {
            return Err("Baris naskah tidak valid".into());
        }
    }
    for s in &script.scenes {
        if !s.t0.is_finite()
            || !s.t1.is_finite()
            || s.t0 < 0.0
            || s.t1 <= s.t0
            || s.t1 > 3600.0
            || s.placement >= p.hero_placements.len()
            || s.line.is_some_and(|i| i >= script.lines.len())
            || s.bg.len() != 7
            || !s.bg.starts_with('#')
            || !s.bg[1..].bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err("Scene naskah tidak valid".into());
        }
    }
    Ok(())
}
pub fn validate_key(p: &Project, placement: usize, k: &Key2) -> Result<(), String> {
    let h = p
        .hero_placements
        .get(placement)
        .and_then(|pl| p.heroes.get(pl.hero_index))
        .ok_or("Avatar tidak ditemukan")?;
    if k.expression >= h.expressions.len() || !k.t.is_finite() || k.t < 0.0 {
        return Err("Ekspresi atau waktu keyframe tidak valid".into());
    }
    let mut pose = Pose::from_expression(&h.expressions[k.expression]);
    k.apply(&mut pose);
    let channels = BTreeMap::from([
        ("brow".into(), pose.brow),
        ("eye_l".into(), pose.eye_l),
        ("eye_r".into(), pose.eye_r),
        ("blink".into(), pose.blink),
        ("jaw".into(), pose.mouth.jaw),
        ("wide".into(), pose.mouth.wide),
        ("round".into(), pose.mouth.round),
        ("curve".into(), pose.mouth.curve),
        ("teeth".into(), pose.mouth.teeth),
        ("blush".into(), pose.blush),
        ("head_tilt".into(), pose.head_tilt),
        ("head_turn".into(), pose.head_turn),
        ("look_x".into(), pose.look.0),
        ("look_y".into(), pose.look.1),
        ("spine_lean".into(), pose.spine_lean),
        ("spine_twist".into(), pose.spine_twist),
    ]);
    pose_channels(Pose::default(), &channels, None)?;
    for (name, angle) in &k.bones.angles {
        if !angle.is_finite()
            || angle.abs() > std::f32::consts::TAU
            || !h.skeleton.bones.iter().any(|b| b.role.lang_key() == name)
        {
            return Err(format!("Angle tulang {name} tidak valid"));
        }
    }
    for (name, pos) in &k.bones.positions {
        if pos.iter().any(|v| !v.is_finite() || v.abs() > 8192.0)
            || !h.skeleton.bones.iter().any(|b| b.role.lang_key() == name)
        {
            return Err(format!("Posisi tulang {name} tidak valid"));
        }
    }
    if [
        pose.arm_front.upper,
        pose.arm_front.lower,
        pose.arm_back.upper,
        pose.arm_back.lower,
        pose.leg_front.hip,
        pose.leg_front.knee,
        pose.leg_back.hip,
        pose.leg_back.knee,
    ]
    .iter()
    .any(|v| !v.is_finite() || v.abs() > std::f32::consts::TAU)
    {
        return Err("Angle anggota tubuh tidak valid".into());
    }
    Ok(())
}
pub fn channel_ranges() -> serde_json::Value {
    serde_json::json!({
     "brow":[-1.0,1.0],"eye_l":[0.0,1.6],"eye_r":[0.0,1.6],"blink":[0.0,1.0],
     "jaw":[0.0,1.0],"wide":[0.0,1.0],"round":[0.0,1.0],"curve":[-1.0,1.0],"teeth":[0.0,1.0],"blush":[0.0,1.0],
     "head_tilt":[-0.6,0.6],"head_turn":[-1.0,1.0],"look_x":[-30.0,30.0],"look_y":[-30.0,30.0],
     "spine_lean":[-0.6,0.6],"spine_twist":[-0.6,0.6]
    })
}
pub fn pose_channels(
    mut pose: Pose,
    channels: &BTreeMap<String, f32>,
    arc: Option<EyeArc>,
) -> Result<Pose, String> {
    let ranges = channel_ranges();
    for (name, v) in channels {
        let range = ranges.get(name).and_then(|v| v.as_array()).ok_or_else(|| {
            format!("Channel '{name}' tidak dikenal; gunakan capabilities.pose_channels")
        })?;
        if !v.is_finite()
            || *v < (range[0].as_f64().unwrap() as f32)
            || *v > (range[1].as_f64().unwrap() as f32)
        {
            return Err(format!(
                "Channel {name} di luar rentang {}..{}",
                range[0], range[1]
            ));
        }
        match name.as_str() {
            "brow" => pose.brow = *v,
            "eye_l" => pose.eye_l = *v,
            "eye_r" => pose.eye_r = *v,
            "blink" => pose.blink = *v,
            "jaw" => pose.mouth.jaw = *v,
            "wide" => pose.mouth.wide = *v,
            "round" => pose.mouth.round = *v,
            "curve" => pose.mouth.curve = *v,
            "teeth" => pose.mouth.teeth = *v,
            "blush" => pose.blush = *v,
            "head_tilt" => pose.head_tilt = *v,
            "head_turn" => pose.head_turn = *v,
            "look_x" => pose.look.0 = *v,
            "look_y" => pose.look.1 = *v,
            "spine_lean" => pose.spine_lean = *v,
            "spine_twist" => pose.spine_twist = *v,
            _ => unreachable!(),
        }
    }
    if let Some(arc) = arc {
        pose.arc = arc;
    }
    Ok(pose)
}
pub fn ensure_frames(p: &mut Project, placement: usize, end: usize) -> Result<(), String> {
    if !p.fps.is_finite() || p.fps < 1.0 {
        return Err("FPS tidak valid".into());
    }
    let hero = p
        .hero_placements
        .get(placement)
        .and_then(|pl| p.heroes.get(pl.hero_index))
        .ok_or("Avatar tidak ditemukan")?
        .clone();
    let total = p
        .anim
        .iter()
        .filter(|(i, _)| **i != placement)
        .map(|(_, v)| v.len())
        .sum::<usize>();
    let current = p.anim.get(&placement).map_or(0, Vec::len);
    if end >= 108000 || total.saturating_add(current.max(end + 1)) > 108000 {
        return Err("Batas 108000 keyframe terlampaui".into());
    }
    let keys = p.anim.entry(placement).or_default();
    while keys.len() <= end {
        let time = keys.len() as f32 / p.fps;
        let mut key = if let Some(last) = keys.last() {
            last.clone()
        } else {
            let mut k = Key2::new(time, 0);
            k.capture_bones(&hero);
            k
        };
        key.t = time;
        key.interp = Interp::Step;
        keys.push(key);
    }
    p.duration = p.duration.max((end + 1) as f32 / p.fps);
    Ok(())
}
pub fn face_frames(
    p: &mut Project,
    placement: usize,
    time: f32,
    until: Option<f32>,
    channels: &BTreeMap<String, f32>,
    arc: Option<EyeArc>,
) -> Result<(), String> {
    let end = until.unwrap_or(time);
    if !time.is_finite() || !end.is_finite() || time < 0.0 || end < time || end > 3600.0 {
        return Err("Rentang frame wajah tidak valid".into());
    }
    pose_channels(Pose::default(), channels, arc)?;
    let first = (time * p.fps).round() as usize;
    let last = (end * p.fps).round() as usize;
    let current = p.anim.get(&placement).map_or(0, Vec::len);
    let limit = if current > 0 {
        current.saturating_sub(1) as f32 / p.fps
    } else {
        p.render_duration()
    };
    if end > limit + 0.5 / p.fps {
        return Err(format!("face.time/until memakai DETIK: akhir {end}s melampaui timeline {limit:.3}s. Untuk indeks frame gunakan face_frames dengan start/end, bukan face.time/until."));
    }
    ensure_frames(p, placement, last)?;
    for index in first..=last {
        let key = &p.anim[&placement][index];
        let hero = &p.heroes[p.hero_placements[placement].hero_index];
        let mut sample = hero
            .expressions
            .get(key.expression)
            .map(Pose::from_expression)
            .unwrap_or_default();
        key.apply(&mut sample);
        let pose = pose_channels(sample, channels, arc)?;
        let key = &mut p.anim.get_mut(&placement).unwrap()[index];
        write_channels(key, &pose, channels, arc);
    }
    Ok(())
}
pub fn write_channels(
    key: &mut Key2,
    pose: &Pose,
    channels: &BTreeMap<String, f32>,
    arc: Option<EyeArc>,
) {
    for name in channels.keys() {
        match name.as_str() {
            "brow" => key.brow = Some(pose.brow),
            "eye_l" => key.eye_l = Some(pose.eye_l),
            "eye_r" => key.eye_r = Some(pose.eye_r),
            "blink" => key.blink = Some(pose.blink),
            "look_x" | "look_y" => key.look = Some([pose.look.0, pose.look.1]),
            "jaw" => key.jaw = Some(pose.mouth.jaw),
            "wide" => key.wide = Some(pose.mouth.wide),
            "round" => key.round = Some(pose.mouth.round),
            "curve" => key.curve = Some(pose.mouth.curve),
            "teeth" => key.teeth = Some(pose.mouth.teeth),
            "blush" => key.blush = Some(pose.blush),
            "head_tilt" => key.tilt = Some(pose.head_tilt),
            "head_turn" => key.head_turn = Some(pose.head_turn),
            "spine_lean" => key.spine_lean = Some(pose.spine_lean),
            "spine_twist" => key.spine_twist = Some(pose.spine_twist),
            _ => unreachable!(),
        }
    }
    if let Some(arc) = arc {
        key.arc = Some(arc);
    }
}
