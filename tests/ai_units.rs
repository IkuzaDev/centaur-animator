use anim_studio::{
    ai_actions::{self, Turn},
    keyframe::Key2,
    project::Project,
};
fn turn(actions: serde_json::Value) -> Turn {
    ai_actions::parse(&serde_json::json!({"message":"test","actions":actions}).to_string()).unwrap()
}
#[test]
fn face_seconds_cannot_expand_eight_second_shot_to_240_seconds() {
    let mut p = Project::default();
    p.duration = 8.0;
    p.anim
        .insert(0, (0..240).map(|i| Key2::new(i as f32 / 30.0, 0)).collect());
    let before = p.to_json();
    let bad = turn(
        serde_json::json!([{"action":"face","placement":0,"time":0,"until":240,"channels":{"jaw":0.5}}]),
    );
    let err = ai_actions::apply(&p, &bad).err().unwrap();
    assert!(err.contains("DETIK"));
    assert_eq!(p.to_json(), before);
    let good = turn(
        serde_json::json!([{"action":"face_frames","placement":0,"start":60,"end":239,"channels":{"jaw":0.5}}]),
    );
    let out = ai_actions::apply(&p, &good).unwrap().project;
    assert_eq!(out.anim[&0].len(), 240);
    assert_eq!(out.duration, 8.0);
    assert_eq!(out.anim[&0][60].jaw, Some(0.5));
    assert_eq!(out.anim[&0][59].jaw, None);
}
#[test]
fn explicit_degrees_convert_and_ambiguous_units_reject() {
    let asset = anim_studio::rig::Prop::default();
    let p = Project::default();
    let action = serde_json::json!({"action":"add_prop","asset":asset,"x":740,"y":430,"scale":1,"rotation_degrees":8,"t_in":0,"t_out":10});
    let out = ai_actions::apply(&p, &turn(serde_json::json!([action.clone()])))
        .unwrap()
        .project;
    assert!((out.prop_placements[0].rotation - 8f32.to_radians()).abs() < 1e-6);
    let mut ambiguous = action.clone();
    ambiguous["rotation"] = serde_json::json!(0);
    assert!(ai_actions::parse(
        &serde_json::json!({"message":"x","actions":[ambiguous]}).to_string()
    )
    .is_err());
    let mut bad = action;
    bad.as_object_mut().unwrap().remove("rotation_degrees");
    bad["rotation"] = serde_json::json!(8);
    let err = ai_actions::apply(&p, &turn(serde_json::json!([bad])))
        .err()
        .unwrap();
    assert!(err.contains("RADIAN"));
    assert!(err.contains("rotation_degrees"));
}
#[test]
fn exact_scene_end_pose_targets_last_frame_without_extra_frame() {
    let p = Project::default();
    let t = turn(
        serde_json::json!([{"action":"add_scenes","placement":0,"plan":{"scenes":[{"title":"Sapaan","narration":"Halo","duration":10,"background":"#EFE4CB","poses":[{"time":0,"angles":{"UpperArmR":0}},{"time":10,"angles":{"UpperArmR":-0.22}}],"props":[]}]}}]),
    );
    let out = ai_actions::apply(&p, &t).unwrap().project;
    assert_eq!(out.anim[&0].len(), 300);
    assert_eq!(
        out.anim[&0][299]
            .bones
            .get(anim_studio::skeleton::BoneRole::UpperArmR),
        -0.22
    );
}
#[test]
fn binary_sampler_keeps_sparse_step_boundaries() {
    use anim_studio::{
        keyframe::{self, Interp},
        rig::Pose,
    };
    let mut a = Key2::new(0.0, 0);
    a.jaw = Some(0.1);
    let mut b = Key2::new(200.0, 0);
    b.jaw = Some(0.9);
    b.interp = Interp::Step;
    let keys = vec![a, b];
    for (t, expected) in [(0.0, 0.1), (199.99, 0.1), (200.0, 0.9), (201.0, 0.9)] {
        assert_eq!(
            keyframe::sample(&keys, |_| Pose::default(), t)
                .unwrap()
                .mouth
                .jaw,
            expected
        );
    }
}
