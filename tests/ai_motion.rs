use anim_studio::{
    ai_actions::{self, Effect},
    ai_chat::Memory,
    ai_motion::{self, MotionKey},
    ai_scene::{self, Config},
    keyframe::{self, Interp, Key2},
    project::Project,
    skeleton::BoneRole,
};
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    net::TcpListener,
    thread,
};
fn project() -> Project {
    let mut p = Project::default();
    p.duration = 2.0;
    p.fps = 30.0;
    let h = &p.heroes[0];
    let keys = (0..60)
        .map(|i| {
            let mut k = Key2::new(i as f32 / 30.0, 0);
            k.interp = Interp::Step;
            k.capture_bones(h);
            k.jaw = Some(i as f32 / 100.0);
            k
        })
        .collect();
    p.anim.insert(0, keys);
    p
}
fn keys() -> Vec<MotionKey> {
    serde_json::from_value(serde_json::json!([{"time":0,"angles":{"UpperArmR":0}},{"time":1,"angles":{"UpperArmR":-0.8},"channels":{"head_tilt":0.1}},{"time":1.5,"angles":{"UpperArmR":-0.8}},{"time":1.9666667,"angles":{"UpperArmR":0},"channels":{"head_tilt":0}}])).unwrap()
}
#[test]
fn motion_is_eased_and_preserves_other_arm_face_and_outside_range() {
    let mut p = project();
    let old = p.clone();
    let other = old.anim[&0][0].bones.get(BoneRole::UpperArmL);
    let count = ai_motion::animate(&mut p, 0, &keys()).unwrap();
    assert_eq!(count, 60);
    let q = &p.anim[&0];
    assert!((q[15].bones.get(BoneRole::UpperArmR) + 0.4).abs() < 1e-5);
    assert!((q[30].bones.get(BoneRole::UpperArmR) + 0.8).abs() < 1e-5);
    assert!((q[59].bones.get(BoneRole::UpperArmR)).abs() < 1e-5);
    for i in 0..60 {
        assert_eq!(q[i].bones.get(BoneRole::UpperArmL), other);
        assert_eq!(q[i].jaw, old.anim[&0][i].jaw);
    }
    let delta = (q[1].bones.get(BoneRole::UpperArmR) - q[0].bones.get(BoneRole::UpperArmR)).abs();
    assert!(delta < 0.005);
    let saved = Project::from_json(&p.to_json()).unwrap();
    assert_eq!(saved.to_json(), p.to_json());
    let before = anim_studio::worker::render_still(&p, 0.0, 270, 480);
    let mid = anim_studio::worker::render_still(&p, 0.5, 270, 480);
    assert_ne!(before.px, mid.px);
    let mut subset = keys();
    subset[0].time = 0.5;
    subset[1].time = 0.8;
    subset.truncate(2);
    let mut p = old.clone();
    ai_motion::animate(&mut p, 0, &subset).unwrap();
    assert_eq!(
        serde_json::to_value(&p.anim[&0][0]).unwrap(),
        serde_json::to_value(&old.anim[&0][0]).unwrap()
    );
    assert_eq!(
        serde_json::to_value(&p.anim[&0][59]).unwrap(),
        serde_json::to_value(&old.anim[&0][59]).unwrap()
    );
}
#[test]
fn scene_generator_interpolates_by_default_and_step_remains_explicit() {
    let raw = serde_json::json!({"scenes":[{"title":"Gesture","narration":"Halo","duration":2,"background":"#EFE4CB","poses":[{"time":0,"angles":{"UpperArmR":0}},{"time":1,"angles":{"UpperArmR":-1}}],"props":[]}]});
    let plan: ai_scene::Plan = serde_json::from_value(raw.clone()).unwrap();
    let out = plan.append(&Project::default(), 0).unwrap();
    assert!((out.anim[&0][15].bones.get(BoneRole::UpperArmR) + 0.5).abs() < 1e-5);
    let mut step = raw;
    step["scenes"][0]["poses"][1]["easing"] = serde_json::json!("Step");
    let plan: ai_scene::Plan = serde_json::from_value(step).unwrap();
    let out = plan.append(&Project::default(), 0).unwrap();
    assert_eq!(out.anim[&0][15].bones.get(BoneRole::UpperArmR), 0.0);
    assert_eq!(out.anim[&0][30].bones.get(BoneRole::UpperArmR), -1.0);
}
#[test]
fn pop_applies_to_skeleton_and_pose_with_same_factor() {
    let p = project();
    let mut a = p.anim[&0][0].clone();
    let mut b = a.clone();
    a.t = 0.0;
    a.tilt = Some(0.0);
    a.bones
        .angles
        .insert(BoneRole::UpperArmR.lang_key().into(), 0.0);
    b.t = 1.0;
    b.tilt = Some(0.1);
    b.interp = Interp::Pop;
    b.bones
        .angles
        .insert(BoneRole::UpperArmR.lang_key().into(), 0.1);
    let keys = vec![a, b];
    let sk = keyframe::sample_skeleton(&keys, &p.heroes[0].skeleton, 0.85).unwrap();
    let angle = sk.bones[sk.find(BoneRole::UpperArmR).unwrap()].angle;
    let pose = keyframe::sample(&keys, |_| Default::default(), 0.85).unwrap();
    assert!(angle > 0.1);
    assert!((angle - pose.head_tilt).abs() < 1e-6);
}
#[test]
fn invalid_motion_is_atomic_and_inspection_is_read_only() {
    let p = project();
    let before = p.to_json();
    let t=ai_actions::parse(r#"{"message":"x","actions":[{"action":"animate_motion","placement":0,"keys":[{"time":0},{"time":240,"angles":{"UpperArmR":-1}}]}]}"#).unwrap();
    assert!(ai_actions::apply(&p, &t).is_err());
    assert_eq!(p.to_json(), before);
    let report = ai_motion::inspect(&p, 0, 0.0, 1.0, 30).unwrap();
    assert_eq!(report["samples"].as_array().unwrap().len(), 30);
    assert_eq!(report["held_skeleton_fraction"], 1.0);
    assert!(ai_motion::inspect(&p, 0, 0.0, 1.0, 121).is_err());
    let mut bad = keys();
    bad[1].angles = BTreeMap::from([("InventedEye".into(), 1.0)]);
    let mut clone = p.clone();
    assert!(ai_motion::animate(&mut clone, 0, &bad).is_err());
}
#[test]
fn sparse_track_keeps_last_time_and_uncontrolled_face_when_baked() {
    let mut p = project();
    let a = p.anim[&0][0].clone();
    let mut b = p.anim[&0][59].clone();
    b.t = 1.9666667;
    p.anim.insert(0, vec![a, b]);
    let pose = anim_studio::anim::pose_resolved(&p, 0, 1.8);
    let mut short = keys();
    short.truncate(2);
    ai_motion::animate(&mut p, 0, &short).unwrap();
    assert_eq!(p.anim[&0].len(), 60);
    assert!((anim_studio::anim::pose_resolved(&p, 0, 1.8).mouth.jaw - pose.mouth.jaw).abs() < 1e-5);
}
fn read_request(s: &mut std::net::TcpStream) -> String {
    s.set_read_timeout(Some(std::time::Duration::from_secs(10)))
        .unwrap();
    let mut data = Vec::new();
    let mut block = [0u8; 4096];
    loop {
        let n = s.read(&mut block).unwrap();
        assert!(n > 0);
        data.extend_from_slice(&block[..n]);
        if let Some(end) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            let h = String::from_utf8_lossy(&data[..end]);
            let len = h
                .lines()
                .find_map(|l| {
                    l.to_lowercase()
                        .strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse::<usize>().ok())
                })
                .unwrap();
            if data.len() >= end + 4 + len {
                break;
            }
        }
    }
    String::from_utf8(data).unwrap()
}
#[test]
fn real_http_agent_reads_tools_edits_then_receives_motion_report_and_plan() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let replies = [
            serde_json::json!({"message":"inspect","actions":[{"action":"search_project","query":"UpperArmR"},{"action":"update_plan","steps":[{"title":"Animate gesture","status":"in_progress"}]}]}),
            serde_json::json!({"message":"animate","actions":[{"action":"animate_motion","placement":0,"keys":keys()},{"action":"inspect_motion","placement":0,"start":0,"end":1.9666667,"samples":60}]}),
            serde_json::json!({"message":"reviewed","actions":[{"action":"update_plan","steps":[{"title":"Animate gesture","status":"completed"}]}]}),
        ];
        let mut requests = Vec::new();
        for reply in replies {
            let (mut s, _) = listener.accept().unwrap();
            requests.push(read_request(&mut s));
            let body = serde_json::json!({"choices":[{"message":{"content":reply.to_string()}}]})
                .to_string();
            write!(s,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
        requests
    });
    let cfg = Config {
        base_url: url,
        model: "mock-agent".into(),
        api_key: String::new(),
    };
    let mut memory = Memory::default();
    memory.push("user", "Haluskan gesture scene ini".into());
    let mut p = project();
    let mut receipt = None;
    for _ in 0..3 {
        let t = ai_actions::request_with_editor(
            cfg.clone(),
            memory.clone(),
            &p,
            receipt.as_deref(),
            serde_json::json!({"playhead_seconds":0.5,"selected_avatar":0}),
        )
        .unwrap();
        let out = ai_actions::apply(&p, &t).unwrap();
        for e in out.effects {
            if let Effect::Plan(steps) = e {
                memory.plan = steps;
            }
        }
        receipt = Some(out.reports.join("\n"));
        p = out.project;
    }
    let requests = server.join().unwrap();
    assert!(requests[0].contains("playhead_seconds"));
    assert!(requests[0].contains("animate_motion"));
    assert!(requests[1].contains("in_progress"));
    assert!(requests[2].contains("held_skeleton_fraction"));
    assert!(requests[2].contains("EDITOR EXECUTION RECEIPT"));
    assert_eq!(
        memory.plan[0].status,
        anim_studio::ai_context::TaskStatus::Completed
    );
    let restored: Memory = serde_json::from_str(&serde_json::to_string(&memory).unwrap()).unwrap();
    assert_eq!(restored.plan, memory.plan);
    assert!(p.anim[&0][15].bones.get(BoneRole::UpperArmR) < -0.3);
}
