use anim_studio::{
    ai_chat::{messages, Memory},
    project::Project,
};

#[test]
fn memory_roundtrip_retains_chat_notes_without_provider_fields() {
    let mut m = Memory::default();
    m.notes = "Gunakan sweater mustard".into();
    m.push("user", "Buat intro".into());
    m.push("assistant", "Siap, intro komputer".into());
    let path = std::env::temp_dir().join(format!("anim-chat-{}.json", std::process::id()));
    m.save(&path).unwrap();
    let loaded = Memory::load(&path).unwrap();
    let bytes = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(loaded.notes, m.notes);
    assert_eq!(loaded.messages.len(), 2);
    assert!(!bytes.contains("api_key"));
    assert!(!bytes.contains("base_url"));
    let request = messages(&loaded, &Project::default());
    assert!(request[0]["content"].as_str().unwrap().contains("mustard"));
    assert_eq!(request[1]["role"], "user");
    assert_eq!(request[2]["role"], "assistant");
}
#[test]
fn history_and_context_are_bounded() {
    let mut m = Memory::default();
    for i in 0..110 {
        m.push(
            if i % 2 == 0 { "user" } else { "assistant" },
            format!("Message {i}"),
        );
    }
    assert_eq!(m.messages.len(), 100);
    assert!(m.messages[0].content.ends_with("10"));
    assert_eq!(
        messages(&m, &Project::default()).as_array().unwrap().len(),
        25
    );
    m.push("system", "injected".into());
    assert_eq!(m.messages.len(), 100);
    m.notes = "x".repeat(8001);
    assert!(m.validate().is_err());
}
#[test]
fn clipboard_feature_is_explicitly_enabled() {
    let manifest = include_str!("../Cargo.toml");
    assert!(manifest
        .lines()
        .find(|l| l.starts_with("eframe ="))
        .unwrap()
        .contains("\"clipboard\""));
}
