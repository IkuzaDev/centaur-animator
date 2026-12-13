use serde::{Deserialize, Serialize};
use crate::rig::{Expression, Hero, Prop};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroPlacement {
    pub hero_index: usize,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub flip: bool,
    pub visible: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropPlacement {
    pub prop_index: usize,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub rotation: f32,
    pub visible: bool,
    pub t_in: f32,
    pub t_out: f32,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Key {
    pub t: f32,
    pub expression: usize,
    pub brow: Option<f32>,
    pub eye: Option<f32>,
    pub curve: Option<f32>,
    pub blush: Option<f32>,
    pub tilt: Option<f32>,
    pub jaw: Option<f32>,
    pub arm_front: Option<[f32; 2]>,
    pub arm_back: Option<[f32; 2]>,
    pub leg_front: Option<[f32; 2]>,
    pub leg_back: Option<[f32; 2]>,
    pub spine_lean: Option<f32>,
    pub spine_twist: Option<f32>,
    pub head_turn: Option<f32>,
    pub wide: Option<f32>,
    pub round: Option<f32>,
    pub teeth: Option<f32>,
    pub arc: Option<crate::rig::EyeArc>,
    pub hold: f32,
}
impl Key {
    pub fn new(t: f32, expression: usize) -> Self {
        Key {
            t,
            expression,
            brow: None,
            eye: None,
            curve: None,
            blush: None,
            tilt: None,
            jaw: None,
            arm_front: None,
            arm_back: None,
            leg_front: None,
            leg_back: None,
            spine_lean: None,
            spine_twist: None,
            head_turn: None,
            wide: None,
            round: None,
            teeth: None,
            arc: None,
            hold: 0.0,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub placement: usize,
    pub keys: Vec<Key>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioTrack {
    pub name: String,
    pub path: Option<String>,
    pub volume: f32,
    pub pan: f32,
    pub fade_in: f32,
    pub fade_out: f32,
    pub muted: bool,
    pub solo: bool,
    pub start_time: f32,
    pub r#loop: bool,
    pub duration: f32,
    #[serde(default)]
    pub stabilize: bool,
}
impl Default for AudioTrack {
    fn default() -> Self {
        AudioTrack {
            name: "Audio Track".into(),
            path: None,
            volume: 1.0,
            pan: 0.0,
            fade_in: 0.0,
            fade_out: 0.0,
            muted: false,
            solo: false,
            start_time: 0.0,
            r#loop: false,
            duration: 0.0,
            stabilize: false,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Envelope {
    pub fps: f32,
    pub jaw: Vec<f32>,
    pub wide: Vec<f32>,
    pub round: Vec<f32>,
}
impl AudioTrack {
    pub fn gain_at(&self, t: f32, any_solo: bool) -> f32 {
        if self.muted || self.path.is_none() {
            return 0.0;
        }
        if any_solo && !self.solo {
            return 0.0;
        }
        let mut gain = self.volume;
        let track_start = self.start_time;
        let track_end = track_start + self.duration.max(0.01);
        if t >= track_start && t < track_end {
            if self.fade_in > 0.0 {
                let time_since_start = t - track_start;
                if time_since_start < self.fade_in {
                    gain *= time_since_start / self.fade_in;
                }
            }
            if self.fade_out > 0.0 {
                let time_to_end = track_end - t;
                if time_to_end < self.fade_out {
                    gain *= time_to_end / self.fade_out;
                }
            }
        } else {
            return 0.0;
        }
        gain.max(0.0)
    }
}
impl Envelope {
    pub fn sample(&self, t: f32) -> (f32, f32, f32) {
        if self.jaw.is_empty() {
            return (0.0, 0.5, 0.0);
        }
        let i = (t * self.fps).round().max(0.0) as usize;
        let i = i.min(self.jaw.len() - 1);
        let a = self.jaw.get(i.saturating_sub(1)).copied().unwrap_or(0.0);
        let b = self.jaw[i];
        let c = self.jaw.get(i + 1).copied().unwrap_or(b);
        (
            (a + 2.0 * b + c) / 4.0,
            self.wide.get(i).copied().unwrap_or(0.5),
            self.round.get(i).copied().unwrap_or(0.0),
        )
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub duration: f32,
    pub heroes: Vec<Hero>,
    pub props: Vec<Prop>,
    pub hero_placements: Vec<HeroPlacement>,
    pub prop_placements: Vec<PropPlacement>,
    #[serde(default)]
    pub attachments: std::collections::BTreeMap<usize, crate::attachment::Attachment>,
    pub tracks: Vec<Track>,
    #[serde(default)]
    pub anim: std::collections::BTreeMap<usize, Vec<crate::keyframe::Key2>>,
    #[serde(default)]
    pub envelope: Envelope,
    pub background: String,
    #[serde(default)]
    pub background_image: Option<crate::image_asset::Layer>,
    #[serde(default)]
    pub images: Vec<crate::image_asset::Layer>,
    #[serde(default)]
    pub script: crate::scene::Script,
    #[serde(default)]
    pub caption: CaptionStyle,
    #[serde(default)]
    pub dub: crate::dub::Settings,
    #[serde(default)]
    pub audio_file: Option<String>,
    #[serde(default = "default_master_volume")]
    pub master_volume: f32,
    #[serde(default = "default_master_volume")]
    pub voice_volume: f32,
    #[serde(default)]
    pub voice_stabilize: bool,
    #[serde(default = "default_master_volume")]
    pub music_volume: f32,
    #[serde(default)]
    pub audio_tracks: Vec<AudioTrack>,
}
fn default_master_volume() -> f32 {
    1.0
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptionStyle {
    pub enabled: bool,
    pub fill: String,
    pub text: String,
    pub outline: String,
    pub px: f32,
    pub max_w: f32,
    pub bottom_y: f32,
    pub radius: f32,
    pub pad: f32,
}
impl Default for CaptionStyle {
    fn default() -> Self {
        CaptionStyle {
            enabled: true,
            fill: "#F7EBD0".into(),
            text: "#2B1B33".into(),
            outline: "#2B1B33".into(),
            px: 36.0,
            max_w: 860.0,
            bottom_y: 1700.0,
            radius: 14.0,
            pad: 45.0,
        }
    }
}
impl Default for Project {
    fn default() -> Self {
        let hero = crate::heroes::mas_kacamata();
        Project {
            name: "Untitled".into(),
            width: 1080,
            height: 1920,
            fps: 30.0,
            duration: 10.0,
            heroes: vec![hero],
            props: crate::props::builtin(),
            hero_placements: vec![HeroPlacement {
                hero_index: 0,
                x: 340.0,
                y: 1580.0,
                scale: 1.16,
                flip: false,
                visible: true,
            }],
            prop_placements: Vec::new(),
            attachments: std::collections::BTreeMap::new(),
            tracks: Vec::new(),
            anim: std::collections::BTreeMap::new(),
            envelope: Envelope::default(),
            background_image: None,
            images: Vec::new(),
            background: "#EFE4CB".into(),
            script: crate::scene::Script::default(),
            caption: CaptionStyle::default(),
            dub: Default::default(),
            audio_file: None,
            master_volume: 1.0,
            voice_volume: 1.0,
            voice_stabilize: false,
            music_volume: 1.0,
            audio_tracks: Vec::new(),
        }
    }
}
impl Project {
    pub fn sample_track(&self, track_index: usize, t: f32) -> Option<(usize, Key)> {
        let track = self.tracks.get(track_index)?;
        if track.keys.is_empty() {
            return None;
        }
        let mut idx = 0;
        for (i, k) in track.keys.iter().enumerate() {
            if k.t <= t {
                idx = i;
            } else {
                break;
            }
        }
        Some((idx, track.keys[idx].clone()))
    }
    pub fn expression_of(&self, placement: &HeroPlacement, id: usize) -> Expression {
        self.heroes
            .get(placement.hero_index)
            .and_then(|hero| hero.expressions.get(id))
            .cloned()
            .unwrap_or_else(|| Expression::defaults()[0].clone())
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".into())
    }
    pub fn from_json(s: &str) -> Option<Project> {
        let project: Project = serde_json::from_str(s).ok()?;
        project.validate().ok()?;
        Some(project)
    }
    pub fn render_duration(&self) -> f32 {
        let script_dur = self.script.duration();
        if script_dur > 0.0 {
            return script_dur;
        }
        let mut last = 0.0f32;
        for keys in self.anim.values() {
            for k in keys {
                if k.t > last {
                    last = k.t;
                }
            }
        }
        if last > 0.0 {
            return last + 1.0 / self.fps.max(1.0);
        }
        self.duration.max(1.0 / self.fps.max(1.0))
    }
    pub fn render_frames(&self) -> u32 {
        (self.render_duration() * self.fps).round().max(1.0) as u32
    }
    pub fn validate(&self) -> Result<(), String> {
        self.dub.validate()?;
        if let Some(layer) = &self.background_image {
            layer.validate()?;
        }
        if self.images.len() > 128 {
            return Err("Maksimal 128 layer gambar".into());
        }
        for layer in &self.images {
            layer.validate()?;
        }
        for prop in &self.props {
            crate::prop_maker::validate(prop)?;
        }
        for hero in &self.heroes {
            crate::avatar_art::validate(hero)?;
            if hero.image_layers.len() > 128 {
                return Err("Maksimal 128 bagian avatar".into());
            }
            for layer in &hero.image_layers {
                layer.layer.validate()?;
                if hero.skeleton.find(layer.bone).is_none() {
                    return Err("ID rig gambar tidak ditemukan".into());
                }
            }
            let mut roles = std::collections::HashSet::new();
            for bone in &hero.skeleton.bones {
                if hero.custom_art
                    && !matches!(
                        bone.role,
                        crate::skeleton::BoneRole::Helper | crate::skeleton::BoneRole::Accessory
                    )
                    && !roles.insert(bone.role.lang_key())
                {
                    return Err("ID rig utama harus unik".into());
                }
            }
        }
        if self
            .audio_file
            .as_ref()
            .is_some_and(|p| p.len() > 8192 || p.contains('\0'))
        {
            return Err("Referensi audio tidak valid".into());
        }
        if !(16..=8192).contains(&self.width) || !(16..=8192).contains(&self.height) {
            return Err("Ukuran kanvas harus 16–8192 piksel".into());
        }
        if !self.fps.is_finite()
            || !(1.0..=240.0).contains(&self.fps)
            || !self.duration.is_finite()
            || self.duration <= 0.0
        {
            return Err("FPS atau durasi proyek tidak valid".into());
        }
        if self.hero_placements.iter().any(|p| {
            p.hero_index >= self.heroes.len()
                || !p.x.is_finite()
                || !p.y.is_finite()
                || !p.scale.is_finite()
                || p.scale <= 0.0
        }) || self.prop_placements.iter().any(|p| {
            p.prop_index >= self.props.len()
                || !p.x.is_finite()
                || !p.y.is_finite()
                || !p.scale.is_finite()
                || p.scale <= 0.0
        }) || self.anim.keys().any(|i| *i >= self.hero_placements.len())
        {
            return Err("Referensi atau transform objek tidak valid".into());
        }
        for keys in self.anim.values() {
            for k in keys {
                if k.position
                    .is_some_and(|xy| xy.iter().any(|v| !v.is_finite() || v.abs() > 32768.0))
                {
                    return Err("Posisi frame tidak valid".into());
                }
            }
        }
        for (index, a) in &self.attachments {
            let hero = self
                .hero_placements
                .get(a.hero)
                .and_then(|p| self.heroes.get(p.hero_index));
            if *index >= self.prop_placements.len()
                || hero.and_then(|h| h.skeleton.find(a.bone)).is_none()
                || !a.scale.is_finite()
                || a.scale <= 0.0
                || !a.rotation.is_finite()
                || a.offset.iter().any(|v| !v.is_finite())
            {
                return Err("Pemasangan properti tidak valid".into());
            }
        }
        for hero in &self.heroes {
            let fit = &hero.outfit.accessory_fit;
            if !fit.scale.is_finite()
                || fit.scale <= 0.0
                || !fit.rotation.is_finite()
                || fit.offset.iter().any(|v| !v.is_finite())
            {
                return Err("Fit aksesori tidak valid".into());
            }
            for (index, bone) in hero.skeleton.bones.iter().enumerate() {
                let mut parent = bone.parent;
                let mut depth = 0;
                while let Some(id) = parent {
                    if id >= hero.skeleton.bones.len()
                        || id == index
                        || depth >= hero.skeleton.bones.len()
                    {
                        return Err("Hierarki tulang tidak valid atau memiliki siklus".into());
                    }
                    parent = hero.skeleton.bones[id].parent;
                    depth += 1;
                }
            }
        }
        Ok(())
    }
    pub fn load(path: &std::path::Path) -> Result<Self, String> {
        let metadata = std::fs::metadata(path).map_err(|e| e.to_string())?;
        if metadata.len() > 64 * 1024 * 1024 {
            return Err("Proyek melebihi 64 MiB".into());
        }
        let body = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let project: Self = serde_json::from_str(&body).map_err(|e| e.to_string())?;
        project.validate()?;
        Ok(project)
    }
    pub fn save(&self, path: &std::path::Path) -> Result<(), String> {
        use std::io::Write;
        self.validate()?;
        let body = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        if body.len() > 64 * 1024 * 1024 {
            return Err("Proyek melebihi 64 MiB; kurangi resolusi/jumlah gambar".into());
        }
        let mut temporary = path.as_os_str().to_os_string();
        temporary.push(format!(".{}.saving", std::process::id()));
        let temporary = std::path::PathBuf::from(temporary);
        let result = (|| {
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)
                .map_err(|e| e.to_string())?;
            file.write_all(&body)
                .and_then(|_| file.sync_all())
                .map_err(|e| e.to_string())?;
            drop(file);
            std::fs::rename(&temporary, path).map_err(|e| e.to_string())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temporary);
        }
        result
    }
    pub fn remove_hero_placement(&mut self, index: usize) -> bool {
        if index >= self.hero_placements.len() {
            return false;
        }
        let detached: Vec<_> = self
            .attachments
            .iter()
            .filter(|(_, a)| a.hero == index)
            .map(|(i, _)| *i)
            .collect();
        for i in detached {
            self.detach_prop(i);
        }
        for a in self.attachments.values_mut() {
            if a.hero > index {
                a.hero -= 1;
            }
        }
        self.hero_placements.remove(index);
        self.anim = std::mem::take(&mut self.anim)
            .into_iter()
            .filter(|(i, _)| *i != index)
            .map(|(i, keys)| (if i > index { i - 1 } else { i }, keys))
            .collect();
        self.tracks.retain(|track| track.placement != index);
        for track in &mut self.tracks {
            if track.placement > index {
                track.placement -= 1;
            }
        }
        for scene in &mut self.script.scenes {
            if scene.placement > index {
                scene.placement -= 1;
            } else if scene.placement == index {
                scene.placement = 0;
            }
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render_duration_uses_script_then_anim_then_field() {
        let mut p = Project::default();
        assert_eq!(p.render_duration(), 10.0);
        assert_eq!(p.render_frames(), 300);
        p.anim.insert(0, vec![crate::keyframe::Key2::new(2.5, 0)]);
        assert!((p.render_duration() - (2.5 + 1.0 / 30.0)).abs() < 1e-4);
        p.script.scenes.push(crate::scene::Scene {
            name: "x".into(), t0: 1.0, t1: 7.25, title: String::new(),
            tag: String::new(), bg: "#000000".into(), line: None, placement: 0,
        });
        assert_eq!(p.render_duration(), 7.25);
        assert_eq!(p.render_frames(), 218);
    }
}
