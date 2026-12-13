use anim_studio::{
    export::Canvas, heroes, parts::PartLibrary, project::Project, render, rig::Pose,
    skeleton::BoneRole,
};

#[test]
fn new_project_requires_explicit_frames() {
    let project = Project::default();
    assert!(project.anim.is_empty());
    assert_eq!(project.heroes[0].name, "Mas Kacamata");
}

#[test]
fn mirrored_avatar_is_a_horizontal_reflection() {
    let hero = heroes::mas_kacamata();
    let library = PartLibrary::default();
    let mut normal = Canvas::new(400, 440, [239, 228, 203]);
    let mut mirrored = normal.clone();
    render::draw_hero_rigged(
        &mut normal,
        &hero,
        &Pose::default(),
        200.0,
        420.0,
        0.6,
        false,
        &library,
    );
    render::draw_hero_rigged(
        &mut mirrored,
        &hero,
        &Pose::default(),
        200.0,
        420.0,
        0.6,
        true,
        &library,
    );
    for y in 0..440usize {
        for x in 0..400usize {
            let a = (y * 400 + x) * 4;
            let b = (y * 400 + 399 - x) * 4;
            assert_eq!(&normal.px[a..a + 4], &mirrored.px[b..b + 4]);
        }
    }
}

#[test]
fn smaller_head_changes_avatar_silhouette() {
    let mut hero = heroes::mas_kacamata();
    let library = PartLibrary::default();
    let render_avatar = |hero: &anim_studio::rig::Hero| {
        let mut canvas = Canvas::new(240, 300, [36, 40, 50]);
        render::draw_hero_rigged(
            &mut canvas,
            hero,
            &Pose::default(),
            120.0,
            282.0,
            0.4,
            false,
            &library,
        );
        canvas
    };
    let before = render_avatar(&hero);
    let head = hero.skeleton.find(BoneRole::Head).unwrap();
    hero.skeleton.bones[head].width = 100.0;
    let after = render_avatar(&hero);
    assert_ne!(before.px, after.px);
}
