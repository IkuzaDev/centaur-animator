use super::*;
impl Studio {
    pub(super) fn inspector(&mut self, ui: &mut egui::Ui) {
        let tabs: [(&str, InspTab); 7] = [
            ("Avatar", InspTab::Avatar),
            ("Posisi", InspTab::Objek),
            ("Rig", InspTab::Rig),
            ("Rig Lanjutan", InspTab::Tulang),
            ("Naskah", InspTab::Naskah),
            ("Asisten AI", InspTab::Ai),
            ("Preset", InspTab::Preset),
        ];
        egui::Frame::new()
            .fill(egui::Color32::from_rgb(22, 25, 30))
            .inner_margin(egui::Margin::symmetric(4, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (label, tab) in tabs {
                        let active = self.insp_tab == tab;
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
                        let resp = ui.add(btn).on_hover_text(label);
                        if resp.clicked() {
                            self.insp_tab = tab;
                        }
                    }
                });
            });
        let tab_title = match self.insp_tab {
            InspTab::Avatar => "Avatar",
            InspTab::Objek => "Posisi",
            InspTab::Rig => "Rig",
            InspTab::Tulang => "Rig Lanjutan",
            InspTab::Naskah => "Naskah",
            InspTab::Ai => "Asisten AI",
            InspTab::Preset => "Preset",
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
                        let name = self
                            .project
                            .heroes
                            .get(
                                self.project
                                    .hero_placements
                                    .get(self.selected_placement)
                                    .map(|p| p.hero_index)
                                    .unwrap_or(usize::MAX),
                            )
                            .map(|h| h.name.clone());
                        if let Some(n) = name {
                            ui_theme::label_muted(ui, &n);
                        }
                    });
                });
            });
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .id_salt("inspector_content")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(2.0);
                match self.insp_tab {
                    InspTab::Avatar => self.avatar_panel(ui),
                    InspTab::Objek => self.insp_object(ui),
                    InspTab::Rig => self.ui_rig(ui),
                    InspTab::Tulang => self.ui_bones_panel(ui),
                    InspTab::Naskah => self.ui_script(ui),
                    InspTab::Ai => self.ai_panel(ui),
                    InspTab::Preset => {
                        let mut c = ui_preset::Ctx {
                            project: &mut self.project,
                            pose: &mut self.pose,
                            kind: &mut self.preset_kind,
                            name: &mut self.preset_name,
                            selected_placement: self.selected_placement,
                            selected_prop: self.selected_prop,
                            status: &mut self.status,
                        };
                        ui_preset::draw(ui, &mut c);
                    }
                }
            });
    }
    fn insp_object(&mut self, ui: &mut egui::Ui) {
        ui_theme::section(ui, "pos_transform", "Transform Hero", true, |ui| {
            let pi = self.selected_placement;
            if pi < self.project.hero_placements.len() {
                let mut changed = false;
                {
                    let current =
                        anim_studio::anim::placement_at(&self.project, pi, self.playhead).unwrap();
                    let mut xy = [current.x, current.y];
                    let mut moved = false;
                    ui.horizontal(|ui| {
                        ui.label("x");
                        moved |= ui
                            .add(egui::DragValue::new(&mut xy[0]).speed(2.0))
                            .changed();
                        ui.label("y");
                        moved |= ui
                            .add(egui::DragValue::new(&mut xy[1]).speed(2.0))
                            .changed();
                    });
                    if moved {
                        let _ = anim_studio::anim::set_position_at(
                            &mut self.project,
                            pi,
                            self.playhead,
                            xy,
                        );
                        self.playing = false;
                        changed = true;
                    }
                    ui_theme::label_muted(
                        ui,
                        "X/Y disimpan pada frame aktif. + Frame untuk pose berikutnya.",
                    );
                    let pl = &mut self.project.hero_placements[pi];
                    ui.horizontal(|ui| {
                        ui.label("skala");
                        changed |= ui
                            .add(egui::Slider::new(&mut pl.scale, 0.2..=4.0))
                            .changed();
                        changed |= ui.checkbox(&mut pl.flip, "flip").changed();
                        changed |= ui.checkbox(&mut pl.visible, "tampil").changed();
                    });
                }
                if changed {
                    self.dirty_preview = true;
                }
            } else {
                ui.label(RichText::new("belum ada hero di scene").weak());
            }
        });
        ui_theme::section(ui, "pos_prop", "Properti Terpilih", false, |ui| {
            let pp = self.selected_prop;
            if pp < self.project.prop_placements.len() {
                let mut changed = false;
                {
                    let p = &mut self.project.prop_placements[pp];
                    ui.horizontal(|ui| {
                        ui.label("x");
                        changed |= ui.add(egui::DragValue::new(&mut p.x).speed(2.0)).changed();
                        ui.label("y");
                        changed |= ui.add(egui::DragValue::new(&mut p.y).speed(2.0)).changed();
                    });
                    ui.horizontal(|ui| {
                        ui.label("skala");
                        changed |= ui.add(egui::Slider::new(&mut p.scale, 0.1..=5.0)).changed();
                        ui.label("putar");
                        let mut deg = p.rotation.to_degrees();
                        if ui
                            .add(egui::DragValue::new(&mut deg).speed(1.0).suffix("°"))
                            .changed()
                        {
                            p.rotation = deg.to_radians();
                            changed = true;
                        }
                    });
                    changed |= ui.checkbox(&mut p.visible, "tampil").changed();
                }
                if changed {
                    self.dirty_preview = true;
                }
            } else {
                ui.label(RichText::new("belum ada properti di scene").weak());
            }
        });
        ui_theme::section(ui, "pos_attach", "Attachment", false, |ui| {
            self.attachment_panel(ui);
        });
        ui_theme::section(ui, "pos_color", "Warna Hero", false, |ui| {
            let mut changed = false;
            if let Some(h) = self.current_hero_mut() {
                let pal = &mut h.palette;
                for (label, val) in [
                    ("baju", &mut pal.shirt),
                    ("baju gelap", &mut pal.shirt_dark),
                    ("celana", &mut pal.pants),
                    ("kulit", &mut pal.skin),
                    ("rambut", &mut pal.hair),
                    ("sepatu", &mut pal.shoe),
                ] {
                    ui_stage::palette_row(ui, label, val, &mut changed);
                }
            }
            if changed {
                self.dirty_preview = true;
            }
        });
    }
    fn ui_script(&mut self, ui: &mut egui::Ui) {
        ui_theme::section(ui, "scr_dub", "Auto Dub (Text-to-Speech)", true, |ui| {
            self.dub_panel(ui);
        });
        ui_theme::section(ui, "scr_sub", "Subtitle", false, |ui| {
            ui_theme::label_muted(ui, "Satu kartu = satu kalimat yang diucapkan host.");
            let cap = &mut self.project.caption;
            self.dirty_preview |= ui
                .checkbox(&mut cap.enabled, "tampilkan subtitle")
                .changed();
            ui.add(egui::Slider::new(&mut cap.px, 22.0..=52.0).text("ukuran"));
            ui.add(egui::Slider::new(&mut cap.max_w, 500.0..=1000.0).text("lebar maks"));
            ui.add(egui::Slider::new(&mut cap.bottom_y, 1400.0..=1860.0).text("garis bawah"));
            ui_stage::palette_row(ui, "teks", &mut cap.text, &mut self.dirty_preview);
        });
        ui_theme::section(ui, "scr_lines", "Baris Naskah", true, |ui| {
            for (i, line) in self.project.script.lines.iter_mut().enumerate() {
                ui.push_id(("line", i), |ui| {
                    egui::CollapsingHeader::new(format!("{}. {}", i + 1, line.id)).show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut line.text)
                                .desired_rows(2)
                                .desired_width(f32::INFINITY),
                        );
                        ui.horizontal(|ui| {
                            ui.label("ucap");
                            ui.add(egui::TextEdit::singleline(&mut line.say).desired_width(140.0));
                        });
                        ui.add(egui::Slider::new(&mut line.dur, 0.0..=30.0).text("durasi"));
                    });
                });
            }
            ui.horizontal(|ui| {
                if ui.button("+ Baris").clicked() {
                    let n = self.project.script.lines.len();
                    self.project.script.lines.push(anim_studio::scene::Line {
                        id: format!("baris{}", n + 1),
                        text: "Baris baru.".into(),
                        say: String::new(),
                        dur: 3.0,
                    });
                    let t0 = self.project.script.duration().max(0.5);
                    let li = self.project.script.lines.len() - 1;
                    self.project.script.scenes.push(anim_studio::scene::Scene {
                        name: format!("adegan{}", n + 1),
                        t0,
                        t1: t0 + 4.2,
                        title: String::new(),
                        tag: String::new(),
                        bg: "#EFE4CB".into(),
                        line: Some(li),
                        placement: 0,
                    });
                    self.dirty_preview = true;
                }
                if ui.button("Ekspor SRT").clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .set_file_name("subtitle.srt")
                        .save_file()
                    {
                        self.status = match std::fs::write(
                            &p,
                            anim_studio::scene::to_srt(&self.project.script),
                        ) {
                            Ok(()) => format!("SRT: {}", p.display()),
                            Err(error) => format!("SRT gagal: {error}"),
                        };
                    }
                }
            });
        });
    }
    fn ui_bones_panel(&mut self, ui: &mut egui::Ui) {
        let idx = self.hero_index();
        if idx >= self.project.heroes.len() {
            ui.label("belum ada hero");
            return;
        }
        let mut status = std::mem::take(&mut self.status);
        let mut sel = self
            .sel_part
            .and_then(|(pi, b)| (pi == self.selected_placement).then_some(b));
        {
            let hero = &mut self.project.heroes[idx];
            let mut c = ui_bones::Ctx {
                skeleton: &mut hero.skeleton,
                selected: &mut sel,
                status: &mut status,
            };
            ui_bones::draw(ui, &mut c);
        }
        self.sel_part = sel.map(|b| (self.selected_placement, b));
        self.status = status;
        self.dirty_preview = true;
    }
    fn rig_strip(&mut self, ui: &mut egui::Ui) {
        self.pose_controls(ui, true);
    }
    fn ui_rig(&mut self, ui: &mut egui::Ui) {
        ui_theme::section(ui, "rig_pose", "Pose Sendi", true, |ui| {
            self.pose_controls(ui, false)
        });
    }
}
