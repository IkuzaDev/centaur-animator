use anim_studio::{
    export::Canvas,
    image_asset::{ImageAsset, Layer, RigLayer},
    project::Project,
    rig::{Hero, Pose},
    skeleton::BoneRole,
};
fn image() -> ImageAsset {
    ImageAsset::from_rgba("red.png".into(), 2, 2, [255, 0, 0, 255].repeat(4)).unwrap()
}
#[test]
fn export_uses_embedded_background() {
    let mut p = Project::default();
    p.width = 128;
    p.height = 128;
    p.duration = 0.2;
    p.fps = 30.0;
    p.hero_placements.clear();
    p.background_image = Some(Layer::new(image(), 64.0, 64.0, 128.0));
    let dir = std::env::temp_dir().join(format!("avatar-export-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("test.mp4");
    let job = anim_studio::worker::start(p, out.to_string_lossy().into(), None, 1);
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
    let decoded = std::process::Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(&out)
        .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .output()
        .unwrap();
    assert!(decoded.status.success());
    assert_eq!(decoded.stdout.len(), 128 * 128 * 3);
    assert!(decoded.stdout[0] > 240 && decoded.stdout[1] < 10 && decoded.stdout[2] < 10);
    std::fs::remove_dir_all(dir).unwrap();
}
fn frame(p: &Project) -> Canvas {
    anim_studio::film::draw_frame(p, &p.script, 0.0, 128, 128, |_, _| Pose::default())
}
#[test]
fn background_and_embedded_image_roundtrip() {
    let mut p = Project::default();
    p.width = 128;
    p.height = 128;
    p.hero_placements.clear();
    p.background = "#0000FF".into();
    let a = frame(&p);
    assert_eq!(&a.px[..4], &[0, 0, 255, 255]);
    p.background_image = Some(Layer::new(image(), 64.0, 64.0, 128.0));
    let a = frame(&p);
    assert_eq!(&a.px[..4], &[255, 0, 0, 255]);
    let json = p.to_json();
    let restored = Project::from_json(&json).unwrap();
    assert_eq!(a.px, frame(&restored).px);
    p.background_image = None;
    p.images.push(Layer::new(image(), 64.0, 64.0, 20.0));
    let a = frame(&p);
    assert_eq!(
        &a.px[((64 * 128 + 64) * 4)..((64 * 128 + 64) * 4 + 4)],
        &[255, 0, 0, 255]
    );
    assert_eq!(&a.px[..4], &[0, 0, 255, 255]);
}
#[test]
fn transparent_layer_and_rig_rotation_are_rendered() {
    let mut hero = Hero::default();
    hero.custom_art = true;
    let id = hero.skeleton.find(BoneRole::ShoulderL).unwrap();
    let (x, y) = hero.skeleton.world(id);
    let mut layer = Layer::new(image(), 30.0, 0.0, 16.0);
    layer.pivot = [0.5, 0.5];
    hero.image_layers.push(RigLayer {
        bone: BoneRole::ShoulderL,
        layer,
    });
    let mut a = Canvas::new(128, 128, [0, 0, 0]);
    let lib = anim_studio::parts::PartLibrary::default();
    anim_studio::render::draw_hero_rigged(
        &mut a,
        &hero,
        &Pose::default(),
        34.0 - x,
        64.0 - y,
        1.0,
        false,
        &lib,
    );
    assert!(a.px.chunks_exact(4).any(|p| p[0] > 200));
    hero.skeleton.bones[id].angle += 1.0;
    let mut b = Canvas::new(128, 128, [0, 0, 0]);
    anim_studio::render::draw_hero_rigged(
        &mut b,
        &hero,
        &Pose::default(),
        34.0 - x,
        64.0 - y,
        1.0,
        false,
        &lib,
    );
    assert_ne!(a.px, b.px);
    let encoded = serde_json::to_string(&hero).unwrap();
    let loaded: Hero = serde_json::from_str(&encoded).unwrap();
    assert_eq!(
        loaded.image_layers[0].layer.image.pixels().unwrap(),
        hero.image_layers[0].layer.image.pixels().unwrap()
    );
    let transparent = ImageAsset::from_rgba("clear".into(), 1, 1, vec![255, 0, 0, 0]).unwrap();
    let layer = Layer::new(transparent, 1.0, 1.0, 2.0);
    let mut c = Canvas::new(2, 2, [1, 2, 3]);
    anim_studio::image_asset::draw(&mut c, &layer, 1.0, 1.0, 1.0, 1.0, 0.0, false);
    assert_eq!(&c.px[..4], &[1, 2, 3, 255]);
}
#[test]
fn imports_png_jpeg_webp_without_source_reference() {
    let dir = std::env::temp_dir().join(format!("anim-image-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (ext, format) in [
        ("png", image::ImageFormat::Png),
        ("jpg", image::ImageFormat::Jpeg),
        ("webp", image::ImageFormat::WebP),
    ] {
        let path = dir.join(format!("sample.{ext}"));
        image::RgbImage::from_pixel(3, 2, image::Rgb([10, 20, 30]))
            .save_with_format(&path, format)
            .unwrap();
        let asset = ImageAsset::import(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let serialized = serde_json::to_string(&asset).unwrap();
        let restored: ImageAsset = serde_json::from_str(&serialized).unwrap();
        restored.validate().unwrap();
        assert_eq!((restored.width, restored.height), (3, 2));
    }
    std::fs::remove_dir(dir).unwrap();
}
#[test]
fn rig_ids_and_invalid_assets() {
    assert_eq!(BoneRole::ShoulderL.rig_id(), "bahu.L");
    assert_eq!(BoneRole::from_key("bahu.R"), Some(BoneRole::ShoulderR));
    assert_eq!(BoneRole::from_key("shoulder_l"), Some(BoneRole::ShoulderL));
    let mut p = Project::default();
    p.heroes[0].custom_art = true;
    let duplicate = p.heroes[0].skeleton.bones[0].clone();
    p.heroes[0].skeleton.bones.push(duplicate);
    assert!(p.validate().is_err());
    assert!(ImageAsset::from_rgba("bad".into(), 0, 1, vec![]).is_err());
    let mut layer = Layer::new(image(), 0.0, 0.0, 10.0);
    layer.width = f32::NAN;
    assert!(layer.validate().is_err());
    let mut value = serde_json::to_value(image()).unwrap();
    value["png"] = serde_json::json!("invalid");
    let broken: ImageAsset = serde_json::from_value(value).unwrap();
    assert!(broken.validate().is_err());
}
