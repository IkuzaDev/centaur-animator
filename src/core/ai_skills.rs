use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub description: String,
    pub instructions: String,
    pub enabled: bool,
}
pub fn defaults() -> Vec<Skill> {
    [
("director","Sutradara scene","Alur, narasi, dan komposisi","Break the request into coherent beats. Establish subject, action and duration. Keep titles concise, narration Indonesian and composition readable. Add scenes and actual animation keys, not just a written outline."),
("animator","Animator karakter","Pose, gesture, dan keyframe","Animate a single expressive arm while the other rests. Preserve short 46+42 arms and normal hands. Use anticipation, readable held poses and recovery. Use animate_motion on existing shots with eased anticipation, main action, hold and recovery; use add_scenes only to append a new shot. Offset forearm/head/gaze timing, preserve lipsync and inspect_motion after edits. Never rotate the neck to fake expression."),
("designer","Desainer properti","Properti vektor dan attachment","Build editable props from a small set of vector layers and readable text. Keep consistent outlines and mustard/cream palette. Place props clear of the face and attach handheld objects to the appropriate hand."),
("reviewer","Pemeriksa hasil","Inspeksi dan koreksi proyek","Inspect current editor state before choosing indices. Check scene times, object bounds, visibility and keyframes. After receipts verify the changed objects, correct failures and report only completed actions. Do not repeat successful edits."),
].into_iter().map(|(id,name,description,instructions)|Skill{id:id.into(),name:name.into(),description:description.into(),instructions:instructions.into(),enabled:true}).collect()
}
pub fn validate(skills: &[Skill]) -> Result<(), String> {
    if skills.len() > 20 {
        return Err("Maksimal 20 skill".into());
    }
    let mut ids = std::collections::HashSet::new();
    for s in skills {
        if s.id.is_empty()
            || s.id.len() > 64
            || !ids.insert(&s.id)
            || s.name.is_empty()
            || s.name.chars().count() > 80
            || s.description.chars().count() > 240
            || s.instructions.chars().count() > 6000
        {
            return Err("Skill tidak valid atau ID duplikat".into());
        }
    }
    Ok(())
}
pub fn context(skills: &[Skill]) -> String {
    skills
        .iter()
        .filter(|s| s.enabled)
        .map(|s| format!("SKILL {} — {}\n{}", s.id, s.name, s.instructions))
        .collect::<Vec<_>>()
        .join("\n\n")
}
