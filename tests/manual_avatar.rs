use anim_studio::{
    avatar_art,
    export::Canvas,
    image_asset::ImageAsset,
    keyframe::Key2,
    project::{Project, PropPlacement},
    prop_maker,
    rig::{Hero, PropKind},
    skeleton::BoneRole,
};
fn art() -> anim_studio::rig::Prop {
    let mut p = prop_maker::blank();
    p.name = "Lengan manual".into();
    let mut s = prop_maker::shape(PropKind::Rect);
    s.w = 32.0;
    s.h = 12.0;
    s.x = 24.0;
    s.fill = "#FF0000".into();
    s.line = 0.0;
    p.shapes.push(s);
    p
}
fn project() -> Project {
    let mut p = Project::default();
    p.width = 256;
    p.height = 256;
    p.duration = 0.2;
    p.background = "#000000".into();
    p.caption.enabled = false;
    p.script.scenes.clear();
    p.prop_placements.clear();
    p.heroes[0].custom_art = true;
    p.heroes[0].image_layers.clear();
    p.heroes[0].vector_layers.clear();
    avatar_art::commit(&mut p.heroes[0], BoneRole::ShoulderL, None, art()).unwrap();
    let id = p.heroes[0].skeleton.find(BoneRole::ShoulderL).unwrap();
    let (x, y) = p.heroes[0].skeleton.world(id);
    p.hero_placements.truncate(1);
    p.hero_placements[0].x = 90.0 - x;
    p.hero_placements[0].y = 100.0 - y;
    p.hero_placements[0].scale = 1.0;
    p.hero_placements[0].flip = false;
    p
}
#[test]
fn manual_parts_edit_atomically_and_roundtrip() {
    let mut p = project();
    let mut changed = art();
    changed.shapes[0].fill = "#00FF00".into();
    avatar_art::commit(&mut p.heroes[0], BoneRole::ShoulderL, Some(0), changed).unwrap();
    assert_eq!(p.heroes[0].vector_layers.len(), 1);
    let before = p.to_json();
    let mut invalid = art();
    invalid.shapes[0].w = f32::NAN;
    assert!(avatar_art::commit(&mut p.heroes[0], BoneRole::Head, Some(0), invalid).is_err());
    assert_eq!(before, p.to_json());
    let restored = Project::from_json(&before).unwrap();
    assert_eq!(
        anim_studio::worker::render_still(&p, 0.0, 256, 256).px,
        anim_studio::worker::render_still(&restored, 0.0, 256, 256).px
    );
    let mut h = Hero::default();
    let bad =
        avatar_art::image_prop(ImageAsset::from_rgba("image".into(), 1, 1, vec![255; 4]).unwrap());
    assert!(avatar_art::commit(&mut h, BoneRole::Head, None, bad).is_err());
    assert!(h.vector_layers.is_empty());
}
#[test]
fn manual_parts_follow_recorded_rig_in_public_renderer() {
    let mut p = project();
    let mut first = Key2::new(0.0, 0);
    first.capture_bones(&p.heroes[0]);
    let id = p.heroes[0].skeleton.find(BoneRole::ShoulderL).unwrap();
    p.heroes[0].skeleton.bones[id].angle += 1.0;
    let mut second = Key2::new(0.1, 0);
    second.capture_bones(&p.heroes[0]);
    p.anim.insert(0, vec![first, second]);
    let a = anim_studio::worker::render_still(&p, 0.0, 256, 256);
    let b = anim_studio::worker::render_still(&p, 0.1, 256, 256);
    assert!(a.px.chunks_exact(4).any(|v| v[0] > 200 && v[1] < 20));
    assert_ne!(a.px, b.px);
    let loaded = Project::from_json(&p.to_json()).unwrap();
    assert_eq!(
        b.px,
        anim_studio::worker::render_still(&loaded, 0.1, 256, 256).px
    );
}
#[test]
fn image_is_native_property_with_transparency_and_attachment() {
    let mut p = project();
    let img = ImageAsset::from_rgba(
        "proper.png".into(),
        2,
        1,
        vec![255, 0, 0, 255, 0, 255, 0, 0],
    )
    .unwrap();
    let mut prop = avatar_art::image_prop(img);
    assert!(prop_maker::validate(&prop).is_ok());
    prop.shapes[0].w = 40.0;
    prop.shapes[0].h = 20.0;
    let mut c = Canvas::new(80, 40, [0, 0, 255]);
    anim_studio::render::draw_prop_transformed(&mut c, &prop, 40.0, 20.0, 1.0, 0.0, false);
    assert_eq!(
        &c.px[(20 * 80 + 30) * 4..(20 * 80 + 30) * 4 + 4],
        &[255, 0, 0, 255]
    );
    assert_eq!(
        &c.px[(20 * 80 + 50) * 4..(20 * 80 + 50) * 4 + 4],
        &[0, 0, 255, 255]
    );
    let index = p.props.len();
    p.props.push(prop);
    p.prop_placements.push(PropPlacement {
        prop_index: index,
        x: 128.0,
        y: 128.0,
        scale: 1.0,
        rotation: 0.0,
        visible: true,
        t_in: 0.0,
        t_out: 0.2,
    });
    p.attach_prop(0, 0, BoneRole::HandL).unwrap();
    let before = p.prop_transform(0, None).unwrap();
    let id = p.heroes[0].skeleton.find(BoneRole::ShoulderL).unwrap();
    p.heroes[0].skeleton.bones[id].angle += 0.5;
    assert_ne!(before, p.prop_transform(0, None).unwrap());
    assert!(
        Project::from_json(&p.to_json()).unwrap().props[index].shapes[0]
            .image
            .is_some()
    );
}
#[test]
fn tall_images_fit_property_limits() {
    let img = ImageAsset::from_rgba("tall".into(), 1, 4096, vec![255; 4096 * 4]).unwrap();
    let prop = avatar_art::image_prop(img);
    assert!(prop_maker::validate(&prop).is_ok());
    assert_eq!(prop.shapes[0].h, 300.0);
}
#[test]
fn manual_avatar_and_image_property_export_to_mp4() {
    let mut p = project();
    let prop = avatar_art::image_prop(
        ImageAsset::from_rgba("blue".into(), 1, 1, vec![0, 0, 255, 255]).unwrap(),
    );
    let index = p.props.len();
    p.props.push(prop);
    p.prop_placements.push(PropPlacement {
        prop_index: index,
        x: 210.0,
        y: 210.0,
        scale: 0.1,
        rotation: 0.0,
        visible: true,
        t_in: 0.0,
        t_out: 0.2,
    });
    let path = std::env::temp_dir().join(format!("manual-avatar-{}.mp4", std::process::id()));
    let job = anim_studio::worker::start(p, path.to_string_lossy().into(), None, 1);
    let start = std::time::Instant::now();
    loop {
        match job.poll() {
            Some(anim_studio::worker::Progress::Done { frames, .. }) => {
                assert_eq!(frames, 6);
                break;
            }
            Some(anim_studio::worker::Progress::Failed(e)) => panic!("{e}"),
            _ => {}
        }
        assert!(start.elapsed().as_secs() < 30);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let output = std::process::Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(&path)
        .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output
        .stdout
        .chunks_exact(3)
        .any(|p| p[0] > 200 && p[1] < 40 && p[2] < 40));
    assert!(output
        .stdout
        .chunks_exact(3)
        .any(|p| p[2] > 200 && p[0] < 40 && p[1] < 40));
    std::fs::remove_file(path).unwrap();
}
