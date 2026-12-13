use anim_studio::{
    ai_scene::{self, Beat, Config, Plan, PoseKey, SceneProp},
    project::Project,
    prop_maker,
    rig::{Prop, PropKind},
    skeleton::BoneRole,
};
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    net::TcpListener,
    thread,
};
fn plan() -> Plan {
    Plan {
        scenes: vec![Beat {
            title: "Komputer".into(),
            narration: "Mas Kacamata menjelaskan komputer.".into(),
            duration: 2.0,
            background: "#EFE4CB".into(),
            poses: vec![
                PoseKey {
                    time: 0.0,
                    easing: Default::default(),
                    angles: BTreeMap::new(),
                },
                PoseKey {
                    time: 1.0,
                    easing: Default::default(),
                    angles: BTreeMap::from([("UpperArmR".into(), -1.0)]),
                },
            ],
            props: vec![SceneProp {
                asset: Prop {
                    name: "Kartu".into(),
                    shapes: vec![prop_maker::shape(PropKind::RoundRect)],
                },
                x: 750.0,
                y: 900.0,
                scale: 1.0,
                rotation: 0.0,
            }],
        }],
    }
}
#[test]
fn endpoint_custom_paths_and_credentials() {
    for (base, path) in [
        ("http://localhost:9000", "/v1/chat/completions"),
        ("https://example.com/v1/", "/v1/chat/completions"),
        (
            "https://example.com/api/chat/completions",
            "/api/chat/completions",
        ),
    ] {
        assert_eq!(ai_scene::endpoint(base).unwrap().path(), path);
    }
    for bad in [
        "file:///tmp/test",
        "https://key@example.com/v1",
        "https://example.com/v1?key=secret",
    ] {
        assert!(ai_scene::endpoint(bad).is_err());
    }
}
#[test]
fn response_validation_rejects_unknown_bones_and_invalid_scene() {
    let json = serde_json::to_string(&plan()).unwrap();
    assert!(ai_scene::parse(&format!("```json\n{json}\n```")).is_ok());
    let mut p = plan();
    p.scenes[0].poses[0].angles.insert("Unknown".into(), 0.0);
    assert!(p.validate().is_err());
    let mut p = plan();
    p.scenes[0].duration = -1.0;
    assert!(p.validate().is_err());
    let mut p = plan();
    p.scenes[0].props[0].scale = 0.0;
    assert!(p.validate().is_err());
    assert!(ai_scene::parse("not json").is_err());
}
#[test]
fn append_preserves_existing_and_roundtrips_pose_and_props() {
    let mut project = Project::default();
    project.duration = 1.0;
    let before = project.to_json();
    let out = plan().append(&project, 0).unwrap();
    assert_eq!(project.to_json(), before);
    assert_eq!(out.script.scenes.len(), 1);
    assert_eq!(out.anim[&0].len(), 60);
    let sk = anim_studio::keyframe::sample_skeleton(&out.anim[&0], &out.heroes[0].skeleton, 1.5)
        .unwrap();
    assert_eq!(sk.bones[sk.find(BoneRole::UpperArmR).unwrap()].angle, -1.0);
    assert!(Project::from_json(&out.to_json()).is_some());
    let second = plan().append(&out, 0).unwrap();
    assert_eq!(second.script.scenes.len(), 2);
    assert_eq!(second.script.scenes[1].t0, 2.0);
    let canvas = anim_studio::worker::render_still(&second, 1.5, 270, 480);
    assert!(!canvas.px.is_empty());
}
fn mock(status: u16, body: String) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut bytes = Vec::new();
        let mut buffer = [0; 4096];
        loop {
            let n = stream.read(&mut buffer).unwrap();
            if n == 0 {
                break;
            }
            bytes.extend_from_slice(&buffer[..n]);
            if let Some(end) = bytes.windows(4).position(|s| s == b"\r\n\r\n") {
                let head = String::from_utf8_lossy(&bytes[..end]);
                let len = head
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .map(|s| s.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if bytes.len() >= end + 4 + len {
                    break;
                }
            }
        }
        write!(stream,"HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        String::from_utf8(bytes).unwrap()
    });
    (format!("http://{addr}/v1"), handle)
}
#[test]
fn real_http_request_uses_custom_model_path_and_bearer() {
    let body=serde_json::json!({"choices":[{"message":{"content":serde_json::to_string(&plan()).unwrap()}}]}).to_string();
    let (url, server) = mock(200, body);
    let result = ai_scene::generate(
        Config {
            base_url: url,
            model: "custom-model".into(),
            api_key: "test-key".into(),
        },
        "Komputer".into(),
        1080,
        1920,
    )
    .unwrap();
    assert_eq!(result.scenes.len(), 1);
    let request = server.join().unwrap();
    assert!(request.starts_with("POST /v1/chat/completions "));
    assert!(request
        .to_lowercase()
        .contains("authorization: bearer test-key"));
    assert!(request.contains("custom-model"));
    assert!(request.contains("1080x1920"));
}
#[test]
fn chat_http_includes_memory_and_history() {
    let (url, server) = mock(
        200,
        serde_json::json!({"choices":[{"message":{"content":"Saya ingat sweater mustard."}}]})
            .to_string(),
    );
    let mut memory = anim_studio::ai_chat::Memory::default();
    memory.notes = "sweater mustard".into();
    memory.push("user", "Apa warna bajunya?".into());
    let reply = anim_studio::ai_chat::chat(
        Config {
            base_url: url,
            model: "chat-test".into(),
            api_key: String::new(),
        },
        memory,
        Project::default(),
    )
    .unwrap();
    assert!(reply.contains("mustard"));
    let request = server.join().unwrap();
    assert!(request.contains("sweater mustard"));
    assert!(request.contains("Apa warna bajunya?"));
}
#[test]
fn http_errors_do_not_echo_provider_secrets() {
    let (url, server) = mock(401, "secret-test-key".into());
    let error = ai_scene::generate(
        Config {
            base_url: url,
            model: "custom-model".into(),
            api_key: "secret-test-key".into(),
        },
        "Test".into(),
        1080,
        1920,
    )
    .unwrap_err();
    server.join().unwrap();
    assert!(error.contains("401"));
    assert!(!error.contains("secret-test-key"));
}
