use anim_studio::{
    attachment,
    export::Canvas,
    preset,
    project::{Project, PropPlacement},
    prop_maker, render,
    rig::{Prop, PropKind},
    skeleton::BoneRole,
};

#[test]
fn authored_prop_saves_loads_renders_and_attaches() {
    let mut prop = Prop {
        name: "Kartu buatan sendiri".into(),
        shapes: vec![
            prop_maker::shape(PropKind::RoundRect),
            prop_maker::shape(PropKind::Text),
        ],
    };
    prop.shapes[0].rotation = 0.2;
    prop.shapes[1].label = "MAS KACAMATA".into();
    prop.shapes[1].w = 130.0;
    prop.shapes[1].h = 22.0;
    assert!(prop_maker::validate(&prop).is_ok());
    let path = std::env::temp_dir().join(format!("anim-prop-maker-{}.json", std::process::id()));
    preset::save_to(&path, &prop).unwrap();
    let loaded = preset::load_prop(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        serde_json::to_string(&loaded).unwrap(),
        serde_json::to_string(&prop).unwrap()
    );
    let mut first = Canvas::new(320, 320, [36, 40, 50]);
    let empty = first.px.clone();
    render::draw_prop_transformed(&mut first, &loaded, 160.0, 160.0, 1.0, 0.0, false);
    assert_ne!(first.px, empty);
    let mut project = Project::default();
    let index = project.props.len();
    project.props.push(loaded);
    project.prop_placements.push(PropPlacement {
        prop_index: index,
        x: 160.0,
        y: 160.0,
        scale: 1.0,
        rotation: 0.0,
        visible: true,
        t_in: 0.0,
        t_out: project.duration,
    });
    project.attach_prop(0, 0, BoneRole::HandR).unwrap();
    let roundtrip = Project::from_json(&project.to_json()).unwrap();
    assert_eq!(roundtrip.props[index].shapes[1].label, "MAS KACAMATA");
    assert!(roundtrip.prop_transform(0, None).is_some());
    let b = attachment::bounds(&roundtrip.props[index]);
    assert!(b.iter().all(|v| v.is_finite()));
}

#[test]
fn layer_reordering_changes_public_renderer_output() {
    let mut p = Prop {
        name: "Layer order".into(),
        shapes: vec![
            prop_maker::shape(PropKind::Rect),
            prop_maker::shape(PropKind::Ellipse),
        ],
    };
    p.shapes[1].fill = "#884488".into();
    let draw = |p: &Prop| {
        let mut c = Canvas::new(240, 240, [36, 40, 50]);
        render::draw_prop_transformed(&mut c, p, 120.0, 120.0, 1.0, 0.0, false);
        c.px
    };
    let before = draw(&p);
    prop_maker::reorder(&mut p, 1, false);
    assert_ne!(before, draw(&p));
}
