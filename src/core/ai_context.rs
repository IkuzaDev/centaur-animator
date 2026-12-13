use crate::project::Project;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TaskStep {
    pub title: String,
    pub status: TaskStatus,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    InProgress,
    Completed,
}
pub fn validate_plan(steps: &[TaskStep]) -> Result<(), String> {
    if steps.is_empty()
        || steps.len() > 12
        || steps
            .iter()
            .any(|s| s.title.is_empty() || s.title.chars().count() > 160)
        || steps
            .iter()
            .filter(|s| s.status == TaskStatus::InProgress)
            .count()
            > 1
    {
        Err(
            "Rencana memerlukan 1–12 langkah, judul 1–160 karakter, maksimal satu in_progress"
                .into(),
        )
    } else {
        Ok(())
    }
}
pub fn search(p: &Project, query: &str) -> Result<serde_json::Value, String> {
    if query.trim().is_empty() || query.len() > 240 {
        return Err("Query pencarian memerlukan 1–240 byte".into());
    }
    let q = query.to_lowercase();
    let mut rows = Vec::new();
    for (i, h) in p.heroes.iter().enumerate() {
        if h.name.to_lowercase().contains(&q) {
            rows.push(serde_json::json!({"kind":"avatar_asset","index":i,"name":h.name}));
        }
        for (j, b) in h.skeleton.bones.iter().enumerate() {
            if format!("{} {} {:?}", b.name, b.role.lang_key(), b.role)
                .to_lowercase()
                .contains(&q)
            {
                rows.push(serde_json::json!({"kind":"bone","hero_asset":i,"index":j,"bone":b}));
            }
        }
    }
    for (i, a) in p.props.iter().enumerate() {
        if a.name.to_lowercase().contains(&q)
            || a.shapes.iter().any(|s| s.label.to_lowercase().contains(&q))
        {
            rows.push(serde_json::json!({"kind":"prop_asset","index":i,"asset":a}));
        }
    }
    for (i, s) in p.script.scenes.iter().enumerate() {
        if format!("{} {} {}", s.name, s.title, s.tag)
            .to_lowercase()
            .contains(&q)
        {
            rows.push(serde_json::json!({"kind":"scene","index":i,"scene":s}));
        }
    }
    for (i, l) in p.script.lines.iter().enumerate() {
        if l.text.to_lowercase().contains(&q) {
            rows.push(serde_json::json!({"kind":"line","index":i,"line":l}));
        }
    }
    let total = rows.len();
    rows.truncate(40);
    Ok(serde_json::json!({"matches":rows,"total":total,"truncated":total>40}))
}
pub fn tools() -> serde_json::Value {
    serde_json::json!([
     {"name":"inspect","access":"read","purpose":"Current scene/assets/rig/channel catalog"},
     {"name":"search_project","access":"read","arguments":{"query":"text, max 240 bytes"},"purpose":"Find props, scenes, narration and bones; returns real indices"},
     {"name":"inspect_frames","access":"read","arguments":{"placement":"index","start":"frame index","count":"1..120"}},
     {"name":"inspect_motion","access":"read","arguments":{"placement":"index","start":"seconds","end":"seconds","samples":"2..120"},"purpose":"Sample resolved pose, FK endpoints, holds and angular speed; numeric, not vision"},
     {"name":"animate_translation","access":"write","arguments":{"placement":"index","keys":"2..64 {time:seconds,x:project pixels,y:project pixels,easing:Smooth|Snap|Pop|Step}"},"purpose":"Move avatar across canvas while preserving limb/walk-cycle and facial animation; holds final position"},
     {"name":"animate_motion","access":"write","arguments":{"placement":"index","keys":"2..64 MotionKey {time:seconds,angles:{actual bone:radians},channels:{actual facial/body channel:value},easing:Smooth|Snap|Pop|Step}"},"purpose":"Bake eased waypoints to editable frames, preserving uncontrolled channels; can layer delayed head, elbow, gaze and blink motion"},
     {"name":"update_plan","access":"session","arguments":{"steps":"1..12 {title,status:pending|in_progress|completed}"},"purpose":"Persist observable work plan with chat memory; mark complete only after receipts"}
    ])
}
