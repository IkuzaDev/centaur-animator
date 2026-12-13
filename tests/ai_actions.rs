use anim_studio::{
    ai_actions::{self, Action, Effect, Turn},
    ai_chat::Memory,
    ai_scene::{Config, Plan},
    project::Project,
    skeleton::BoneRole,
};
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    net::TcpListener,
    thread,
    time::Duration,
};
fn turn(actions: Vec<Action>) -> Turn {
    Turn {
        message: "Perintah editor".into(),
        actions,
    }
}
fn scene() -> Plan {
    serde_json::from_value(serde_json::json!({"scenes":[{"title":"Intro","narration":"Komputer membantu pekerjaan.","duration":2,"background":"#EFE4CB","poses":[{"time":0,"angles":{"UpperArmR":0}},{"time":1,"angles":{"UpperArmR":-1.2}}],"props":[]}]})).unwrap()
}
#[test]
fn actions_create_scene_roundtrip_and_change_public_render() {
    let project = Project::default();
    let before = project.to_json();
    let out = ai_actions::apply(
        &project,
        &turn(vec![
            Action::AddScenes {
                placement: 0,
                plan: scene(),
            },
            Action::Seek { time: 1.5 },
        ]),
    )
    .unwrap();
    assert_eq!(project.to_json(), before);
    assert_eq!(out.project.script.scenes.len(), 1);
    assert_eq!(out.project.anim[&0].len(), 60);
    assert_eq!(out.effects, vec![Effect::Seek(1.5)]);
    let restored = Project::from_json(&out.project.to_json()).unwrap();
    let a = anim_studio::worker::render_still(&restored, 0.0, 270, 480);
    let b = anim_studio::worker::render_still(&restored, 1.5, 270, 480);
    assert_ne!(a.px, b.px);
}
#[test]
fn failed_batch_never_mutates_input() {
    let p = Project::default();
    let before = p.to_json();
    assert!(ai_actions::apply(
        &p,
        &turn(vec![
            Action::MoveAvatar {
                placement: 0,
                x: 100.0,
                y: 500.0,
                scale: 1.0,
                flip: false,
                visible: true
            },
            Action::RemoveProp {
                placement: usize::MAX
            }
        ])
    )
    .is_err());
    assert_eq!(p.to_json(), before);
}
#[test]
fn avatars_props_attachments_and_removal_use_native_model() {
    let p = Project::default();
    let n = p.hero_placements.len();
    let prop = p.prop_placements.len();
    let asset = anim_studio::rig::Prop {
        name: "Kartu".into(),
        shapes: vec![anim_studio::prop_maker::shape(
            anim_studio::rig::PropKind::RoundRect,
        )],
    };
    let out = ai_actions::apply(
        &p,
        &turn(vec![
            Action::AddAvatar {
                preset: "mbak_kacamata".into(),
                name: "Presenter".into(),
                x: 300.0,
                y: 1500.0,
                scale: 1.0,
                flip: false,
            },
            Action::AddProp {
                asset,
                x: 650.0,
                y: 800.0,
                scale: 1.0,
                rotation: 0.0,
                t_in: 0.0,
                t_out: 3.0,
            },
            Action::Attach {
                prop,
                hero: n,
                bone: BoneRole::HandR,
            },
        ]),
    )
    .unwrap();
    assert_eq!(out.project.attachments[&prop].hero, n);
    let removed = ai_actions::apply(
        &out.project,
        &turn(vec![Action::RemoveAvatar { placement: 0 }]),
    )
    .unwrap();
    assert_eq!(removed.project.attachments[&prop].hero, n - 1);
    assert!(Project::from_json(&removed.project.to_json()).is_some());
}
#[test]
fn keyframes_capture_zero_and_reject_excessive_allocation() {
    let mut p = Project::default();
    let bone = p.heroes[0].skeleton.find(BoneRole::UpperArmR).unwrap();
    p.heroes[0].skeleton.bones[bone].angle = 1.0;
    let out = ai_actions::apply(
        &p,
        &turn(vec![Action::Keyframe {
            placement: 0,
            time: 0.0,
            angles: BTreeMap::from([("UpperArmR".into(), 0.0)]),
            expression: 0,
            smooth: false,
        }]),
    )
    .unwrap();
    let sk =
        anim_studio::keyframe::sample_skeleton(&out.project.anim[&0], &p.heroes[0].skeleton, 0.0)
            .unwrap();
    assert_eq!(sk.bones[bone].angle, 0.0);
    p.fps = 240.0;
    assert!(ai_actions::apply(
        &p,
        &turn(vec![Action::Keyframe {
            placement: 0,
            time: 3600.0,
            angles: BTreeMap::new(),
            expression: 0,
            smooth: false
        }])
    )
    .is_err());
}
#[test]
fn strict_schema_and_effects() {
    assert!(ai_actions::parse(
        r#"{"message":"x","actions":[{"action":"shell","command":"anything"}]}"#
    )
    .is_err());
    assert!(ai_actions::parse(
        r#"{"message":"x","actions":[{"action":"inspect","unexpected":1}]}"#
    )
    .is_err());
    assert!(ai_actions::apply(
        &Project::default(),
        &turn(vec![Action::Undo, Action::Inspect])
    )
    .is_err());
    let out = ai_actions::apply(
        &Project::default(),
        &turn(vec![
            Action::SaveProject,
            Action::ExportVideo,
            Action::Playback { playing: true },
        ]),
    )
    .unwrap();
    assert_eq!(
        out.effects,
        vec![Effect::Save, Effect::Export, Effect::Playback(true)]
    );
}
#[test]
fn rejects_locked_bones_and_invalid_avatar_hierarchy() {
    let mut p = Project::default();
    let bone = p.heroes[0].skeleton.find(BoneRole::UpperArmR).unwrap();
    p.heroes[0].skeleton.bones[bone].locked = true;
    assert!(ai_actions::apply(
        &p,
        &turn(vec![Action::Pose {
            placement: 0,
            angles: BTreeMap::from([("UpperArmR".into(), 0.3)])
        }])
    )
    .is_err());
    let mut h = p.heroes[0].clone();
    h.skeleton.bones[0].parent = Some(0);
    assert!(ai_actions::apply(
        &p,
        &turn(vec![Action::EditAvatar {
            placement: 0,
            hero: h
        }])
    )
    .is_err());
}
#[test]
fn http_invalid_schema_retries_once_with_diagnostic_and_rig_catalog() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let mut requests = Vec::new();
        for reply in [
            r#"{"message":"face","actions":[{"action":"face","placement":0,"time":0,"channels":{},"invented":1}]}"#,
            r#"{"message":"Wajah siap","actions":[{"action":"face","placement":0,"time":0,"channels":{"eye_l":0,"eye_r":1}}]}"#,
        ] {
            let (mut stream, _) = listener.accept().unwrap();
            requests.push(read_request(&mut stream));
            let body = serde_json::json!({"choices":[{"message":{"content":reply}}]}).to_string();
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
        requests
    });
    let config = Config {
        base_url: url,
        model: " deepseek-v4-pro ".into(),
        api_key: String::new(),
    };
    let mut memory = Memory::default();
    memory.push("user", "Kedipkan mata kiri".into());
    let result = ai_actions::request(config, memory, &Project::default(), None).unwrap();
    assert_eq!(result.actions.len(), 1);
    assert!(result.message.contains("dikoreksi"));
    let out = ai_actions::apply(&Project::default(), &result).unwrap();
    assert_eq!(out.project.anim[&0][0].eye_l, Some(0.0));
    let requests = server.join().unwrap();
    assert!(requests[0].contains("pose_channels"));
    assert!(requests[0].contains("ShoulderL"));
    assert!(requests[1].contains("FORMAT VALIDATION FAILED"));
    assert!(requests[1].contains("invented"));
    let body = requests[0].split_once("\r\n\r\n").unwrap().1;
    let body: serde_json::Value = serde_json::from_str(body).unwrap();
    assert_eq!(body["model"], "deepseek-v4-pro");
}
#[test]
fn http_native_validation_corrects_seconds_error_before_ui_commit() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let mut requests = Vec::new();
        for reply in [
            r#"{"message":"face","actions":[{"action":"face","placement":0,"time":0,"until":240,"channels":{"jaw":0.5}}]}"#,
            r#"{"message":"corrected","actions":[{"action":"face_frames","placement":0,"start":0,"end":239,"channels":{"jaw":0.5}}]}"#,
        ] {
            let (mut stream, _) = listener.accept().unwrap();
            requests.push(read_request(&mut stream));
            let body = serde_json::json!({"choices":[{"message":{"content":reply}}]}).to_string();
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
        requests
    });
    let mut project = Project::default();
    project.duration = 8.0;
    project.anim.insert(
        0,
        (0..240)
            .map(|i| anim_studio::keyframe::Key2::new(i as f32 / 30.0, 0))
            .collect(),
    );
    let config = Config {
        base_url: url,
        model: "native-test".into(),
        api_key: String::new(),
    };
    let before = project.to_json();
    let turn = ai_actions::request(config, Memory::default(), &project, None).unwrap();
    assert_eq!(before, project.to_json());
    let out = ai_actions::apply(&project, &turn).unwrap().project;
    assert_eq!(out.anim[&0].len(), 240);
    assert_eq!(out.duration, 8.0);
    let requests = server.join().unwrap();
    assert!(requests[1].contains("DETIK"));
    assert!(requests[1].contains("no actions executed"));
}
fn read_request(stream: &mut std::net::TcpStream) -> String {
    stream
        .set_read_timeout(Some(Duration::from_secs(8)))
        .unwrap();
    let mut bytes = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = stream.read(&mut buf).unwrap();
        assert_ne!(n, 0);
        bytes.extend_from_slice(&buf[..n]);
        if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
            let header = String::from_utf8_lossy(&bytes[..end]);
            let len = header
                .lines()
                .find_map(|l| {
                    l.to_lowercase()
                        .strip_prefix("content-length:")
                        .map(|s| s.trim().parse::<usize>().unwrap())
                })
                .unwrap_or(0);
            if bytes.len() >= end + 4 + len {
                return String::from_utf8(bytes).unwrap();
            }
        }
    }
}
#[test]
fn http_agent_executes_then_receives_actual_receipt() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    let first = turn(vec![Action::AddScenes {
        placement: 0,
        plan: scene(),
    }]);
    let server = thread::spawn(move || {
        let mut requests = Vec::new();
        for reply in [
            first,
            Turn {
                message: "Scene selesai dibuat".into(),
                actions: vec![],
            },
        ] {
            let (mut stream, _) = listener.accept().unwrap();
            requests.push(read_request(&mut stream));
            let body=serde_json::json!({"choices":[{"message":{"content":serde_json::to_string(&reply).unwrap()}}]}).to_string();
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
        requests
    });
    let config = Config {
        base_url: url,
        model: "agent-test".into(),
        api_key: String::new(),
    };
    let mut memory = Memory::default();
    memory.push("user", "Buat intro animasi komputer".into());
    let t = ai_actions::request(config.clone(), memory.clone(), &Project::default(), None).unwrap();
    let outcome = ai_actions::apply(&Project::default(), &t).unwrap();
    let receipt = outcome.reports.join("\n");
    assert!(receipt.contains("1 scene"));
    let final_turn = ai_actions::request(config, memory, &outcome.project, Some(&receipt)).unwrap();
    assert!(final_turn.actions.is_empty());
    assert!(final_turn.message.contains("selesai"));
    let requests = server.join().unwrap();
    assert!(requests[0].contains("SKILL director"));
    assert!(requests[1].contains("EDITOR EXECUTION RECEIPT"));
    assert!(requests[1].contains("total scene=1"));
}
