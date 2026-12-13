use anim_studio::{avatar_art as art, project::Project, rig::Hero, skeleton::BoneRole};
#[test]
fn starter_adds_only_missing_parts_and_preserves_rig() {
    let mut h = Hero::default();
    h.custom_art = true;
    let rig = serde_json::to_string(&h.skeleton).unwrap();
    let added = art::fill_missing_parts(&mut h).unwrap();
    assert_eq!(added, art::BODY_PARTS.len());
    assert_eq!(art::fill_missing_parts(&mut h).unwrap(), 0);
    assert_eq!(serde_json::to_string(&h.skeleton).unwrap(), rig);
    assert!(h
        .vector_layers
        .iter()
        .all(|p| p.art.shapes.iter().all(|s| s.image.is_none())));
    h.vector_layers[0].art.shapes[0].fill = "#123456".into();
    art::fill_missing_parts(&mut h).unwrap();
    assert_eq!(h.vector_layers[0].art.shapes[0].fill, "#123456");
}
#[test]
fn suggested_shapes_are_valid_for_every_present_role() {
    let h = Hero::default();
    for role in anim_studio::skeleton::BoneRole::ALL {
        if h.skeleton.find(role).is_some() {
            let p = art::suggested_part(&h, role).unwrap();
            anim_studio::prop_maker::validate(&p).unwrap();
            assert!(!p.shapes.is_empty());
        }
    }
}
#[test]
fn paired_part_mirrors_local_art_and_never_overwrites() {
    let mut h = Hero::default();
    h.custom_art = true;
    let mut p = art::suggested_part(&h, BoneRole::UpperArmL).unwrap();
    p.shapes[0].x = 12.0;
    p.shapes[0].rotation = 0.3;
    art::commit(&mut h, BoneRole::UpperArmL, None, p).unwrap();
    art::copy_to_other_side(&mut h, 0).unwrap();
    let q = &h.vector_layers[1];
    assert_eq!(q.bone, BoneRole::UpperArmR);
    assert_eq!(q.art.shapes[0].x, -12.0);
    assert_eq!(q.art.shapes[0].rotation, -0.3);
    let before = serde_json::to_string(&h).unwrap();
    assert!(art::copy_to_other_side(&mut h, 0).is_err());
    assert_eq!(before, serde_json::to_string(&h).unwrap());
}
#[test]
fn starter_roundtrips_and_renders_in_public_path() {
    let mut p = Project::default();
    p.heroes[0].custom_art = true;
    art::fill_missing_parts(&mut p.heroes[0]).unwrap();
    let saved = Project::from_json(&p.to_json()).unwrap();
    let a = anim_studio::worker::render_still(&p, 0.0, 270, 480);
    let b = anim_studio::worker::render_still(&saved, 0.0, 270, 480);
    assert_eq!(a.px, b.px);
    p.heroes[0].vector_layers.clear();
    assert_ne!(
        a.px,
        anim_studio::worker::render_still(&p, 0.0, 270, 480).px
    );
}
