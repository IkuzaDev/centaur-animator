use anim_studio::{
    ai_chat::{messages, Memory},
    ai_skills,
    project::Project,
};
#[test]
fn old_memory_migrates_and_preserves_enabled_skills() {
    let mut memory: Memory = serde_json::from_str(r#"{"notes":"legacy","messages":[]}"#).unwrap();
    assert_eq!(memory.skills.len(), 4);
    memory.skills[0].enabled = false;
    memory.skills[1].instructions = "Gerakan lembut".into();
    let restored: Memory = serde_json::from_str(&serde_json::to_string(&memory).unwrap()).unwrap();
    assert!(!restored.skills[0].enabled);
    assert_eq!(restored.skills[1].instructions, "Gerakan lembut");
    let context = messages(&restored, &Project::default());
    let system = context[0]["content"].as_str().unwrap();
    assert!(system.contains("Gerakan lembut"));
    assert!(!system.contains("SKILL director"));
}
#[test]
fn validates_skill_ids_and_limits() {
    let mut skills = ai_skills::defaults();
    skills.push(skills[0].clone());
    assert!(ai_skills::validate(&skills).is_err());
    let mut memory = Memory::default();
    memory.skills[0].instructions = "x".repeat(6001);
    assert!(memory.validate().is_err());
}
#[test]
fn activity_details_have_actual_action_names_and_roundtrip() {
    use anim_studio::{
        ai_actions::Action,
        ai_activity::{describe, Activity, State},
    };
    let name = describe(&Action::Seek { time: 1.5 });
    assert!(name.contains("1.50"));
    let activity = Activity {
        title: name,
        detail: "actual receipt".into(),
        state: State::Failed,
        elapsed_ms: 30,
    };
    let loaded: Activity =
        serde_json::from_str(&serde_json::to_string(&activity).unwrap()).unwrap();
    assert_eq!(loaded.state, State::Failed);
    assert_eq!(loaded.detail, "actual receipt");
}
