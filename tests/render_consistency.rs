use anim_studio::{
    anim, film,
    keyframe::{Interp, Key2},
    project::Project,
    skeleton::BoneRole,
};

#[test]
fn export_path_samples_recorded_bones() {
    let mut project = Project::default();
    project.script.scenes.clear();
    project.caption.enabled = false;
    let mut first = Key2::new(0.0, 0);
    first.bones.set(BoneRole::UpperArmR, -0.3);
    let mut second = Key2::new(1.0, 0);
    second.interp = Interp::Step;
    second.bones.set(BoneRole::UpperArmR, 1.1);
    project.anim.insert(0, vec![first, second]);
    let render = |t| {
        film::draw_frame(&project, &project.script, t, 270, 480, |pi, time| {
            anim::pose_resolved(&project, pi, time)
        })
    };
    let a = render(0.0);
    let b = render(1.0);
    assert_ne!(a.px, b.px, "Export must contain the recorded limb movement");
    let expected = film::draw_frame_sk(
        &project,
        &project.script,
        1.0,
        270,
        480,
        |pi, t| anim::pose_resolved(&project, pi, t),
        |pi| {
            anim_studio::keyframe::sample_skeleton(
                &project.anim[&pi],
                &project.heroes[0].skeleton,
                1.0,
            )
        },
    );
    assert_eq!(b.px, expected.px);
}

#[test]
fn invalid_asset_references_do_not_panic_renderer() {
    let mut project = Project::default();
    project.heroes.clear();
    let canvas = film::draw_frame(&project, &project.script, 0.0, 108, 192, |_, _| {
        Default::default()
    });
    assert_eq!(canvas.px.len(), 108 * 192 * 4);
}
