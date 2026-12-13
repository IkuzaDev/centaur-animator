use crate::rig::{Prop, PropKind, PropShape};
pub fn blank() -> Prop {
    Prop {
        name: "Properti Baru".into(),
        shapes: Vec::new(),
    }
}
pub fn shape(kind: PropKind) -> PropShape {
    PropShape {
        image: None,
        kind,
        x: 0.0,
        y: 0.0,
        w: 160.0,
        h: if kind == PropKind::Text { 40.0 } else { 100.0 },
        fill: if kind == PropKind::Text {
            "#2B1B33"
        } else {
            "#E39A2D"
        }
        .into(),
        line: if kind == PropKind::Text { 0.0 } else { 4.0 },
        line_color: "#2B1B33".into(),
        rotation: 0.0,
        label: if kind == PropKind::Text {
            "Teks baru"
        } else {
            ""
        }
        .into(),
    }
}
pub fn validate(prop: &Prop) -> Result<(), String> {
    if prop.name.trim().is_empty() {
        return Err("Nama properti wajib diisi".into());
    }
    if prop.shapes.len() > 512 {
        return Err("Maksimal 512 layer per properti".into());
    }
    let color = |s: &str| {
        s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|c| c.is_ascii_hexdigit())
    };
    for s in &prop.shapes {
        if let Some(image) = &s.image {
            image.validate()?;
        }
        if ![s.x, s.y, s.w, s.h, s.line, s.rotation]
            .iter()
            .all(|v| v.is_finite())
            || s.w <= 0.0
            || s.h <= 0.0
            || s.w > 4096.0
            || s.h > 4096.0
            || s.x.abs() > 8192.0
            || s.y.abs() > 8192.0
            || !(0.0..=64.0).contains(&s.line)
            || s.label.chars().count() > 2048
            || !color(&s.fill)
            || !color(&s.line_color)
        {
            return Err(
                "Layer tidak valid: periksa ukuran, posisi, warna #RRGGBB, dan teks".into(),
            );
        }
    }
    Ok(())
}
pub fn duplicate(prop: &mut Prop, index: usize) -> Option<usize> {
    if prop.shapes.len() >= 512 {
        return None;
    }
    let mut copy = prop.shapes.get(index)?.clone();
    copy.x += 12.0;
    copy.y += 12.0;
    if copy.x.abs() > 8192.0 || copy.y.abs() > 8192.0 {
        return None;
    }
    prop.shapes.insert(index + 1, copy);
    Some(index + 1)
}
pub fn reorder(prop: &mut Prop, index: usize, forward: bool) -> usize {
    let dest = if forward {
        index.checked_add(1)
    } else {
        index.checked_sub(1)
    };
    if let Some(dest) = dest.filter(|d| *d < prop.shapes.len() && index < prop.shapes.len()) {
        prop.shapes.swap(index, dest);
        dest
    } else {
        index
    }
}
pub fn pick(prop: &Prop, x: f32, y: f32) -> Option<usize> {
    prop.shapes.iter().enumerate().rev().find_map(|(i, s)| {
        let (sin, cos) = s.rotation.sin_cos();
        let dx = x - s.x;
        let dy = y - s.y;
        let lx = dx * cos + dy * sin;
        let ly = -dx * sin + dy * cos;
        let inside = if s.kind == PropKind::Ellipse {
            (lx / (s.w * 0.5)).powi(2) + (ly / (s.h * 0.5)).powi(2) <= 1.0
        } else {
            lx.abs() <= s.w * 0.5 && ly.abs() <= s.h * 0.5
        };
        inside.then_some(i)
    })
}
pub fn center(prop: &mut Prop) {
    let b = crate::attachment::bounds(prop);
    let center = [(b[0] + b[2]) * 0.5, (b[1] + b[3]) * 0.5];
    for s in &mut prop.shapes {
        s.x -= center[0];
        s.y -= center[1];
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blank_and_signed_zero_values_roundtrip() {
        let mut prop = blank();
        assert!(prop.shapes.is_empty());
        assert!(validate(&prop).is_ok());
        let mut s = shape(PropKind::Rect);
        s.x = -125.5;
        s.y = 0.0;
        s.rotation = -90.0_f32.to_radians();
        s.line = 0.0;
        prop.shapes.push(s);
        assert!(validate(&prop).is_ok());
        let loaded: Prop = serde_json::from_str(&serde_json::to_string(&prop).unwrap()).unwrap();
        assert_eq!(loaded.shapes[0].x, -125.5);
        assert_eq!(loaded.shapes[0].y, 0.0);
        assert_eq!(loaded.shapes[0].line, 0.0);
        assert!(loaded.shapes[0].rotation < 0.0);
    }
    #[test]
    fn edit_layers_roundtrip_and_preserve_order() {
        let mut prop = Prop {
            name: "Kartu custom".into(),
            shapes: vec![shape(PropKind::Rect), shape(PropKind::Text)],
        };
        let copy = duplicate(&mut prop, 1).unwrap();
        assert_eq!(copy, 2);
        prop.shapes[copy].label = "Mas Kacamata".into();
        assert_eq!(reorder(&mut prop, copy, false), 1);
        let decoded: Prop = serde_json::from_str(&serde_json::to_string(&prop).unwrap()).unwrap();
        assert_eq!(decoded.shapes[1].label, "Mas Kacamata");
        assert_eq!(decoded.shapes[2].label, "Teks baru");
        assert!(validate(&decoded).is_ok());
    }
    #[test]
    fn picker_handles_rotation_layers_and_ellipse_corners() {
        let mut p = Prop {
            name: "Test".into(),
            shapes: vec![shape(PropKind::Rect)],
        };
        p.shapes[0].rotation = std::f32::consts::FRAC_PI_2;
        assert_eq!(pick(&p, 0.0, 70.0), Some(0));
        assert_eq!(pick(&p, 70.0, 0.0), None);
        p.shapes.push(shape(PropKind::Ellipse));
        assert_eq!(pick(&p, 0.0, 0.0), Some(1));
        assert_ne!(pick(&p, 79.0, 49.0), Some(1));
    }
    #[test]
    fn center_and_validation_cover_empty_and_invalid_shapes() {
        let mut p = Prop {
            name: "Kosong".into(),
            shapes: vec![],
        };
        center(&mut p);
        assert!(validate(&p).is_ok());
        let mut s = shape(PropKind::Rect);
        s.x = 350.0;
        s.y = -200.0;
        p.shapes.push(s);
        center(&mut p);
        assert_eq!((p.shapes[0].x, p.shapes[0].y), (0.0, 0.0));
        p.shapes[0].fill = "#notrgb".into();
        assert!(validate(&p).is_err());
        p.shapes[0].fill = "#ABCDEF".into();
        p.shapes[0].w = f32::NAN;
        assert!(validate(&p).is_err());
    }
}
