use super::*;
impl Studio {
    pub(super) fn library(&mut self, ui: &mut egui::Ui) {
        let tabs: [(&str, LibTab); 3] = [
            ("Hero", LibTab::Heroes),
            ("Properti", LibTab::Props),
            ("Bagian", LibTab::Parts),
        ];
        egui::Frame::new()
            .fill(egui::Color32::from_rgb(22, 25, 30))
            .inner_margin(egui::Margin::symmetric(4, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (label, tab) in tabs {
                        let active = self.lib_tab == tab;
                        let txt = egui::RichText::new(label).size(11.0);
                        let txt = if active {
                            txt.color(egui::Color32::WHITE).strong()
                        } else {
                            txt.color(ui_theme::TEXT_SECONDARY)
                        };
                        let btn = egui::Button::new(txt)
                            .fill(if active {
                                egui::Color32::from_rgb(38, 48, 64)
                            } else {
                                egui::Color32::TRANSPARENT
                            })
                            .stroke(if active {
                                egui::Stroke::new(1.0, ui_theme::ACCENT)
                            } else {
                                egui::Stroke::NONE
                            })
                            .corner_radius(4);
                        if ui.add(btn).on_hover_text(label).clicked() {
                            self.lib_tab = tab;
                        }
                    }
                });
            });
        let (tab_title, count) = match self.lib_tab {
            LibTab::Heroes => ("Hero", Some(self.project.hero_placements.len())),
            LibTab::Props => ("Properti", Some(self.project.prop_placements.len())),
            LibTab::Parts => ("Bagian", None),
        };
        egui::Frame::new()
            .fill(egui::Color32::from_rgb(26, 30, 36))
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tab_title)
                            .size(12.5)
                            .strong()
                            .color(ui_theme::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(n) = count {
                            ui_theme::label_muted(ui, &format!("{} di scene", n));
                        }
                    });
                });
            });
        ui.add_space(4.0);
        match self.lib_tab {
            LibTab::Heroes => self.lib_heroes(ui),
            LibTab::Props => self.lib_props(ui),
            LibTab::Parts => {
                let mut status = std::mem::take(&mut self.status);
                let mut mirror = self.mirror_parts;
                let idx = self.hero_index();
                if idx < self.project.heroes.len() {
                    let hero = &mut self.project.heroes[idx];
                    let mut c = ui_builder::Ctx {
                        lib: &self.part_lib,
                        hero,
                        status: &mut status,
                        mirror: &mut mirror,
                    };
                    ui_builder::draw(ui, &mut c);
                }
                self.mirror_parts = mirror;
                self.status = status;
            }
        }
    }
    fn lib_heroes(&mut self, ui: &mut egui::Ui) {
        ui_theme::section(ui, "lib_preset", "Preset", true, |ui| {
        ui_theme::label_muted(ui, "Klik atau tarik preset ke kanvas");
        ui.add_space(2.0);
        for p in anim_studio::heroes::all() {
            let resp = ui_theme::list_item(ui, p.name, p.blurb, false)
                .interact(egui::Sense::click_and_drag());
            resp.dnd_set_drag_payload(AssetDrop::Hero(p.name.to_string()));
            if resp.clicked() {
                let h = (p.make)();
                let idx = self.project.heroes.len();
                self.project.heroes.push(h);
                let (px, py, free) = placement::find_hero_slot(&self.project);
                self.project.hero_placements.push(HeroPlacement {
                    hero_index: idx,
                    x: px,
                    y: py,
                    scale: 1.16,
                    flip: false,
                    visible: true,
                });
                if !free {
                    self.status = format!("{} ditaruh, tapi scene penuh — geser manual", p.name);
                }
                self.selected_placement = self.project.hero_placements.len() - 1;
                self.dirty_preview = true;
                self.status = format!("{} ditaruh di scene", p.name);
            }
        }
        });
        ui_theme::section(ui, "lib_scene", "Di Scene", true, |ui| {
        let n = self.project.hero_placements.len();
        let mut remove: Option<usize> = None;
        for i in 0..n {
            let name = self
                .project
                .heroes
                .get(self.project.hero_placements[i].hero_index)
                .map(|h| h.name.clone())
                .unwrap_or_default();
            ui.horizontal(|ui| {
                let sel = self.selected_placement == i;
                if ui_theme::list_item(ui, &name, "", sel).clicked() {
                    self.selected_placement = i;
                    self.sel_part = None;
                    self.sel_frame = None;
                    self.load_timeline_pose();
                    self.dirty_preview = true;
                }
                if ui
                    .small_button("×")
                    .on_hover_text("hapus dari scene")
                    .clicked()
                {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            self.project.remove_hero_placement(i);
            self.sel_part = None;
            self.sel_frame = None;
            self.selected_placement = self
                .selected_placement
                .min(self.project.hero_placements.len().saturating_sub(1));
            self.dirty_preview = true;
        }
        if ui.button("+ Hero kosong").clicked() {
            let idx = self.project.heroes.len();
            self.project.heroes.push(Hero {
                name: format!("Hero {}", idx + 1),
                ..anim_studio::heroes::blank()
            });
            let (px, py, _) = placement::find_hero_slot(&self.project);
            self.project.hero_placements.push(HeroPlacement {
                hero_index: idx,
                x: px,
                y: py,
                scale: 1.16,
                flip: false,
                visible: true,
            });
            self.selected_placement = self.project.hero_placements.len() - 1;
            self.dirty_preview = true;
        }
        });
    }
    fn lib_props(&mut self, ui: &mut egui::Ui) {
        ui_theme::section(ui, "libp_pustaka", "Pustaka Properti", true, |ui| {
        if ui
            .button("+ Paket properti Mas Kacamata")
            .on_hover_text("Tambahkan properti film yang belum ada ke pustaka proyek ini")
            .clicked()
        {
            let mut added = 0;
            for prop in anim_studio::props::builtin() {
                if !self
                    .project
                    .props
                    .iter()
                    .any(|existing| existing.name == prop.name)
                {
                    self.project.props.push(prop);
                    added += 1;
                }
            }
            self.status = format!("{added} properti Mas Kacamata ditambahkan ke pustaka");
        }
        let mut place: Option<usize> = None;
        for (i, p) in self.project.props.iter().enumerate() {
            let resp = ui.add(
                egui::Button::new(RichText::new(format!("{} {}", i + 1, p.name)).size(12.0))
                    .sense(egui::Sense::click_and_drag())
                    .min_size(Vec2::new(ui.available_width().clamp(100.0, 210.0), 24.0)),
            );
            let resp = resp.on_hover_text("Klik atau tarik ke kanvas");
            resp.dnd_set_drag_payload(AssetDrop::Prop(i));
            if resp.clicked() {
                place = Some(i);
            }
        }
        if let Some(i) = place {
            let idx = self.project.prop_placements.len();
            self.project.prop_placements.push(PropPlacement {
                prop_index: i,
                x: {
                    let (px, _, _) = placement::find_prop_slot(&self.project);
                    px
                },
                y: {
                    let (_, py, _) = placement::find_prop_slot(&self.project);
                    py
                },
                scale: 1.0,
                rotation: 0.0,
                visible: true,
                t_in: 0.0,
                t_out: self.project.duration,
            });
            self.selected_prop = idx;
            self.dirty_preview = true;
            self.status = format!("Properti {} ditaruh", i + 1);
        }
        ui.separator();
        if ui_icons::button(ui, ui_icons::Icon::Shape, "Properti Maker", false).clicked() {
            self.prop_maker.edit(anim_studio::prop_maker::blank());
        }
        if ui.button("Import gambar sebagai properti").clicked() {
            self.import_image_property();
        }
        egui::ComboBox::from_id_salt("edit_prop_asset")
            .selected_text("Edit salinan dari pustaka")
            .show_ui(ui, |ui| {
                for prop in &self.project.props {
                    if ui.selectable_label(false, &prop.name).clicked() {
                        self.prop_maker.edit(prop.clone());
                    }
                }
            });
        });
        ui_theme::section(ui, "libp_scene", "Di Scene", true, |ui| {
        let n = self.project.prop_placements.len();
        let mut remove: Option<usize> = None;
        for i in 0..n {
            let name = self
                .project
                .props
                .get(self.project.prop_placements[i].prop_index)
                .map(|p| p.name.clone())
                .unwrap_or_default();
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(self.selected_prop == i, RichText::new(name).size(12.0))
                    .clicked()
                {
                    self.selected_prop = i;
                }
                if ui.small_button("×").clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            self.project.remove_prop_placement(i);
            self.selected_prop = 0;
            self.dirty_preview = true;
        }
        });
    }
}
