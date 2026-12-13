use anim_studio::{
    export::Canvas,
    heroes,
    parts::{PartLibrary, Slot},
    project::Project,
    render,
    rig::{Pose, PropKind},
    skeleton::BoneRole,
};

fn avatar(hero: &anim_studio::rig::Hero) -> Canvas {
    let mut canvas = Canvas::new(400, 700, [239, 228, 203]);
    render::draw_hero_rigged(
        &mut canvas,
        hero,
        &Pose::default(),
        200.0,
        660.0,
        1.0,
        false,
        &PartLibrary::default(),
    );
    canvas
}

#[test]
fn default_arm_endpoints_match_film_fk() {
    let hero = heroes::mas_kacamata();
    for (role, sx, upper, lower) in [
        (BoneRole::HandR, 60.0, 1.35f32, 1.52f32),
        (BoneRole::HandL, -60.0, 1.9f32, 1.75f32),
    ] {
        let (x, y) = hero.skeleton.world(hero.skeleton.find(role).unwrap());
        assert!((x - (sx + upper.cos() * 46.0 + lower.cos() * 42.0)).abs() < 0.001);
        assert!((y - (-318.0 + upper.sin() * 46.0 + lower.sin() * 42.0)).abs() < 0.001);
    }
}

#[test]
fn palette_matches_original_film() {
    let p = heroes::palette();
    assert_eq!(p.outline, "#2B1B33");
    assert_eq!(p.shirt, "#E39A2D");
    assert_eq!(p.shoe, "#6B4A2E");
    assert_eq!(p.mouth, "#B8452B");
    assert_eq!(p.tooth, "#FFFFFF");
}

#[test]
fn accessories_and_short_sleeves_change_rendered_pixels() {
    let base = heroes::mas_kacamata();
    let baseline = avatar(&base);
    for accessory in ["acc.hat", "acc.headset", "acc.none"] {
        let mut hero = base.clone();
        hero.glasses = false;
        hero.outfit.set(Slot::Accessory, accessory);
        let without = avatar(&hero);
        assert_ne!(baseline.px, without.px);
        if accessory != "acc.none" {
            hero.outfit.set(Slot::Accessory, "acc.none");
            assert_ne!(without.px, avatar(&hero).px, "{accessory} must be drawn");
        }
    }
    let mut short = base.clone();
    short.outfit.set_mirrored(Slot::UpperArmL, "uparm.short");
    assert_ne!(baseline.px, avatar(&short).px);
}

#[test]
fn film_props_are_editable_persisted_and_text_is_real() {
    let p = Project::default();
    assert_eq!(p.props.len(), 5);
    assert!(p.prop_placements.is_empty());
    let loaded = Project::from_json(&p.to_json()).unwrap();
    assert_eq!(loaded.props[0].name, p.props[0].name);
    let sign = &loaded.props[0];
    let mut full = Canvas::new(440, 260, [239, 228, 203]);
    render::draw_prop(&mut full, sign, 220.0, 130.0, 1.0);
    let mut no_text = sign.clone();
    no_text.shapes.retain(|s| s.kind != PropKind::Text);
    let mut plain = Canvas::new(440, 260, [239, 228, 203]);
    render::draw_prop(&mut plain, &no_text, 220.0, 130.0, 1.0);
    assert_ne!(full.px, plain.px);
}
