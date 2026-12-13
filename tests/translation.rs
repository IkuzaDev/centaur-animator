use anim_studio::{
    ai_actions::{self, Turn},
    ai_motion,
    keyframe::{Interp, Key2},
    project::Project,
};
#[test]
fn layering_in_both_orders_preserves_travel_and_existing_limb_motion() {
    let mut p = Project::default();
    p.duration = 2.0;
    let travel: Vec<ai_motion::TranslationKey> = serde_json::from_value(
        serde_json::json!([{"time":0,"x":200,"y":1500},{"time":1,"x":800,"y":1500}]),
    )
    .unwrap();
    let limb: Vec<ai_motion::MotionKey> = serde_json::from_value(
        serde_json::json!([{"time":0,"angles":{"ThighR":0.0}},{"time":1,"angles":{"ThighR":0.4}}]),
    )
    .unwrap();
    for travel_first in [true, false] {
        let mut q = p.clone();
        if travel_first {
            ai_motion::translate(&mut q, 0, &travel).unwrap();
            ai_motion::animate(&mut q, 0, &limb).unwrap();
        } else {
            ai_motion::animate(&mut q, 0, &limb).unwrap();
            ai_motion::translate(&mut q, 0, &travel).unwrap();
        }
        assert!((anim_studio::anim::placement_at(&q, 0, 0.5).unwrap().x - 500.0).abs() < 0.001);
        assert!(
            (q.anim[&0][15]
                .bones
                .get(anim_studio::skeleton::BoneRole::ThighR)
                - 0.2)
                .abs()
                < 0.001
        );
    }
}
#[test]
fn worker_exports_travel_demo() {
    use std::{
        path::PathBuf,
        time::{Duration, Instant},
    };
    let mut p = Project::default();
    p.width = 270;
    p.height = 480;
    p.fps = 15.0;
    p.duration = 2.0;
    p.caption.enabled = false;
    p.script.scenes.clear();
    p.hero_placements[0].scale = 0.45;
    let travel: Vec<ai_motion::TranslationKey> = serde_json::from_value(
        serde_json::json!([{"time":0.0,"x":50.0,"y":420.0},{"time":1.9,"x":220.0,"y":420.0}]),
    )
    .unwrap();
    ai_motion::translate(&mut p, 0, &travel).unwrap();
    let output = std::env::var_os("CENTAUR_TRAVEL_DEMO")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("centaur-travel-{}.mp4", std::process::id()))
        });
    let job = anim_studio::worker::start(p, output.to_string_lossy().into(), None, 1);
    let began = Instant::now();
    loop {
        match job.poll() {
            Some(anim_studio::worker::Progress::Done { frames, .. }) => {
                assert_eq!(frames, 30);
                break;
            }
            Some(anim_studio::worker::Progress::Failed(e)) => panic!("{e}"),
            _ => {
                assert!(began.elapsed() < Duration::from_secs(30));
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
    let f = std::fs::File::open(&output).unwrap();
    let size = f.metadata().unwrap().len();
    let reader = mp4::Mp4Reader::read_header(std::io::BufReader::new(f), size).unwrap();
    assert_eq!(reader.tracks()[&1].sample_count(), 30);
    if std::env::var_os("CENTAUR_TRAVEL_DEMO").is_none() {
        std::fs::remove_file(output).unwrap();
    }
}
#[test]
fn legacy_manual_move_keeps_other_frames_and_base() {
    let mut p = Project::default();
    let base = p.hero_placements[0].clone();
    p.anim.insert(0, vec![Key2::new(0.0, 0), Key2::new(1.0, 0)]);
    anim_studio::anim::set_position_at(&mut p, 0, 1.0, [800.0, 1400.0]).unwrap();
    assert_eq!(p.hero_placements[0].x, base.x);
    assert_eq!(p.anim[&0][0].position, Some([base.x, base.y]));
    assert_eq!(p.anim[&0][1].position, Some([800.0, 1400.0]));
}
#[test]
fn attachment_travels_with_avatar_and_invalid_tool_is_atomic() {
    use anim_studio::skeleton::BoneRole;
    let mut p = Project::default();
    p.duration = 2.0;
    p.props.push(anim_studio::props::builtin().remove(0));
    p.prop_placements.push(anim_studio::project::PropPlacement {
        prop_index: p.props.len() - 1,
        x: 0.0,
        y: 0.0,
        scale: 1.0,
        rotation: 0.0,
        visible: true,
        t_in: 0.0,
        t_out: 2.0,
    });
    p.attach_prop(0, 0, BoneRole::Head).unwrap();
    let keys: Vec<ai_motion::TranslationKey> = serde_json::from_value(
        serde_json::json!([{"time":0.0,"x":200,"y":1500},{"time":1.0,"x":800,"y":1500}]),
    )
    .unwrap();
    ai_motion::translate(&mut p, 0, &keys).unwrap();
    let a = p.prop_transform_at(0, None, 0.0).unwrap();
    let b = p.prop_transform_at(0, None, 1.0).unwrap();
    assert!((b.0 - a.0 - 600.0).abs() < 0.001);
    let before = p.to_json();
    let mut bad = keys.clone();
    bad[1].time = 0.0;
    assert!(ai_motion::translate(&mut p, 0, &bad).is_err());
    assert_eq!(p.to_json(), before);
}
#[test]
fn recorded_positions_translate_without_changing_pose() {
    let mut p = Project::default();
    p.duration = 2.0;
    let base = p.hero_placements[0].clone();
    let mut a = Key2::new(0.0, 0);
    a.position = Some([200.0, 1000.0]);
    let mut b = a.clone();
    b.t = 1.0;
    b.position = Some([600.0, 1200.0]);
    p.anim.insert(0, vec![a, b]);
    let mid = anim_studio::anim::placement_at(&p, 0, 0.5).unwrap();
    assert_eq!([mid.x, mid.y], [400.0, 1100.0]);
    assert_eq!(mid.scale, base.scale);
    let reloaded = Project::from_json(&p.to_json()).unwrap();
    assert_eq!(
        anim_studio::anim::placement_at(&reloaded, 0, 1.5)
            .unwrap()
            .x,
        600.0
    );
    p.anim.get_mut(&0).unwrap()[1].interp = Interp::Step;
    assert_eq!(
        anim_studio::anim::placement_at(&p, 0, 0.5).unwrap().x,
        200.0
    );
}
#[test]
fn ai_translation_preserves_pose_and_renders_displacement() {
    let mut p = Project::default();
    p.duration = 2.0;
    p.width = 1080;
    p.height = 1920;
    p.caption.enabled = false;
    p.script.scenes.clear();
    let mut k = Key2::new(0.0, 0);
    k.jaw = Some(0.3);
    k.capture_bones(&p.heroes[0]);
    p.anim.insert(0, vec![k]);
    let turn:Turn=serde_json::from_value(serde_json::json!({"message":"move","actions":[{"action":"animate_translation","placement":0,"keys":[{"time":0.0,"x":200.0,"y":1500.0},{"time":1.0,"x":800.0,"y":1500.0}]}]})).unwrap();
    let result = ai_actions::apply(&p, &turn).unwrap();
    let moved = result.project;
    assert_eq!(p.anim[&0][0].position, None);
    assert_eq!(
        anim_studio::anim::placement_at(&moved, 0, 0.5).unwrap().x,
        500.0
    );
    assert_eq!(
        anim_studio::anim::placement_at(&moved, 0, 1.5).unwrap().x,
        800.0
    );
    for k in &moved.anim[&0] {
        assert_eq!(k.jaw, Some(0.3));
    }
    let left = anim_studio::worker::render_still(&moved, 0.0, 270, 480);
    let right = anim_studio::worker::render_still(&moved, 1.0, 270, 480);
    assert_ne!(left.px, right.px);
    let report = ai_motion::inspect(&moved, 0, 0.0, 1.0, 3).unwrap();
    assert_eq!(report["samples"][1]["position"][0], 500.0);
}
