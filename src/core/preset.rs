use std::fs;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use crate::rig::{Expression, Hero, Pose, Prop};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresetKind {
    Hero,
    Prop,
    Pose,
    Expression,
}
impl PresetKind {
    pub fn dir_name(self) -> &'static str {
        match self {
            PresetKind::Hero => "heroes",
            PresetKind::Prop => "props",
            PresetKind::Pose => "poses",
            PresetKind::Expression => "expressions",
        }
    }
    pub const ALL: [PresetKind; 4] = [
        PresetKind::Hero,
        PresetKind::Prop,
        PresetKind::Pose,
        PresetKind::Expression,
    ];
    pub fn label(self) -> &'static str {
        match self {
            PresetKind::Hero => "Hero",
            PresetKind::Prop => "Properti",
            PresetKind::Pose => "Pose",
            PresetKind::Expression => "Ekspresi",
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosePreset {
    pub name: String,
    pub pose: Pose,
}
impl PosePreset {
    pub fn new(name: &str, pose: Pose) -> Self {
        PosePreset {
            name: name.to_string(),
            pose,
        }
    }
}
pub fn preset_root() -> PathBuf {
    if let Ok(p) = std::env::var("ANIM_STUDIO_PRESETS") {
        return PathBuf::from(p);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join("presets");
            if p.exists() {
                return p;
            }
        }
    }
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("APPDATA").map(PathBuf::from))
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("anim-studio").join("presets")
}
pub fn kind_dir(kind: PresetKind) -> PathBuf {
    preset_root().join(kind.dir_name())
}
fn ensure_dir(p: &Path) -> Result<(), String> {
    fs::create_dir_all(p).map_err(|e| format!("buat folder {}: {e}", p.display()))
}
pub fn safe_stem(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let t = cleaned.trim_matches('_').to_string();
    if t.is_empty() {
        "preset".into()
    } else {
        t
    }
}
fn write_json<T: Serialize>(kind: PresetKind, name: &str, value: &T) -> Result<PathBuf, String> {
    let dir = kind_dir(kind);
    ensure_dir(&dir)?;
    let path = dir.join(format!("{}.json", safe_stem(name)));
    let body = serde_json::to_string_pretty(value).map_err(|e| format!("serialisasi: {e}"))?;
    fs::write(&path, body).map_err(|e| format!("tulis {}: {e}", path.display()))?;
    Ok(path)
}
fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let body = fs::read_to_string(path).map_err(|e| format!("baca {}: {e}", path.display()))?;
    serde_json::from_str(&body).map_err(|e| format!("parse {}: {e}", path.display()))
}
pub fn list(kind: PresetKind) -> Vec<(String, PathBuf)> {
    let dir = kind_dir(kind);
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out: Vec<(String, PathBuf)> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "json").unwrap_or(false))
        .filter_map(|p| {
            let stem = p.file_stem()?.to_string_lossy().to_string();
            Some((stem, p))
        })
        .collect();
    out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    out
}
pub fn save_hero(name: &str, hero: &Hero) -> Result<PathBuf, String> {
    write_json(PresetKind::Hero, name, hero)
}
pub fn load_hero(path: &Path) -> Result<Hero, String> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > 64 * 1024 * 1024 {
        return Err("Template avatar melebihi 64 MiB".into());
    }
    let hero: Hero = read_json(path)?;
    let mut project = crate::project::Project::default();
    project.heroes = vec![hero.clone()];
    project.validate()?;
    Ok(hero)
}
pub fn save_prop(name: &str, prop: &Prop) -> Result<PathBuf, String> {
    write_json(PresetKind::Prop, name, prop)
}
pub fn load_prop(path: &Path) -> Result<Prop, String> {
    read_json(path)
}
pub fn save_pose(name: &str, pose: Pose) -> Result<PathBuf, String> {
    write_json(PresetKind::Pose, name, &PosePreset::new(name, pose))
}
pub fn load_pose(path: &Path) -> Result<Pose, String> {
    let p: PosePreset = read_json(path)?;
    Ok(p.pose)
}
pub fn save_expression(name: &str, e: &Expression) -> Result<PathBuf, String> {
    write_json(PresetKind::Expression, name, e)
}
pub fn load_expression(path: &Path) -> Result<Expression, String> {
    read_json(path)
}
pub fn save_to<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let body = serde_json::to_string_pretty(value).map_err(|e| format!("serialisasi: {e}"))?;
    fs::write(path, body).map_err(|e| format!("tulis {}: {e}", path.display()))
}
pub fn load_from<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    read_json(path)
}
pub fn delete(path: &Path) -> Result<(), String> {
    fs::remove_file(path).map_err(|e| format!("hapus {}: {e}", path.display()))
}
pub fn seed_defaults() -> Result<usize, String> {
    let mut n = 0;
    if list(PresetKind::Hero).is_empty() {
        let h = Hero::default();
        write_json(PresetKind::Hero, "Mas_Kacamata", &h)?;
        n += 1;
    }
    if list(PresetKind::Pose).is_empty() {
        for (name, pose) in [
            ("Netral", Pose::default()),
            (
                "Menunjuk",
                Pose {
                    arm_front: crate::rig::Limb {
                        upper: -0.6,
                        lower: -0.6,
                    },
                    ..Pose::default()
                },
            ),
            (
                "Bicara",
                Pose {
                    mouth: crate::rig::Mouth {
                        jaw: 0.55,
                        wide: 0.6,
                        round: 0.2,
                        curve: 0.2,
                        teeth: 0.4,
                    },
                    ..Pose::default()
                },
            ),
            (
                "Kaget",
                Pose {
                    brow: 0.75,
                    eye_l: 1.22,
                    eye_r: 1.22,
                    mouth: crate::rig::Mouth {
                        jaw: 0.7,
                        wide: 0.35,
                        round: 0.55,
                        curve: -0.4,
                        teeth: 0.0,
                    },
                    head_tilt: 0.04,
                    ..Pose::default()
                },
            ),
            (
                "Senyum miring",
                Pose {
                    arc: crate::rig::EyeArc::Smirk,
                    brow: 0.10,
                    eye_l: 0.72,
                    eye_r: 0.72,
                    blush: 0.35,
                    mouth: crate::rig::Mouth {
                        jaw: 0.0,
                        wide: 0.7,
                        round: 0.0,
                        curve: 0.75,
                        teeth: 0.0,
                    },
                    head_tilt: -0.04,
                    spine_lean: -0.03,
                    ..Pose::default()
                },
            ),
        ] {
            save_pose(name, pose)?;
            n += 1;
        }
    }
    if list(PresetKind::Expression).is_empty() {
        for e in Expression::defaults() {
            let n2 = safe_stem(&e.name);
            save_expression(&n2, &e)?;
            n += 1;
        }
    }
    if list(PresetKind::Prop).is_empty() {
        let mut p = Prop::default();
        p.name = "Kartu Judul".into();
        save_prop("Kartu_Judul", &p)?;
        n += 1;
    }
    Ok(n)
}
