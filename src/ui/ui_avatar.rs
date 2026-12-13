use super::*;
use anim_studio::rig::{EyeArc, HairStyle};
use anim_studio::skeleton::BoneRole;
#[cfg(test)]
mod guided_tests {
    use super::*;
    #[test]
    fn avatar_panel_navigation_preserves_manual_art() {
        for width in [300.0, 420.0] {
            let mut studio = Studio::default();
            studio.project.heroes[0].custom_art = true;
            anim_studio::avatar_art::fill_missing_parts(&mut studio.project.heroes[0]).unwrap();
            let before = studio.project.to_json();
            let ctx = egui::Context::default();
            let mut raw = egui::RawInput::default();
            raw.screen_rect = Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width, 720.0),
            ));
            let mut output = ctx.run_ui(raw, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| studio.avatar_panel(ui));
            });
            assert!(!output.shapes.is_empty());
            assert_eq!(before, studio.project.to_json());
            output.textures_delta.clear();
        }
    }
}
impl Studio {
    fn create_avatar(&mut self, female: bool) {
        let hero = if female {
            anim_studio::heroes::mbak_kacamata()
        } else {
            anim_studio::heroes::mas_kacamata()
        };
        let index = self.project.heroes.len();
        self.project.heroes.push(hero);
        let (x, y, _) = anim_studio::placement::find_hero_slot(&self.project);
        self.project
            .hero_placements
            .push(anim_studio::project::HeroPlacement {
                hero_index: index,
                x,
                y,
                scale: 1.16,
                flip: false,
                visible: true,
            });
        self.selected_placement = self.project.hero_placements.len() - 1;
        self.sel_part = None;
        self.sel_frame = None;
        self.pose = Pose::default();
        self.playing = false;
        self.dirty_preview = true;
    }
    pub(super) fn avatar_panel(&mut self, ui: &mut egui::Ui) {
        crate::ui_theme::section(ui, "av_start", "Mulai", true, |ui| {
            ui_theme::label_muted(
                ui,
                "1. Pilih awal  →  2. Bentuk & warna  →  3. Simpan template",
            );
            let guided =
                ui_icons::button(ui, ui_icons::Icon::Avatar, "Mulai dari bentuk dasar", false)
                    .on_hover_text(
                        "Buat tubuh dari bentuk yang dapat diedit; rig terpasang otomatis",
                    )
                    .clicked();
            let blank = ui.small_button("Mulai dari kanvas kosong").clicked();
            if guided || blank {
                self.create_avatar(false);
                if let Some(hero) = self.current_hero_mut() {
                    hero.name = "Avatar sendiri".into();
                    hero.custom_art = true;
                    hero.image_layers.clear();
                    hero.vector_layers.clear();
                    for bone in &mut hero.skeleton.bones {
                        bone.name = bone.role.rig_id().into();
                    }
                }
                if guided {
                    if let Some(hero) = self.current_hero_mut() {
                        match anim_studio::avatar_art::fill_missing_parts(hero) {
                            Ok(_) => {}
                            Err(e) => self.status = e,
                        }
                    }
                }
                self.show_bones = false;
                self.pose_mode = false;
                self.insp_tab = InspTab::Avatar;
            }
            ui.collapsing("Gunakan preset Mas / Mbak", |ui| {
                ui.horizontal_wrapped(|ui| {
                    if crate::ui_icons::button(ui, crate::ui_icons::Icon::Avatar, "Buat Mas", false)
                        .clicked()
                    {
                        self.create_avatar(false);
                    }
                    if crate::ui_icons::button(
                        ui,
                        crate::ui_icons::Icon::Avatar,
                        "Buat Mbak",
                        false,
                    )
                    .clicked()
                    {
                        self.create_avatar(true);
                    }
                });
            });
            if crate::ui_icons::button(
                ui,
                crate::ui_icons::Icon::Save,
                "Simpan template avatar",
                false,
            )
            .clicked()
            {
                if let Some(hero) = self.current_hero() {
                    self.status = match anim_studio::preset::save_hero(&hero.name, hero) {
                        Ok(path) => format!("Template tersimpan: {}", path.display()),
                        Err(e) => e,
                    };
                }
            }
        });
        if self
            .project
            .hero_placements
            .get(self.selected_placement)
            .is_none()
        {
            ui.label("Pilih avatar di daftar adegan terlebih dahulu.");
            return;
        }
        ui_theme::section(ui, "av_preview", "Pratinjau", true, |ui| {
            ui_theme::label_muted(ui, "Ubah karakter tanpa mengganti frame animasi.");
        });
        if let Some(hero) = self.current_hero().cloned() {
            let signature = serde_json::to_string(&hero).unwrap_or_default();
            if signature != self.avatar_signature || self.avatar_preview.is_none() {
                let mut canvas = anim_studio::export::Canvas::new(240, 300, [36, 40, 50]);
                let mut portrait = hero.clone();
                let rest = anim_studio::skeleton::Skeleton::default();
                for bone in &mut portrait.skeleton.bones {
                    bone.angle = rest.bone(bone.role).map(|b| b.angle).unwrap_or(0.0);
                }
                let mut pose = Pose::default();
                pose.mouth.curve = 0.25;
                anim_studio::render::draw_hero_rigged(
                    &mut canvas,
                    &portrait,
                    &pose,
                    120.0,
                    282.0,
                    0.40,
                    false,
                    &self.part_lib,
                );
                let image = egui::ColorImage::from_rgba_unmultiplied([240, 300], &canvas.px);
                if let Some(texture) = &mut self.avatar_preview {
                    texture.set(image, egui::TextureOptions::LINEAR);
                } else {
                    self.avatar_preview = Some(ui.ctx().load_texture(
                        "avatar_portrait",
                        image,
                        egui::TextureOptions::LINEAR,
                    ));
                }
                self.avatar_signature = signature;
            }
        }
        if let Some(texture) = &self.avatar_preview {
            ui.vertical_centered(|ui| {
                ui.image((texture.id(), egui::vec2(192.0, 240.0)));
            });
        }
        ui.separator();
        if self.current_hero().is_some_and(|h| h.custom_art) {
            self.custom_avatar_panel(ui);
            ui.collapsing("Rig lanjutan", |ui| {
                ui.small("ID rig sudah dipasang otomatis. Ubah sendi hanya bila perlu.");
                if ui.button("Tampilkan sendi di kanvas").clicked() {
                    self.show_bones = true;
                    self.pose_mode = true;
                    self.playing = false;
                }
                if ui.button("Buka pengaturan kerangka").clicked() {
                    self.insp_tab = InspTab::Tulang;
                }
            });
            ui.small("Selesai membentuk? Simpan template avatar di atas. Untuk animasi: Tambah frame → Pose → Rekam pose.");
            return;
        }
        let mut changed = false;
        if let Some(hero) = self.current_hero_mut() {
            ui.label("Nama avatar");
            changed |= ui.text_edit_singleline(&mut hero.name).changed();
            ui.add_space(6.0);
            if ui.checkbox(&mut hero.glasses, "Pakai kacamata").changed() {
                if matches!(
                    hero.outfit.part_id(anim_studio::parts::Slot::Accessory),
                    Some("acc.none" | "acc.glasses") | None
                ) {
                    hero.outfit.set(
                        anim_studio::parts::Slot::Accessory,
                        if hero.glasses {
                            "acc.glasses"
                        } else {
                            "acc.none"
                        },
                    );
                }
                changed = true;
            }
            egui::ComboBox::from_id_salt("avatar_hair")
                .selected_text(hero.hair.label())
                .show_ui(ui, |ui| {
                    for hair in HairStyle::ALL {
                        if ui
                            .selectable_value(&mut hero.hair, hair, hair.label())
                            .changed()
                        {
                            let id = match hair {
                                HairStyle::Quiff => "hair.quiff",
                                HairStyle::Bob => "hair.bob",
                                HairStyle::Crew => "hair.crew",
                                HairStyle::None => "hair.none",
                            };
                            hero.outfit.set(anim_studio::parts::Slot::Hair, id);
                            changed = true;
                        }
                    }
                });
            if let Some(id) = hero.skeleton.find(BoneRole::Head) {
                changed |= ui
                    .add(
                        egui::Slider::new(&mut hero.skeleton.bones[id].width, 90.0..=180.0)
                            .text("Ukuran kepala"),
                    )
                    .changed();
            }
            changed |= ui
                .add(
                    egui::Slider::new(&mut hero.proportions.head_ry_ratio, 0.75..=1.15)
                        .text("Bentuk wajah"),
                )
                .changed();
            ui.add_space(6.0);
            egui::CollapsingHeader::new("Warna pakaian & wajah")
                .default_open(true)
                .show(ui, |ui| {
                    for (label, color) in [
                        ("Kulit", &mut hero.palette.skin),
                        ("Rambut", &mut hero.palette.hair),
                        ("Baju", &mut hero.palette.shirt),
                        ("Bayangan baju", &mut hero.palette.shirt_dark),
                        ("Celana", &mut hero.palette.pants),
                        ("Sepatu", &mut hero.palette.shoe),
                        ("Bingkai kacamata", &mut hero.palette.frame),
                    ] {
                        ui_stage::palette_row(ui, label, color, &mut changed);
                    }
                });
        }
        egui::CollapsingHeader::new("Pakaian dan aksesori").show(ui, |ui| {
            let hi = self.project.hero_placements[self.selected_placement].hero_index;
            let mut c = ui_builder::Ctx {
                lib: &self.part_lib,
                hero: &mut self.project.heroes[hi],
                status: &mut self.status,
                mirror: &mut self.mirror_parts,
            };
            ui_builder::draw(ui, &mut c);
        });
        if let Some(hero) = self.current_hero_mut() {
            egui::CollapsingHeader::new("Fit aksesori").show(ui, |ui| {
                let fit = &mut hero.outfit.accessory_fit;
                changed |= ui
                    .add(egui::Slider::new(&mut fit.scale, 0.5..=1.6).text("Ukuran"))
                    .changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut fit.offset[0])
                            .speed(0.25)
                            .prefix("X "),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut fit.offset[1])
                            .speed(0.25)
                            .prefix("Y "),
                    )
                    .changed();
                let mut deg = fit.rotation.to_degrees();
                if ui
                    .add(egui::DragValue::new(&mut deg).speed(0.5).suffix("°"))
                    .changed()
                {
                    fit.rotation = deg.to_radians();
                    changed = true;
                }
                if crate::ui_icons::button(ui, crate::ui_icons::Icon::Fit, "Fit ke kepala", false)
                    .clicked()
                {
                    *fit = Default::default();
                    changed = true;
                }
            });
        }
        ui_theme::section(ui, "av_express", "Ekspresi Cepat", true, |ui| {
            let expressions = self
                .current_hero()
                .map(|hero| hero.expressions.clone())
                .unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                for expression in expressions {
                    if ui.button(&expression.name).clicked() {
                        let face = Pose::from_expression(&expression);
                        self.pose.brow = face.brow;
                        self.pose.eye_l = face.eye_l;
                        self.pose.eye_r = face.eye_r;
                        self.pose.arc = face.arc;
                        self.pose.blush = face.blush;
                        self.pose.mouth.curve = face.mouth.curve;
                        self.pose.mouth.jaw = 0.0;
                        self.pose.head_tilt = face.head_tilt;
                        changed = true;
                    }
                }
            });
            ui.add(egui::Slider::new(&mut self.pose.mouth.curve, -1.0..=1.0).text("Senyum"))
                .changed()
                .then(|| changed = true);
            egui::ComboBox::from_id_salt("avatar_eyes")
                .selected_text(self.pose.arc.label())
                .show_ui(ui, |ui| {
                    for arc in EyeArc::ALL {
                        changed |= ui
                            .selectable_value(&mut self.pose.arc, arc, arc.label())
                            .changed();
                    }
                });
            ui_theme::label_muted(
                ui,
                "Ekspresi adalah pose kerja. Simpan ke frame melalui Rekam pose.",
            );
        });
        self.dirty_preview |= changed;
    }
}
