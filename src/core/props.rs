use crate::rig::{Prop, PropKind, PropShape};
fn shape(kind: PropKind, x: f32, y: f32, w: f32, h: f32, fill: &str, line: f32) -> PropShape {
    PropShape {
        image: None,
        kind,
        x,
        y,
        w,
        h,
        fill: fill.into(),
        line,
        line_color: "#2B1B33".into(),
        rotation: 0.0,
        label: String::new(),
    }
}
fn rect(x: f32, y: f32, w: f32, h: f32, fill: &str, line: f32) -> PropShape {
    shape(PropKind::RoundRect, x, y, w, h, fill, line)
}
fn label(text: &str, x: f32, y: f32, w: f32, h: f32, color: &str) -> PropShape {
    let mut s = shape(PropKind::Text, x, y, w, h, color, 0.0);
    s.label = text.into();
    s
}
pub fn builtin() -> Vec<Prop> {
    let sign = Prop {
        name: "Papan FORTRAN · Mas Kacamata".into(),
        shapes: vec![
            rect(0.0, 0.0, 380.0, 220.0, "#A5794F", 7.0),
            rect(0.0, 0.0, 344.0, 184.0, "#8B6242", 0.0),
            label("FORTRAN", 0.0, -34.0, 300.0, 48.0, "#F7EBD0"),
            label("1957", 0.0, 20.0, 260.0, 34.0, "#E8B43A"),
            label("PERTAMA DI DUNIA", 0.0, 65.0, 300.0, 22.0, "#F7EBD0"),
        ],
    };
    let mut blueprint = Prop {
        name: "Blueprint · Mas Kacamata".into(),
        shapes: vec![
            rect(0.0, 97.0, 380.0, 210.0, "#4A7BE8", 6.0),
            rect(0.0, 0.0, 140.0, 68.0, "#3F6FD8", 6.0),
            shape(PropKind::Ellipse, 0.0, -34.0, 140.0, 40.0, "#5B89F0", 5.0),
        ],
    };
    for i in 0..7 {
        blueprint.shapes.push(rect(
            0.0,
            24.0 + i as f32 * 26.0,
            344.0,
            2.5,
            "#BFD3FF",
            0.0,
        ));
    }
    let desk = Prop {
        name: "Meja kayu · Mas Kacamata".into(),
        shapes: vec![
            rect(-176.0, 79.0, 20.0, 130.0, "#6E4A31", 5.0),
            rect(176.0, 79.0, 20.0, 130.0, "#6E4A31", 5.0),
            rect(0.0, -2.0, 400.0, 32.0, "#8B6242", 6.0),
        ],
    };
    let mut computer = Prop {
        name: "Komputer Z4 · Mas Kacamata".into(),
        shapes: vec![
            rect(0.0, -130.0, 340.0, 260.0, "#6E6A5E", 7.0),
            rect(0.0, -210.0, 300.0, 60.0, "#4F4C43", 5.0),
            label("Z4", 0.0, -208.0, 240.0, 40.0, "#E8B43A"),
        ],
    };
    for row in 0..4 {
        for col in 0..7 {
            computer.shapes.push(rect(
                -126.0 + col as f32 * 40.0,
                -138.0 + row as f32 * 34.0,
                28.0,
                24.0,
                if (row + col) % 2 == 0 {
                    "#E8B43A"
                } else {
                    "#3A3730"
                },
                3.0,
            ));
        }
    }
    let mut papers = Prop {
        name: "Tumpukan kertas · Mas Kacamata".into(),
        shapes: Vec::new(),
    };
    for i in 0..9 {
        papers.shapes.push(rect(
            (i % 3) as f32 * 5.0,
            -14.0 * i as f32,
            240.0,
            18.0,
            if i % 2 == 0 { "#EADDC6" } else { "#F3E6D2" },
            3.0,
        ));
    }
    vec![sign, blueprint, desk, computer, papers]
}
