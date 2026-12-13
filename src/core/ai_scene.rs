use crate::{
    keyframe::{Interp, Key2},
    project::{Project, PropPlacement},
    rig::Prop,
    scene::{Line, Scene},
    skeleton::BoneRole,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io::Read, time::Duration};
#[derive(Clone)]
pub struct Config {
    pub base_url: String,
    pub model: String,
    pub api_key: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub scenes: Vec<Beat>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beat {
    pub title: String,
    pub narration: String,
    pub duration: f32,
    pub background: String,
    #[serde(default)]
    pub poses: Vec<PoseKey>,
    #[serde(default)]
    pub props: Vec<SceneProp>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoseKey {
    pub time: f32,
    #[serde(default)]
    pub easing: Interp,
    #[serde(default)]
    pub angles: BTreeMap<String, f32>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneProp {
    pub asset: Prop,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    #[serde(default)]
    pub rotation: f32,
}
pub fn endpoint(base: &str) -> Result<reqwest::Url, String> {
    let mut url =
        reqwest::Url::parse(base.trim()).map_err(|_| "Base URL tidak valid".to_string())?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("Gunakan URL HTTP/HTTPS tanpa kredensial, query, atau fragment".into());
    }
    let path = url.path().trim_end_matches('/');
    let path = if path.ends_with("/chat/completions") {
        path.to_string()
    } else if path.is_empty() {
        "/v1/chat/completions".into()
    } else {
        format!("{path}/chat/completions")
    };
    url.set_path(&path);
    Ok(url)
}
const INSTRUCTION: &str = r##"You create editable 2D animation scenes for Mas Kacamata. Return ONLY a JSON object matching this schema, no prose:
{"scenes":[{"title":"Intro","narration":"Indonesian narration","duration":4,"background":"#EFE4CB","poses":[{"time":0,"angles":{"UpperArmR":0}},{"time":2,"angles":{"UpperArmR":-1.2}}],"props":[{"asset":{"name":"Card","shapes":[{"kind":"RoundRect","x":0,"y":0,"w":240,"h":140,"fill":"#E39A2D","line":4,"line_color":"#2B1B33","rotation":0,"label":""}]},"x":750,"y":800,"scale":1,"rotation":0}]}]}
Rules: 1-12 scenes; duration 1-30 seconds each; total <=120 seconds. Each scene <=8 props and <=24 pose keys. Coordinates use provided canvas dimensions. Host position is fixed; do not cover the host face. props kind Rect/RoundRect/Ellipse/Text. Text uses label and fill. Colors #RRGGBB. Dimensions 1..4096. Scale 0.05..4. Rotation is radians. Pose angles are relative radians -3.14..3.14 with exact bone names Root,Pelvis,Torso,Neck,Head,ShoulderL,ShoulderR,UpperArmL,UpperArmR,LowerArmL,LowerArmR,ThighL,ThighR,ShinL,ShinR,HandL,HandR,FootL,FootR,Helper,Accessory. Key times are local seconds, strictly increasing up to scene duration; include time 0. Each pose may include easing Smooth (default), Snap, Pop or Step. Smooth interpolates and bakes all frames; Step is only for intentional holds. Use anticipation, action, readable hold and recovery waypoints, offset head and forearm timing; do not use only two abrupt poses. Animate just one arm and keep the other resting. No URLs, code, images or external assets. Narration is text only, no audio generation. Preserve Mas Kacamata visual style."##;
pub fn generate(config: Config, prompt: String, width: u32, height: u32) -> Result<Plan, String> {
    if config.model.trim().is_empty() || prompt.trim().is_empty() {
        return Err("Model dan prompt wajib diisi".into());
    }
    if prompt.len() > 16000 {
        return Err("Prompt maksimal 16000 byte".into());
    }
    let content = complete(
        config,
        serde_json::json!([{"role":"system","content":INSTRUCTION},{"role":"user","content":format!("Canvas {width}x{height}.\n{prompt}")}]),
    )?;
    parse(&content)
}
pub fn complete(config: Config, messages: serde_json::Value) -> Result<String, String> {
    if config.model.trim().is_empty() {
        return Err("Model wajib diisi".into());
    }
    let url = endpoint(&config.base_url)?;
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(120))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "Gagal membuat klien HTTP".to_string())?;
    let mut req = client
        .post(url)
        .json(&serde_json::json!({"model":config.model.trim(),"stream":false,"messages":messages}));
    if !config.api_key.trim().is_empty() {
        req = req.bearer_auth(config.api_key.trim());
    }
    let response = req.send().map_err(|e| {
        if e.is_timeout() {
            "Permintaan AI timeout (120 detik)".to_string()
        } else {
            "Koneksi AI gagal; periksa URL, jaringan, dan sertifikat".into()
        }
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!(
            "AI HTTP {}; periksa model, API key, dan kuota",
            status.as_u16()
        ));
    }
    let mut bytes = Vec::new();
    response
        .take(2 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Gagal membaca respons AI".to_string())?;
    if bytes.len() > 2 * 1024 * 1024 {
        return Err("Respons AI melebihi 2 MiB".into());
    }
    let response: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|_| "Respons bukan JSON Chat Completions".to_string())?;
    let content = response
        .pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .ok_or("Respons AI tidak berisi choices[0].message.content")?;
    Ok(content.to_string())
}
pub fn parse(content: &str) -> Result<Plan, String> {
    let text = content.trim();
    let text = if text.starts_with("```") {
        text.split_once('\n')
            .and_then(|(_, s)| s.strip_suffix("```"))
            .ok_or("Blok JSON AI tidak lengkap")?
            .trim()
    } else {
        text
    };
    let plan: Plan = serde_json::from_str(text).map_err(|e| {
        format!(
            "Struktur scene AI tidak valid (baris {}, kolom {})",
            e.line(),
            e.column()
        )
    })?;
    plan.validate()?;
    Ok(plan)
}
fn color(c: &str) -> bool {
    c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
}
fn role(name: &str) -> Option<BoneRole> {
    BoneRole::ALL.into_iter().find(|r| format!("{r:?}") == name)
}
impl Plan {
    pub fn validate(&self) -> Result<(), String> {
        if self.scenes.is_empty() || self.scenes.len() > 12 {
            return Err("AI harus membuat 1–12 scene".into());
        }
        let mut total = 0.0;
        for s in &self.scenes {
            if !s.duration.is_finite()
                || !(1.0..=30.0).contains(&s.duration)
                || !color(&s.background)
                || s.title.len() > 240
                || s.narration.len() > 8000
                || s.props.len() > 8
                || s.poses.len() > 24
            {
                return Err("Durasi, warna, teks, atau jumlah objek scene AI tidak valid".into());
            }
            total += s.duration;
            let mut prev = -1.0;
            for p in &s.poses {
                if !p.time.is_finite()
                    || p.time < 0.0
                    || p.time > s.duration
                    || p.time <= prev
                    || p.angles.iter().any(|(n, a)| {
                        role(n).is_none() || !a.is_finite() || a.abs() > std::f32::consts::PI
                    })
                {
                    return Err(format!("Scene '{}': pose time={} DETIK harus berurutan, 0..={}s; sudut memakai radian -PI..PI dan nama tulang harus sesuai rig",s.title,p.time,s.duration));
                }
                prev = p.time;
            }
            for p in &s.props {
                crate::prop_maker::validate(&p.asset)?;
                if p.asset.shapes.len() > 64
                    || ![p.x, p.y, p.scale, p.rotation]
                        .iter()
                        .all(|v| v.is_finite())
                    || p.x.abs() > 8192.0
                    || p.y.abs() > 8192.0
                    || !(0.05..=4.0).contains(&p.scale)
                    || p.rotation.abs() > std::f32::consts::TAU
                {
                    return Err("Properti AI tidak valid".into());
                }
            }
        }
        if total > 120.0 {
            return Err("Total scene AI maksimal 120 detik".into());
        }
        Ok(())
    }
    pub fn append(&self, project: &Project, placement: usize) -> Result<Project, String> {
        self.validate()?;
        project.validate()?;
        let pl = project
            .hero_placements
            .get(placement)
            .ok_or("Pilih avatar untuk scene AI")?;
        let hero = project
            .heroes
            .get(pl.hero_index)
            .ok_or("Avatar tidak valid")?
            .clone();
        let mut out = project.clone();
        let mut at = out.script.duration();
        for keys in out.anim.values() {
            if let Some(k) = keys.last() {
                at = at.max(k.t + 1.0 / out.fps);
            }
        }
        for p in &out.prop_placements {
            at = at.max(p.t_out);
        }
        let frame = 1.0 / out.fps;
        at = (at * out.fps).ceil() / out.fps;
        for beat in &self.scenes {
            let duration = (beat.duration * out.fps).ceil() / out.fps;
            let line = out.script.lines.len();
            out.script.lines.push(Line {
                id: format!("ai-line-{}", line + 1),
                text: beat.narration.clone(),
                say: String::new(),
                dur: duration,
            });
            out.script.scenes.push(Scene {
                name: format!("ai-scene-{}", out.script.scenes.len() + 1),
                t0: at,
                t1: at + duration,
                title: beat.title.clone(),
                tag: String::new(),
                bg: beat.background.clone(),
                line: Some(line),
                placement,
            });
            let mut poses = beat.poses.clone();
            if poses.first().is_none_or(|p| p.time > 0.0) {
                poses.insert(
                    0,
                    PoseKey {
                        time: 0.0,
                        easing: Interp::Smooth,
                        angles: BTreeMap::new(),
                    },
                );
            }
            for i in 0..(duration * out.fps).round() as usize {
                let local = i as f32 / out.fps;
                let mut posed = hero.clone();
                let mut left = 0;
                while left + 1 < poses.len()
                    && poses[left + 1].time.min((duration - frame).max(0.0)) <= local + 1e-6
                {
                    left += 1;
                }
                let right = (left + 1).min(poses.len() - 1);
                let t0 = poses[left].time.min((duration - frame).max(0.0));
                let t1 = poses[right].time.min((duration - frame).max(0.0));
                let factor = if right == left || t1 <= t0 {
                    0.0
                } else {
                    crate::keyframe::ease((local - t0) / (t1 - t0), poses[right].easing)
                };
                let mut accumulated = BTreeMap::new();
                for waypoint in poses.iter().take(left + 1) {
                    accumulated.extend(waypoint.angles.clone());
                }
                for bone in &mut posed.skeleton.bones {
                    let name = format!("{:?}", bone.role);
                    let a = accumulated.get(&name).copied().unwrap_or(bone.angle);
                    let b = poses[right].angles.get(&name).copied().unwrap_or(a);
                    bone.angle =
                        (a + (b - a) * factor).clamp(-std::f32::consts::PI, std::f32::consts::PI);
                }
                let mut key = Key2::new(at + local, 0);
                key.interp = Interp::Step;
                key.capture_bones(&posed);
                out.anim.entry(placement).or_default().push(key);
            }
            for p in &beat.props {
                let id = out.props.len();
                out.props.push(p.asset.clone());
                out.prop_placements.push(PropPlacement {
                    prop_index: id,
                    x: p.x,
                    y: p.y,
                    scale: p.scale,
                    rotation: p.rotation,
                    visible: true,
                    t_in: at,
                    t_out: at + duration - frame * 0.01,
                });
            }
            at += duration;
        }
        out.duration = out.duration.max(at);
        out.validate()?;
        Ok(out)
    }
}
