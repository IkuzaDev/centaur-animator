use crate::{
    export::Canvas,
    rig::{Hero, Prop},
    skeleton::BoneRole,
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Part {
    pub bone: BoneRole,
    pub art: Prop,
    pub offset: [f32; 2],
    pub scale: f32,
    pub rotation: f32,
    pub visible: bool,
}
impl Part {
    pub fn new(bone: BoneRole, art: Prop) -> Self {
        Self {
            bone,
            art,
            offset: [0.0; 2],
            scale: 1.0,
            rotation: 0.0,
            visible: true,
        }
    }
}
pub fn validate(hero: &Hero) -> Result<(), String> {
    if hero.vector_layers.len() > 128 {
        return Err("Maksimal 128 bagian avatar manual".into());
    }
    for part in &hero.vector_layers {
        crate::prop_maker::validate(&part.art)?;
        if part.art.shapes.iter().any(|s| s.image.is_some()) {
            return Err("Bagian avatar manual harus berupa bentuk, bukan gambar impor".into());
        }
        if hero.skeleton.find(part.bone).is_none()
            || !part.scale.is_finite()
            || part.scale <= 0.0
            || part.scale > 20.0
            || !part.rotation.is_finite()
            || part.offset.iter().any(|v| !v.is_finite())
        {
            return Err("Transform bagian avatar tidak valid".into());
        }
    }
    Ok(())
}
pub fn commit(
    hero: &mut Hero,
    bone: BoneRole,
    index: Option<usize>,
    art: Prop,
) -> Result<(), String> {
    let mut copy = hero.clone();
    if let Some(i) = index {
        copy.vector_layers
            .get_mut(i)
            .ok_or("Bagian avatar sudah berubah")?
            .art = art;
    } else {
        copy.vector_layers.push(Part::new(bone, art));
    }
    validate(&copy)?;
    *hero = copy;
    Ok(())
}
pub fn draw(c: &mut Canvas, hero: &Hero, x: f32, y: f32, scale: f32) {
    for part in &hero.vector_layers {
        if !part.visible {
            continue;
        }
        let Some(id) = hero.skeleton.find(part.bone) else {
            continue;
        };
        if !hero.skeleton.bones[id].visible {
            continue;
        }
        let (bx, by) = hero.skeleton.world(id);
        let angle = hero.skeleton.world_angle(id);
        let (s, co) = angle.sin_cos();
        let [dx, dy] = part.offset;
        crate::render::draw_prop_transformed(
            c,
            &part.art,
            x + (bx + dx * co - dy * s) * scale,
            y + (by + dx * s + dy * co) * scale,
            scale * part.scale,
            angle + part.rotation,
            false,
        );
    }
}
pub const BODY_PARTS: [BoneRole; 15] = [
    BoneRole::ThighL,
    BoneRole::ShinL,
    BoneRole::FootL,
    BoneRole::ThighR,
    BoneRole::ShinR,
    BoneRole::FootR,
    BoneRole::Torso,
    BoneRole::Neck,
    BoneRole::UpperArmL,
    BoneRole::LowerArmL,
    BoneRole::HandL,
    BoneRole::UpperArmR,
    BoneRole::LowerArmR,
    BoneRole::HandR,
    BoneRole::Head,
];
pub fn suggested_part(hero: &Hero, role: BoneRole) -> Result<Prop, String> {
    use crate::rig::PropKind;
    let bone = hero.skeleton.bone(role).ok_or("Sendi tidak tersedia")?;
    let mut shape = crate::prop_maker::shape(PropKind::RoundRect);
    let skin = hero.palette.skin.clone();
    let (w, h, y, color) = match role {
        BoneRole::Head => (
            bone.width.max(60.0) * 1.7,
            bone.width.max(60.0) * 1.65,
            0.0,
            skin,
        ),
        BoneRole::Torso => (118.0, 180.0, 70.0, hero.palette.shirt.clone()),
        BoneRole::Neck => (36.0, 40.0, 0.0, skin),
        BoneRole::HandL | BoneRole::HandR => (28.0, 34.0, 10.0, skin),
        BoneRole::FootL | BoneRole::FootR => (48.0, 26.0, 12.0, hero.palette.shoe.clone()),
        BoneRole::UpperArmL | BoneRole::UpperArmR => (
            bone.width.max(24.0),
            bone.len.max(10.0),
            bone.len * 0.5,
            hero.palette.shirt.clone(),
        ),
        BoneRole::LowerArmL | BoneRole::LowerArmR => (
            bone.width.max(20.0),
            bone.len.max(10.0),
            bone.len * 0.5,
            skin,
        ),
        BoneRole::ThighL | BoneRole::ThighR | BoneRole::ShinL | BoneRole::ShinR => (
            bone.width.max(24.0),
            bone.len.max(10.0),
            bone.len * 0.5,
            hero.palette.pants.clone(),
        ),
        _ => (40.0, 30.0, 0.0, hero.palette.shirt.clone()),
    };
    shape.w = w;
    shape.h = h;
    shape.y = y;
    shape.fill = color;
    shape.line = 3.0;
    if matches!(role, BoneRole::Head | BoneRole::HandL | BoneRole::HandR) {
        shape.kind = PropKind::Ellipse;
    }
    let mut shapes = vec![shape];
    if role == BoneRole::Head {
        for x in [-w * 0.18, w * 0.18] {
            let mut eye = crate::prop_maker::shape(PropKind::Ellipse);
            eye.x = x;
            eye.y = -h * 0.04;
            eye.w = 12.0;
            eye.h = 18.0;
            eye.fill = "#2B1B33".into();
            eye.line = 0.0;
            shapes.push(eye);
        }
        let mut mouth = crate::prop_maker::shape(PropKind::RoundRect);
        mouth.y = h * 0.22;
        mouth.w = 34.0;
        mouth.h = 6.0;
        mouth.fill = "#2B1B33".into();
        mouth.line = 0.0;
        shapes.push(mouth);
    }
    Ok(Prop {
        name: role.label().into(),
        shapes,
    })
}
pub fn fill_missing_parts(hero: &mut Hero) -> Result<usize, String> {
    let mut copy = hero.clone();
    let mut added = 0;
    for role in BODY_PARTS {
        if role == BoneRole::Accessory {
            continue;
        }
        if copy.skeleton.find(role).is_some() && !copy.vector_layers.iter().any(|p| p.bone == role)
        {
            let art = suggested_part(&copy, role)?;
            copy.vector_layers.push(Part::new(role, art));
            added += 1;
        }
    }
    validate(&copy)?;
    *hero = copy;
    Ok(added)
}
pub fn paired_role(role: BoneRole) -> Option<BoneRole> {
    use BoneRole::*;
    Some(match role {
        ShoulderL => ShoulderR,
        ShoulderR => ShoulderL,
        UpperArmL => UpperArmR,
        UpperArmR => UpperArmL,
        LowerArmL => LowerArmR,
        LowerArmR => LowerArmL,
        HandL => HandR,
        HandR => HandL,
        ThighL => ThighR,
        ThighR => ThighL,
        ShinL => ShinR,
        ShinR => ShinL,
        FootL => FootR,
        FootR => FootL,
        _ => return None,
    })
}
pub fn copy_to_other_side(hero: &mut Hero, index: usize) -> Result<(), String> {
    let mut part = hero
        .vector_layers
        .get(index)
        .ok_or("Bagian tidak ditemukan")?
        .clone();
    let role = paired_role(part.bone).ok_or("Bagian ini tidak memiliki pasangan")?;
    if hero.vector_layers.iter().any(|p| p.bone == role) {
        return Err("Bagian pasangan sudah ada; tidak ditimpa".into());
    }
    part.bone = role;
    part.art.name = role.label().into();
    part.offset[0] = -part.offset[0];
    part.rotation = -part.rotation;
    for shape in &mut part.art.shapes {
        shape.x = -shape.x;
        shape.rotation = -shape.rotation;
    }
    let mut copy = hero.clone();
    copy.vector_layers.push(part);
    validate(&copy)?;
    *hero = copy;
    Ok(())
}
pub fn image_prop(image: crate::image_asset::ImageAsset) -> Prop {
    let mut shape = crate::prop_maker::shape(crate::rig::PropKind::Rect);
    let ratio = 300.0 / image.width.max(image.height) as f32;
    shape.w = image.width as f32 * ratio;
    shape.h = image.height as f32 * ratio;
    shape.line = 0.0;
    let name = image.name.clone();
    shape.image = Some(image);
    Prop {
        name,
        shapes: vec![shape],
    }
}
