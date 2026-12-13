use super::*;
use anim_studio::{
    image_asset::{ImageAsset, Layer},
    skeleton::BoneRole,
};
pub(super) fn pick() -> Result<Option<ImageAsset>, String> {
    rfd::FileDialog::new()
        .add_filter("Gambar", &["png", "jpg", "jpeg", "webp"])
        .pick_file()
        .map(|p| ImageAsset::import(&p))
        .transpose()
}
fn controls(ui: &mut egui::Ui, l: &mut Layer) {
    ui.checkbox(&mut l.visible, "Tampil");
    for (name, value) in [("X", &mut l.x), ("Y", &mut l.y)] {
        ui.horizontal(|ui| {
            ui.label(name);
            if ui.small_button("−").clicked() {
                *value -= 1.0;
            }
            ui.add(egui::DragValue::new(value).speed(0.5));
            if ui.small_button("+").clicked() {
                *value += 1.0;
            }
            if ui.small_button("0").clicked() {
                *value = 0.0;
            }
        });
    }
    ui.add(egui::Slider::new(&mut l.width, 1.0..=4096.0).text("Lebar"));
    ui.add(egui::Slider::new(&mut l.height, 1.0..=4096.0).text("Tinggi"));
    let mut angle = l.rotation.to_degrees();
    if ui
        .add(egui::Slider::new(&mut angle, -180.0..=180.0).text("Rotasi °"))
        .changed()
    {
        l.rotation = angle.to_radians();
    }
    ui.add(egui::Slider::new(&mut l.pivot[0], 0.0..=1.0).text("Pivot X"));
    ui.add(egui::Slider::new(&mut l.pivot[1], 0.0..=1.0).text("Pivot Y"));
    ui.add(egui::Slider::new(&mut l.opacity, 0.0..=1.0).text("Opacity"));
}
impl Studio {
    pub(super) fn images_panel(&mut self, ui: &mut egui::Ui) {
        ui.set_max_width(330.0);
        ui.heading("Background & Gambar");
        let mut changed = false;
        ui_stage::palette_row(
            ui,
            "Warna background",
            &mut self.project.background,
            &mut changed,
        );
        if changed {
            if let Some(scene) = self
                .project
                .script
                .scenes
                .iter_mut()
                .find(|s| self.playhead >= s.t0 && self.playhead < s.t1)
            {
                scene.bg = self.project.background.clone();
            }
        }
        if ui.button("Terapkan warna ke semua scene").clicked() {
            for scene in &mut self.project.script.scenes {
                scene.bg = self.project.background.clone();
            }
        }
        ui.small(
            "Warna scene aktif mengoverride warna proyek. Gambar background berada di atas warna.",
        );
        if ui.button("Import gambar background").clicked() {
            match pick() {
                Ok(Some(image)) => {
                    let mut l = Layer::new(
                        image,
                        self.project.width as f32 / 2.0,
                        self.project.height as f32 / 2.0,
                        self.project.width as f32,
                    );
                    l.height = self.project.height as f32;
                    self.project.background_image = Some(l);
                }
                Err(e) => self.status = e,
                _ => {}
            }
        }
        if ui.button("Lepas gambar background").clicked() {
            self.project.background_image = None;
        }
        if let Some(l) = &mut self.project.background_image {
            ui.collapsing("Atur gambar background", |ui| controls(ui, l));
        }
        if ui.button("Import gambar sebagai properti").clicked() {
            self.import_image_property();
        }
        let mut remove = None;
        egui::ScrollArea::vertical()
            .max_height(340.0)
            .show(ui, |ui| {
                for (i, l) in self.project.images.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.collapsing(format!("{} · {}", i, l.image.name), |ui| {
                            controls(ui, l);
                            if ui.button("Hapus layer").clicked() {
                                remove = Some(i);
                            }
                        });
                    });
                }
            });
        if let Some(i) = remove {
            self.project.images.remove(i);
        }
    }
    pub(super) fn import_image_property(&mut self) {
        match pick() {
            Ok(Some(image)) => {
                let prop = anim_studio::avatar_art::image_prop(image);
                let index = self.project.props.len();
                self.project.props.push(prop);
                let (x, y, _) = placement::find_prop_slot(&self.project);
                self.selected_prop = self.project.prop_placements.len();
                self.project.prop_placements.push(PropPlacement {
                    prop_index: index,
                    x,
                    y,
                    scale: 1.0,
                    rotation: 0.0,
                    visible: true,
                    t_in: 0.0,
                    t_out: self.project.duration,
                });
                self.lib_tab = LibTab::Props;
                self.insp_tab = InspTab::Objek;
                self.dirty_preview = true;
                self.status =
                    "Gambar ditambahkan sebagai properti; bisa ditarik dan dipasang ke rig".into();
            }
            Err(e) => self.status = e,
            _ => {}
        }
    }
    pub(super) fn custom_avatar_panel(&mut self, ui: &mut egui::Ui) {
        use anim_studio::avatar_art as art;
        let Some(hi) = self
            .project
            .hero_placements
            .get(self.selected_placement)
            .map(|p| p.hero_index)
        else {
            return;
        };
        let mut edit = None;
        let mut copy = None;
        let key = egui::Id::unique(("avatar_part_choice", hi));
        let mut selected = ui
            .ctx()
            .data_mut(|d| {
                d.get_temp::<usize>(key)
                    .unwrap_or(art::BODY_PARTS.len() - 1)
            })
            .min(art::BODY_PARTS.len() - 1);
        if let Some(hero) = self.project.heroes.get_mut(hi) {
            ui.label("Nama avatar");
            ui.text_edit_singleline(&mut hero.name);
            ui.strong("1. Pilih bagian tubuh");
            egui::ComboBox::from_id_salt(("body_choice", hi))
                .selected_text(art::BODY_PARTS[selected].label())
                .show_ui(ui, |ui| {
                    for (i, role) in art::BODY_PARTS.iter().enumerate() {
                        ui.selectable_value(&mut selected, i, role.label());
                    }
                });
            let role = art::BODY_PARTS[selected];
            let index = hero.vector_layers.iter().position(|p| p.bone == role);
            ui.small("Rig otomatis. Kiri/kanan mengikuti sisi karakter.");
            ui.strong("2. Ubah bentuk & warna");
            if ui_icons::button(
                ui,
                ui_icons::Icon::Shape,
                if index.is_some() {
                    "Edit bentuk bagian"
                } else {
                    "Buat bagian ini"
                },
                false,
            )
            .clicked()
            {
                edit = Some((role, index));
            }
            if let Some(index) = index {
                let part = &mut hero.vector_layers[index];
                if let Some(shape) = part.art.shapes.first_mut() {
                    let mut changed = false;
                    ui_stage::palette_row(ui, "Warna utama", &mut shape.fill, &mut changed);
                    crate::ui_prop_maker::numeric_slider(
                        ui,
                        "Lebar",
                        &mut shape.w,
                        1.0..=4096.0,
                        100.0,
                    );
                    crate::ui_prop_maker::numeric_slider(
                        ui,
                        "Tinggi",
                        &mut shape.h,
                        1.0..=4096.0,
                        100.0,
                    );
                }
                if art::paired_role(role).is_some()
                    && ui
                        .button("Salin ke sisi lainnya")
                        .on_hover_text("Tidak menimpa pasangan yang sudah ada")
                        .clicked()
                {
                    copy = Some(index);
                }
                ui.collapsing("Posisi lanjutan", |ui| {
                    ui.small(format!("ID rig: {}", part.bone.rig_id()));
                    ui.checkbox(&mut part.visible, "Tampilkan bagian");
                    ui.add(
                        egui::Slider::new(&mut part.offset[0], -1000.0..=1000.0).text("Geser X"),
                    );
                    ui.add(
                        egui::Slider::new(&mut part.offset[1], -1000.0..=1000.0).text("Geser Y"),
                    );
                    ui.add(egui::Slider::new(&mut part.scale, 0.01..=10.0).text("Skala"));
                    let mut angle = part.rotation.to_degrees();
                    if ui
                        .add(egui::Slider::new(&mut angle, -180.0..=180.0).text("Rotasi °"))
                        .changed()
                    {
                        part.rotation = angle.to_radians();
                    }
                    if ui.button("Reset posisi bagian").clicked() {
                        part.offset = [0.0; 2];
                        part.scale = 1.0;
                        part.rotation = 0.0;
                    }
                });
            } else {
                ui.small("Bentuk awal disiapkan sesuai sendi saat bagian dibuat.");
            }
            let done = art::BODY_PARTS
                .iter()
                .filter(|r| hero.vector_layers.iter().any(|p| p.bone == **r))
                .count();
            ui.label(format!(
                "{done}/{} bagian tubuh tersedia",
                art::BODY_PARTS.len()
            ));
            if ui.button("Lengkapi bagian yang belum ada").clicked() {
                self.status = match art::fill_missing_parts(hero) {
                    Ok(n) => format!("{n} bagian baru dibuat; bagian lama tetap"),
                    Err(e) => e,
                };
            }
            ui.collapsing("Semua layer & rig tambahan", |ui| {
                let mut remove = None;
                let mut reorder = None;
                for (i, part) in hero.vector_layers.iter_mut().enumerate() {
                    ui.push_id(("part_layer", i), |ui| {
                        ui.collapsing(format!("{} · {}", part.bone.label(), part.art.name), |ui| {
                            egui::ComboBox::from_id_salt("assign_rig")
                                .selected_text(part.bone.rig_id())
                                .show_ui(ui, |ui| {
                                    for role in BoneRole::ALL {
                                        if hero.skeleton.find(role).is_some() {
                                            ui.selectable_value(
                                                &mut part.bone,
                                                role,
                                                role.rig_id(),
                                            );
                                        }
                                    }
                                });
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Edit").clicked() {
                                    edit = Some((part.bone, Some(i)));
                                }
                                if ui.button("Ke depan").clicked() {
                                    reorder = Some((i, true));
                                }
                                if ui.button("Ke belakang").clicked() {
                                    reorder = Some((i, false));
                                }
                                if ui.button("Hapus").clicked() {
                                    remove = Some(i);
                                }
                            });
                        });
                    });
                }
                if let Some(i) = remove {
                    hero.vector_layers.remove(i);
                } else if let Some((i, forward)) = reorder {
                    let dest = if forward {
                        (i + 1).min(hero.vector_layers.len() - 1)
                    } else {
                        i.saturating_sub(1)
                    };
                    hero.vector_layers.swap(i, dest);
                }
                if ui.button("Tambah bagian tambahan").clicked() {
                    edit = Some((BoneRole::Torso, None));
                }
            });
        }
        ui.ctx().data_mut(|d| d.insert_temp(key, selected));
        if let Some(i) = copy {
            self.status = match art::copy_to_other_side(&mut self.project.heroes[hi], i) {
                Ok(()) => "Bagian pasangan dibuat".into(),
                Err(e) => e,
            };
        }
        if let Some((role, index)) = edit {
            self.prop_maker
                .edit_avatar(hi, role, index, &self.project.heroes[hi]);
        }
    }
}
