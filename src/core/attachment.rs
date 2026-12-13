use crate::{
    project::Project,
    rig::Prop,
    skeleton::{BoneRole, Skeleton},
};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub hero: usize,
    pub bone: BoneRole,
    pub offset: [f32; 2],
    pub scale: f32,
    pub rotation: f32,
}
pub fn bounds(prop: &Prop) -> [f32; 4] {
    let mut out = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    for s in &prop.shapes {
        let (sin, cos) = s.rotation.sin_cos();
        let w = (s.w.abs() * cos.abs() + s.h.abs() * sin.abs()) * 0.5 + s.line;
        let h = (s.w.abs() * sin.abs() + s.h.abs() * cos.abs()) * 0.5 + s.line;
        out[0] = out[0].min(s.x - w);
        out[1] = out[1].min(s.y - h);
        out[2] = out[2].max(s.x + w);
        out[3] = out[3].max(s.y + h);
    }
    if prop.shapes.is_empty() {
        [-20.0, -15.0, 20.0, 15.0]
    } else {
        out
    }
}
impl Project {
    pub fn prop_transform(
        &self,
        index: usize,
        sampled: Option<&Skeleton>,
    ) -> Option<(f32, f32, f32, f32, bool)> {
        self.prop_transform_at(index, sampled, f32::NEG_INFINITY)
    }
    pub fn prop_transform_at(
        &self,
        index: usize,
        sampled: Option<&Skeleton>,
        t: f32,
    ) -> Option<(f32, f32, f32, f32, bool)> {
        let p = self.prop_placements.get(index)?;
        let Some(a) = self.attachments.get(&index) else {
            return Some((p.x, p.y, p.scale, p.rotation, false));
        };
        let pl = crate::anim::placement_at(self, a.hero, t)?;
        let h = self.heroes.get(pl.hero_index)?;
        let sk = sampled.unwrap_or(&h.skeleton);
        let id = sk.find(a.bone)?;
        let (x, y) = sk.world(id);
        let angle = sk.world_angle(id);
        let (sin, cos) = angle.sin_cos();
        let dx = a.offset[0] * cos - a.offset[1] * sin;
        let dy = a.offset[0] * sin + a.offset[1] * cos;
        let facing = if pl.flip { -1.0 } else { 1.0 };
        Some((
            pl.x + (x + dx) * pl.scale * facing,
            pl.y + (y + dy) * pl.scale,
            pl.scale * a.scale,
            (angle + a.rotation) * facing,
            pl.flip,
        ))
    }
    pub fn attach_prop(&mut self, prop: usize, hero: usize, bone: BoneRole) -> Result<(), String> {
        let pp = self
            .prop_placements
            .get(prop)
            .ok_or("Pilih properti di scene")?;
        let pl = self
            .hero_placements
            .get(hero)
            .ok_or("Pilih avatar di scene")?;
        let h = self
            .heroes
            .get(pl.hero_index)
            .ok_or("Avatar tidak ditemukan")?;
        let id = h.skeleton.find(bone).ok_or("Sendi tidak ditemukan")?;
        let asset = self
            .props
            .get(pp.prop_index)
            .ok_or("Aset properti tidak ditemukan")?;
        let b = bounds(asset);
        let target = if bone == BoneRole::Head {
            h.skeleton.bones[id].width * 2.0
        } else {
            80.0
        };
        let scale = (target / (b[2] - b[0]).max(1.0)).clamp(0.01, 20.0);
        self.attachments.insert(
            prop,
            Attachment {
                hero,
                bone,
                offset: [-(b[0] + b[2]) * 0.5 * scale, -(b[1] + b[3]) * 0.5 * scale],
                scale,
                rotation: 0.0,
            },
        );
        Ok(())
    }
    pub fn detach_prop(&mut self, index: usize) {
        if let Some((x, y, scale, rotation, _)) = self.prop_transform(index, None) {
            if let Some(p) = self.prop_placements.get_mut(index) {
                p.x = x;
                p.y = y;
                p.scale = scale;
                p.rotation = rotation;
            }
        }
        self.attachments.remove(&index);
    }
    pub fn remove_prop_placement(&mut self, index: usize) {
        if index >= self.prop_placements.len() {
            return;
        }
        self.prop_placements.remove(index);
        self.attachments = std::mem::take(&mut self.attachments)
            .into_iter()
            .filter(|(i, _)| *i != index)
            .map(|(i, a)| (if i > index { i - 1 } else { i }, a))
            .collect();
    }
}
