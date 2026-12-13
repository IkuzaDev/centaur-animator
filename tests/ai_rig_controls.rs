use anim_studio::{
    ai_actions::{self, Turn},
    ai_controls, anim,
    keyframe::{Interp, Key2},
    project::Project,
    rig::{EyeArc, Pose},
};
use std::collections::BTreeMap;
#[test]
fn native_controls_patch_rig_parts_frames_script_caption_and_fit() {
    let mut p = Project::default();
    p.props.push(anim_studio::rig::Prop::default());
    p.prop_placements.push(anim_studio::project::PropPlacement {
        prop_index: 0,
        x: 50.0,
        y: 50.0,
        scale: 1.0,
        rotation: 0.0,
        t_in: 0.0,
        t_out: 2.0,
        visible: true,
    });
    let mut bone = serde_json::to_value(&p.heroes[0].skeleton.bones[1]).unwrap();
    bone["width"] = serde_json::json!(30);
    let mut key = Key2::new(0.0, 0);
    key.eye_l = Some(0.0);
    key.bones.capture(&p.heroes[0].skeleton);
    let turn = serde_json::json!({"message":"native","actions":[
     {"action":"patch_avatar","placement":0,"fields":{"palette":{"shirt":"#336699"},"glasses":false}},
     {"action":"assign_part","placement":0,"slot":"Hair","part_id":"hair.bob","mirrored":false},
     {"action":"edit_bone","placement":0,"index":1,"bone":bone},
     {"action":"attach","prop":0,"hero":0,"bone":"HandR"},
     {"action":"fit_attachment","prop":0,"offset":[-5,7],"scale":0.5,"rotation":0.3},
     {"action":"set_frames","placement":0,"start":0,"frames":[key.clone(),key.clone(),key]},
     {"action":"delete_frames","placement":0,"start":1,"count":1},
     {"action":"set_caption","style":p.caption},
     {"action":"set_script","script":{"lines":[{"id":"line","text":"Halo","say":"","dur":1}],"scenes":[{"name":"Scene","t0":0,"t1":1,"placement":0,"line":0}]}}
    ]});
    let out = execute(&p, turn);
    assert_eq!(p.heroes[0].palette.shirt, "#E39A2D");
    assert_eq!(out.heroes[0].palette.shirt, "#336699");
    assert!(!out.heroes[0].glasses);
    assert_eq!(out.heroes[0].hair, anim_studio::rig::HairStyle::Bob);
    assert_eq!(out.heroes[0].skeleton.bones[1].width, 30.0);
    assert_eq!(out.attachments[&0].offset, [-5.0, 7.0]);
    assert_eq!(out.anim[&0].len(), 2);
    assert_eq!(out.anim[&0][1].t, 1.0 / out.fps);
    assert_eq!(out.script.lines[0].text, "Halo");
    let out = Project::from_json(&out.to_json()).unwrap();
    let t=ai_actions::parse(r#"{"message":"read","actions":[{"action":"inspect_frames","placement":0,"start":0,"count":2}]}"#).unwrap();
    assert!(ai_actions::apply(&out, &t).unwrap().reports[0].contains("eye_l"));
}
#[test]
fn invalid_nested_fields_ranges_and_hierarchy_are_atomic() {
    let p = Project::default();
    let before = p.to_json();
    for action in [
        serde_json::json!({"action":"patch_avatar","placement":0,"fields":{"palette":{"invented":"#ffffff"}}}),
        serde_json::json!({"action":"patch_avatar","placement":0,"fields":{"proportions":{"head_r":-1}}}),
        serde_json::json!({"action":"face","placement":0,"time":0,"channels":{"eye_l":-0.1}}),
        serde_json::json!({"action":"set_frames","placement":0,"start":usize::MAX,"frames":[Key2::new(0.0,0)]}),
    ] {
        let turn =
            ai_actions::parse(&serde_json::json!({"message":"bad","actions":[action]}).to_string())
                .unwrap();
        assert!(ai_actions::apply(&p, &turn).is_err());
        assert_eq!(p.to_json(), before);
    }
}
#[test]
fn bone_keyframe_preserves_face_and_happy_expression_can_blink() {
    let p = execute(
        &Project::default(),
        serde_json::json!({"message":"face","actions":[{"action":"face","placement":0,"time":0,"channels":{"eye_l":0.1,"eye_r":1.2},"arc":"Happy"},{"action":"keyframe","placement":0,"time":0,"angles":{"Head":0.2},"expression":0,"smooth":false}]}),
    );
    assert_eq!(anim::pose_resolved(&p, 0, 0.0).eye_l, 0.1);
    let before = anim_studio::worker::render_still(&p, 0.0, 270, 480);
    let closed = execute(
        &p,
        serde_json::json!({"message":"blink","actions":[{"action":"face","placement":0,"time":0,"channels":{"blink":1}}]}),
    );
    let after = anim_studio::worker::render_still(&closed, 0.0, 270, 480);
    assert_ne!(before.px, after.px);
}
#[test]
fn capabilities_include_complete_actual_rig_face_and_parts() {
    let c = ai_actions::capabilities();
    assert_eq!(
        c["bone_roles"].as_array().unwrap().len(),
        anim_studio::skeleton::BoneRole::ALL.len()
    );
    assert!(c["pose_channels"].get("blink").is_some());
    assert!(c["parts"].as_array().unwrap().len() > 16);
    for cmd in c["editor_commands"].as_array().unwrap() {
        let value =
            serde_json::json!({"message":"control","actions":[{"action":"editor","command":cmd}]});
        let turn = ai_actions::parse(&value.to_string()).unwrap();
        assert_eq!(
            ai_actions::apply(&Project::default(), &turn)
                .unwrap()
                .effects
                .len(),
            1
        );
    }
}

fn execute(p: &Project, value: serde_json::Value) -> Project {
    let turn: Turn = ai_actions::parse(&value.to_string()).unwrap();
    ai_actions::apply(p, &turn).unwrap().project
}
#[test]
fn asymmetric_face_capture_roundtrips_samples_and_changes_public_render() {
    let mut p = Project::default();
    let base = Pose::default();
    let mut live = base;
    live.eye_l = 0.05;
    live.eye_r = 1.25;
    live.blink = 0.2;
    live.look = (12.0, -6.0);
    live.mouth.jaw = 0.8;
    let mut key = Key2::capture(0.0, 0, &base, &live);
    key.capture_bones(&p.heroes[0]);
    p.anim.insert(0, vec![key]);
    let restored = Project::from_json(&p.to_json()).unwrap();
    let resolved = anim::pose_resolved(&restored, 0, 0.0);
    assert_eq!(resolved.eye_l, live.eye_l);
    assert_eq!(resolved.eye_r, live.eye_r);
    assert_eq!(resolved.look, live.look);
    assert_eq!(resolved.blink, live.blink);
    let a = anim_studio::worker::render_still(&restored, 0.0, 270, 480);
    let b = anim_studio::worker::render_still(&Project::default(), 0.0, 270, 480);
    assert_ne!(a.px, b.px);
}
#[test]
fn old_eye_channel_still_loads_and_independent_channels_override_it() {
    let mut raw = serde_json::to_value(Key2::new(0.0, 0)).unwrap();
    for name in ["eye_l", "eye_r", "blink", "look"] {
        raw.as_object_mut().unwrap().remove(name);
    }
    raw["eye"] = serde_json::json!(0.75);
    let mut key: Key2 = serde_json::from_value(raw).unwrap();
    let mut p = Pose::default();
    key.apply(&mut p);
    assert_eq!(p.eye_l, 0.75);
    assert_eq!(p.eye_r, 0.75);
    key.eye_l = Some(0.0);
    key.apply(&mut p);
    assert_eq!(p.eye_l, 0.0);
    assert_eq!(p.eye_r, 0.75);
}
#[test]
fn face_action_preserves_unrelated_channels_and_roundtrips() {
    let p = Project::default();
    let changed = execute(
        &p,
        serde_json::json!({"message":"Wink","actions":[{"action":"face","placement":0,"time":0,"until":0.1,"channels":{"eye_l":0,"look_x":8,"jaw":0.6},"arc":"Happy"}]}),
    );
    assert!(p.anim.is_empty());
    assert_eq!(changed.anim[&0].len(), 4);
    assert_eq!(changed.anim[&0][0].eye_r, None);
    let p = Project::from_json(&changed.to_json()).unwrap();
    let face = anim::pose_resolved(&p, 0, 0.1);
    assert_eq!(face.eye_l, 0.0);
    assert_eq!(face.look.0, 8.0);
    assert_eq!(face.arc, EyeArc::Happy);
}
#[test]
fn every_declared_channel_accepts_both_bounds_and_rejects_unknown() {
    let ranges = ai_controls::channel_ranges();
    for (name, range) in ranges.as_object().unwrap() {
        for v in range.as_array().unwrap() {
            let channels = BTreeMap::from([(name.clone(), v.as_f64().unwrap() as f32)]);
            assert!(
                ai_controls::pose_channels(Pose::default(), &channels, None).is_ok(),
                "{name}"
            );
        }
    }
    assert!(ai_controls::pose_channels(
        Pose::default(),
        &BTreeMap::from([("fake".into(), 0.0)]),
        None
    )
    .is_err());
}
#[test]
fn blink_and_gaze_interpolate_and_count_as_authored_changes() {
    let mut a = Key2::new(0.0, 0);
    a.blink = Some(0.0);
    a.look = Some([0.0, 0.0]);
    let mut b = a.clone();
    b.t = 1.0;
    b.blink = Some(1.0);
    b.look = Some([10.0, 6.0]);
    b.interp = Interp::Smooth;
    assert!(anim_studio::keyframe::differs(&a, &b));
    assert_eq!(b.locked_count(), 2);
    let pose = anim_studio::keyframe::sample(&[a, b], |_| Pose::default(), 0.5).unwrap();
    assert_eq!(pose.blink, 0.5);
    assert_eq!(pose.look, (5.0, 3.0));
}
#[test]
fn invalid_action_reports_index_kind_and_field() {
    let err=ai_actions::parse(r#"{"message":"x","actions":[{"action":"inspect"},{"action":"face","placement":0,"time":0,"channels":{},"invented":1}]}"#).unwrap_err();
    assert!(err.contains("actions[1]"), "{err}");
    assert!(err.contains("face"), "{err}");
    assert!(err.contains("invented"), "{err}");
}
