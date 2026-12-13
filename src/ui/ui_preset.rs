use anim_studio::preset::{self, PresetKind};
use anim_studio::project::Project;
use anim_studio::rig::{Expression, Hero, Pose, Prop};
use eframe::egui;
use egui::RichText;
pub struct Ctx<'a> {
    pub project: &'a mut Project,
    pub pose: &'a mut Pose,
    pub kind: &'a mut PresetKind,
    pub name: &'a mut String,
    pub selected_placement: usize,
    pub selected_prop: usize,
    pub status: &'a mut String,
}
fn current_hero_index(project: &Project, placement: usize) -> usize {
    let n = project.hero_placements.len();
    if n == 0 {
        return 0;
    }
    let p = &project.hero_placements[placement.min(n - 1)];
    p.hero_index.min(project.heroes.len().saturating_sub(1))
}
pub fn draw(ui: &mut egui::Ui, c: &mut Ctx) {
    ui.heading("Preset");
    ui.label(
        RichText::new(
            "Semua preset tersimpan sebagai JSON. Bisa disalin antar mesin dan dibagikan.",
        )
        .small(),
    );
    ui.label(
        RichText::new(format!("Folder: {}", preset::preset_root().display()))
            .small()
            .monospace(),
    );
    egui::ComboBox::from_label("jenis")
        .selected_text(c.kind.label())
        .show_ui(ui, |ui| {
            for k in PresetKind::ALL {
                ui.selectable_value(c.kind, k, k.label());
            }
        });
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("nama");
        ui.add(egui::TextEdit::singleline(c.name).desired_width(160.0));
        if ui.button("Simpan").clicked() {
            let name = c.name.clone();
            let res = match *c.kind {
                PresetKind::Hero => {
                    let hi = current_hero_index(c.project, c.selected_placement);
                    let hero: Hero = c.project.heroes[hi].clone();
                    preset::save_hero(&name, &hero)
                }
                PresetKind::Prop => {
                    let pi = c.selected_prop.min(c.project.props.len().saturating_sub(1));
                    let prop: Prop = c.project.props[pi].clone();
                    preset::save_prop(&name, &prop)
                }
                PresetKind::Pose => preset::save_pose(&name, *c.pose),
                PresetKind::Expression => {
                    let hi = current_hero_index(c.project, c.selected_placement);
                    match c.project.heroes[hi].expressions.first() {
                        Some(e) => {
                            let e: Expression = e.clone();
                            preset::save_expression(&name, &e)
                        }
                        None => Err("hero ini belum punya ekspresi".into()),
                    }
                }
            };
            *c.status = match res {
                Ok(p) => format!("Preset disimpan: {}", p.display()),
                Err(e) => format!("Gagal simpan: {e}"),
            };
        }
    });
    ui.separator();
    ui.label(RichText::new("Tersimpan").strong());
    let items = preset::list(*c.kind);
    if items.is_empty() {
        ui.label(RichText::new("belum ada — simpan satu di atas").italics());
    }
    let mut to_delete: Option<std::path::PathBuf> = None;
    egui::ScrollArea::vertical()
        .max_height(200.0)
        .show(ui, |ui| {
            for (name, path) in &items {
                ui.horizontal(|ui| {
                    if ui.button(name).clicked() {
                        *c.status = apply(c, path, *c.kind);
                    }
                    if ui.small_button("x").clicked() {
                        to_delete = Some(path.clone());
                    }
                });
            }
        });
    if let Some(p) = to_delete {
        *c.status = match preset::delete(&p) {
            Ok(_) => format!("Dihapus: {}", p.display()),
            Err(e) => e,
        };
    }
    ui.separator();
    ui.label(RichText::new("Berkas bebas").strong());
    ui.horizontal(|ui| {
        if ui.button("Ekspor...").clicked() {
            *c.status = export(c);
        }
        if ui.button("Impor...").clicked() {
            *c.status = import(c);
        }
    });
    ui.separator();
    if ui.button("Buat preset bawaan").clicked() {
        *c.status = match preset::seed_defaults() {
            Ok(n) => format!(
                "{n} preset bawaan dibuat di {}",
                preset::preset_root().display()
            ),
            Err(e) => format!("gagal: {e}"),
        };
    }
}
fn apply(c: &mut Ctx, path: &std::path::Path, kind: PresetKind) -> String {
    match kind {
        PresetKind::Hero => match preset::load_hero(path) {
            Ok(hero) => {
                let nm = hero.name.clone();
                c.project.heroes.push(hero);
                c.project
                    .hero_placements
                    .push(anim_studio::project::HeroPlacement {
                        hero_index: c.project.heroes.len() - 1,
                        x: 740.0,
                        y: 1580.0,
                        scale: 1.0,
                        flip: true,
                        visible: true,
                    });
                let i = c.project.hero_placements.len() - 1;
                c.project.tracks.push(anim_studio::project::Track {
                    placement: i,
                    keys: vec![anim_studio::project::Key::new(0.0, 0)],
                });
                format!("Hero dimuat & ditempatkan: {nm}")
            }
            Err(e) => e,
        },
        PresetKind::Prop => match preset::load_prop(path) {
            Ok(prop) => {
                let nm = prop.name.clone();
                c.project.props.push(prop);
                format!("Properti dimuat: {nm}")
            }
            Err(e) => e,
        },
        PresetKind::Pose => match preset::load_pose(path) {
            Ok(pose) => {
                *c.pose = pose;
                "Pose diterapkan ke rig".into()
            }
            Err(e) => e,
        },
        PresetKind::Expression => match preset::load_expression(path) {
            Ok(e) => {
                let hi = current_hero_index(c.project, c.selected_placement);
                let nm = e.name.clone();
                c.project.heroes[hi].expressions.push(e);
                format!("Ekspresi ditambahkan: {nm}")
            }
            Err(e) => e,
        },
    }
}
fn export(c: &mut Ctx) -> String {
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(format!("{}-preset.json", c.kind.dir_name()))
        .add_filter("JSON", &["json"])
        .save_file()
    else {
        return "Ekspor dibatalkan.".into();
    };
    let res: Result<(), String> = match *c.kind {
        PresetKind::Hero => {
            let hi = current_hero_index(c.project, c.selected_placement);
            preset::save_to(&path, &c.project.heroes[hi])
        }
        PresetKind::Prop => {
            let pi = c.selected_prop.min(c.project.props.len().saturating_sub(1));
            preset::save_to(&path, &c.project.props[pi])
        }
        PresetKind::Pose => preset::save_to(&path, &preset::PosePreset::new("pose", *c.pose)),
        PresetKind::Expression => {
            let hi = current_hero_index(c.project, c.selected_placement);
            match c.project.heroes[hi].expressions.first() {
                Some(e) => preset::save_to(&path, e),
                None => Err("tidak ada ekspresi".into()),
            }
        }
    };
    match res {
        Ok(_) => format!("Diekspor: {}", path.display()),
        Err(e) => e,
    }
}
fn import(c: &mut Ctx) -> String {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    else {
        return "Impor dibatalkan.".into();
    };
    apply(c, &path, *c.kind)
}
