use anim_studio::{
    heroes,
    keyframe::{self, Key2},
    skeleton::BoneRole,
};

#[test]
fn zero_joint_angle_is_explicitly_recorded() {
    let mut hero = heroes::mas_kacamata();
    let joint = hero.skeleton.find(BoneRole::UpperArmR).unwrap();
    hero.skeleton.bones[joint].angle = 0.0;
    let mut key = Key2::new(0.0, 0);
    key.capture_bones(&hero);
    assert_eq!(
        key.bones.angles.get(BoneRole::UpperArmR.lang_key()),
        Some(&0.0)
    );
    hero.skeleton.bones[joint].angle = 1.2;
    let serialized = serde_json::to_string(&key).unwrap();
    let restored: Key2 = serde_json::from_str(&serialized).unwrap();
    let sampled = keyframe::sample_skeleton(&[restored], &hero.skeleton, 0.0).unwrap();
    assert_eq!(sampled.bones[joint].angle, 0.0);
}
