use anim_studio::keyframe::Key2;
use anim_studio::project::{Project, Track};

#[test]
fn removing_hero_reindexes_animation_and_legacy_tracks() {
    let mut project = Project::default();
    project
        .hero_placements
        .push(project.hero_placements[0].clone());
    project.anim.insert(1, vec![Key2::new(0.0, 2)]);
    project.tracks.push(Track {
        placement: 1,
        keys: vec![],
    });
    assert!(project.remove_hero_placement(0));
    assert_eq!(project.anim.len(), 1);
    assert_eq!(project.anim[&0][0].expression, 2);
    assert_eq!(project.tracks[0].placement, 0);
    assert!(!project.remove_hero_placement(99));
}

#[test]
fn empty_cast_expression_is_safe() {
    let mut project = Project::default();
    project.heroes.clear();
    let expression = project.expression_of(&project.hero_placements[0], 0);
    assert!(!expression.name.is_empty());
}

#[test]
fn loading_rejects_invalid_dimensions_and_references() {
    let mut project = Project::default();
    project.width = 0;
    assert!(Project::from_json(&project.to_json()).is_none());
    project.width = 1080;
    project.hero_placements[0].hero_index = 999;
    assert!(Project::from_json(&project.to_json()).is_none());
}

#[test]
fn captured_tilt_roundtrips_without_damping() {
    let preset = anim_studio::rig::Pose::default();
    let mut live = preset;
    live.head_tilt = 0.4;
    let key = Key2::capture(0.0, 0, &preset, &live);
    let mut restored = preset;
    key.apply(&mut restored);
    assert!((restored.head_tilt - live.head_tilt).abs() < 1e-5);
}

#[test]
fn file_roundtrip_and_failed_save_preserve_original() {
    let directory = std::env::temp_dir().join(format!("anim-studio-io-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("project.anim.json");
    let mut project = Project::default();
    project.save(&path).unwrap();
    assert_eq!(Project::load(&path).unwrap().to_json(), project.to_json());
    let before = std::fs::read(&path).unwrap();
    project.fps = 0.0;
    assert!(project.save(&path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    std::fs::remove_dir_all(directory).unwrap();
}
