use anim_studio::{
    export::Canvas,
    heroes,
    keyframe::{self, Key2},
    posing,
    project::{Project, PropPlacement},
    render,
    skeleton::BoneRole,
};

fn prop(project: &mut Project) {
    project.prop_placements.push(PropPlacement {
        prop_index: 0,
        x: 700.0,
        y: 800.0,
        scale: 1.0,
        rotation: 0.0,
        visible: true,
        t_in: 0.0,
        t_out: 108.0,
    });
}

#[test]
fn ik_reaches_pointer_and_preserves_limb_lengths() {
    for role in [
        BoneRole::HandL,
        BoneRole::HandR,
        BoneRole::FootL,
        BoneRole::FootR,
    ] {
        let mut sk = heroes::mas_kacamata().skeleton;
        let id = sk.find(role).unwrap();
        let lower = sk.bones[id].parent.unwrap();
        let upper = sk.bones[lower].parent.unwrap();
        let origin = sk.world(upper);
        let target = (origin.0 + 40.0, origin.1 + 50.0);
        assert!(posing::move_joint(&mut sk, id, target.0, target.1));
        let actual = sk.world(id);
        assert!(
            (actual.0 - target.0).hypot(actual.1 - target.1) < 0.02,
            "{role:?}: {actual:?}"
        );
        let elbow = sk.world(lower);
        assert!(
            ((elbow.0 - origin.0).hypot(elbow.1 - origin.1) - sk.bones[upper].len).abs() < 0.02
        );
    }
}

#[test]
fn ik_handles_unreachable_and_locked_targets() {
    let mut sk = heroes::mas_kacamata().skeleton;
    let id = sk.find(BoneRole::HandR).unwrap();
    assert!(posing::move_joint(&mut sk, id, 10000.0, -10000.0));
    assert!(sk.bones.iter().all(|b| b.angle.is_finite()));
    sk.bones[id].locked = true;
    let before = sk.bones.clone();
    assert!(!posing::move_joint(&mut sk, id, 0.0, 0.0));
    assert_eq!(
        serde_json::to_string(&before).unwrap(),
        serde_json::to_string(&sk.bones).unwrap()
    );
}

#[test]
fn attachments_fit_follow_sampled_pose_and_survive_roundtrip() {
    let mut p = Project::default();
    prop(&mut p);
    p.attach_prop(0, 0, BoneRole::HandR).unwrap();
    let original = p.prop_transform(0, None).unwrap();
    let mut sampled = p.heroes[0].skeleton.clone();
    let arm = sampled.find(BoneRole::UpperArmR).unwrap();
    sampled.bones[arm].angle -= 0.8;
    assert_ne!(original, p.prop_transform(0, Some(&sampled)).unwrap());
    let loaded = Project::from_json(&p.to_json()).unwrap();
    assert_eq!(original, loaded.prop_transform(0, None).unwrap());
    let a = &p.attachments[&0];
    let b = anim_studio::attachment::bounds(&p.props[0]);
    assert!(((b[2] - b[0]) * a.scale - 80.0).abs() < 0.01);
    p.detach_prop(0);
    assert!(p.attachments.is_empty());
    let detached = p.prop_transform(0, None).unwrap();
    assert_eq!(
        (original.0, original.1, original.2, original.3),
        (detached.0, detached.1, detached.2, detached.3)
    );
}

#[test]
fn deleting_placements_reindexes_attachments() {
    let mut p = Project::default();
    prop(&mut p);
    prop(&mut p);
    p.hero_placements.push(p.hero_placements[0].clone());
    p.attach_prop(1, 1, BoneRole::Head).unwrap();
    p.remove_prop_placement(0);
    assert_eq!(p.attachments[&0].hero, 1);
    p.remove_hero_placement(0);
    assert_eq!(p.attachments[&0].hero, 0);
    p.remove_hero_placement(0);
    assert!(p.attachments.is_empty());
    assert!(p.validate().is_ok());
}

#[test]
fn joint_position_capture_survives_json_and_sampling() {
    let mut hero = heroes::mas_kacamata();
    let id = hero.skeleton.find(BoneRole::Head).unwrap();
    hero.skeleton.bones[id].x = 22.0;
    let mut key = Key2::new(0.0, 0);
    key.capture_bones(&hero);
    let key: Key2 = serde_json::from_str(&serde_json::to_string(&key).unwrap()).unwrap();
    hero.skeleton.bones[id].x = -20.0;
    let sk = keyframe::sample_skeleton(&[key], &hero.skeleton, 0.0).unwrap();
    assert_eq!(sk.bones[id].x, 22.0);
}

#[test]
fn female_template_and_accessory_fit_change_pixels() {
    let mut male = heroes::mas_kacamata();
    let female = heroes::mbak_kacamata();
    let draw = |h: &anim_studio::rig::Hero| {
        let mut c = Canvas::new(400, 700, [239, 228, 203]);
        render::draw_hero_rigged(
            &mut c,
            h,
            &Default::default(),
            200.0,
            660.0,
            1.0,
            false,
            &Default::default(),
        );
        c
    };
    let base = draw(&male);
    assert_ne!(base.px, draw(&female).px);
    male.outfit.accessory_fit.offset = [15.0, 8.0];
    male.outfit.accessory_fit.scale = 0.8;
    assert_ne!(base.px, draw(&male).px);
}

#[test]
fn prop_rotation_changes_pixels_and_transparent_layer_preserves_background() {
    let p = Project::default();
    let mut first = Canvas::new(500, 500, [120, 140, 160]);
    let mut rotated = first.clone();
    render::draw_prop_transformed(&mut first, &p.props[0], 250.0, 250.0, 0.8, 0.0, false);
    render::draw_prop_transformed(&mut rotated, &p.props[0], 250.0, 250.0, 0.8, 0.5, false);
    assert_ne!(first.px, rotated.px);
    assert_eq!(&rotated.px[..4], &[120, 140, 160, 255]);
}
