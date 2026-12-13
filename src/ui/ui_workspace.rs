use super::*;
use std::path::PathBuf;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn undo_redo_restores_project_and_live_pose() {
        let mut studio = Studio::default();
        let initial = studio.project.to_json();
        studio.workspace.undo.push((initial.clone(), studio.pose));
        studio.project.hero_placements[0].x = 777.0;
        studio.pose.head_tilt = 0.4;
        studio.restore_history(false);
        assert_eq!(studio.project.to_json(), initial);
        assert_eq!(studio.workspace.redo.len(), 1);
        studio.restore_history(true);
        assert_eq!(studio.project.hero_placements[0].x, 777.0);
        assert_eq!(studio.pose.head_tilt, 0.4);
    }
    #[test]
    fn scrubbing_loads_recorded_pose_into_inspector() {
        let mut studio = Studio::default();
        let mut key = Key2::new(0.0, 0);
        key.tilt = Some(0.35);
        key.bones
            .set(anim_studio::skeleton::BoneRole::UpperArmR, 0.8);
        studio.project.anim.insert(0, vec![key]);
        studio.load_timeline_pose();
        assert!((studio.pose.head_tilt - 0.35).abs() < 1e-5);
        assert!(studio.project.heroes[0]
            .skeleton
            .bones
            .iter()
            .any(
                |bone| bone.role == anim_studio::skeleton::BoneRole::UpperArmR
                    && (bone.angle - 0.8).abs() < 1e-5
            ));
    }
}
#[derive(Default)]
pub struct Workspace {
    pub path: Option<PathBuf>,
    pub saved: String,
    pub observed: String,
    pub unsaved: bool,
    pub undo: Vec<(String, Pose)>,
    pub redo: Vec<(String, Pose)>,
    pub confirm_open: bool,
    pub confirm_close: bool,
    pub dragging: bool,
    pub allow_close: bool,
    pub history_restored: bool,
}
impl Studio {
    pub(super) fn save_project(&mut self, save_as: bool) {
        let path = if save_as || self.workspace.path.is_none() {
            rfd::FileDialog::new()
                .set_file_name("project.anim.json")
                .add_filter("Centaur Animator", &["json"])
                .save_file()
        } else {
            self.workspace.path.clone()
        };
        let Some(path) = path else { return };
        match self.project.save(&path) {
            Ok(()) => {
                self.workspace.saved = self.project.to_json();
                self.status = format!("Tersimpan: {}", path.display());
                self.workspace.path = Some(path);
            }
            Err(error) => self.status = format!("Simpan gagal: {error}"),
        }
    }
    fn open_project(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Centaur Animator", &["json"])
            .pick_file()
        else {
            return;
        };
        match Project::load(&path) {
            Ok(project) => {
                self.project = project;
                self.workspace.saved = self.project.to_json();
                self.workspace.path = Some(path);
                self.workspace.history_restored = true;
                self.workspace.undo.clear();
                self.workspace.redo.clear();
                self.selected_placement = 0;
                self.selected_prop = 0;
                self.sel_part = None;
                self.sel_frame = None;
                self.playhead = 0.0;
                self.playing = false;
                self.audio_path = self.project.audio_file.clone();
                self.load_timeline_pose();
                self.dirty_preview = true;
                self.status = "Proyek dimuat".into();
            }
            Err(error) => self.status = format!("Buka gagal: {error}"),
        }
    }
    pub(super) fn restore_history(&mut self, redo: bool) {
        let source = if redo {
            &mut self.workspace.redo
        } else {
            &mut self.workspace.undo
        };
        if let Some((snapshot, pose)) = source.pop() {
            if let Some(project) = Project::from_json(&snapshot) {
                let current = (self.project.to_json(), self.pose);
                if redo {
                    self.workspace.undo.push(current);
                } else {
                    self.workspace.redo.push(current);
                }
                self.workspace.history_restored = true;
                self.project = project;
                self.audio_path = self.project.audio_file.clone();
                self.pose = pose;
                self.sel_part = None;
                self.sel_frame = None;
                self.selected_placement = self
                    .selected_placement
                    .min(self.project.hero_placements.len().saturating_sub(1));
                self.selected_prop = self
                    .selected_prop
                    .min(self.project.prop_placements.len().saturating_sub(1));
                self.playing = false;
                self.dirty_preview = true;
                self.status = if redo { "Redo" } else { "Undo" }.into();
            }
        }
    }
    pub(super) fn workspace_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().button_padding = Vec2::new(8.0, 3.0);
            ui.label(
                egui::RichText::new("◆ Centaur")
                    .size(14.0)
                    .strong()
                    .color(crate::ui_theme::ACCENT),
            );
            ui.label(
                egui::RichText::new("Animator")
                    .size(11.5)
                    .color(crate::ui_theme::TEXT_MUTED),
            );
            ui.separator();
            ui.add_space(6.0);
            if ui
                .button("📂")
                .on_hover_text("Buka proyek (Ctrl+O)")
                .clicked()
            {
                self.workspace.confirm_open = true;
            }
            if ui.button("💾").on_hover_text("Simpan (Ctrl+S)").clicked() {
                self.save_project(false);
            }
            if ui.button("↩").on_hover_text("Undo (Ctrl+Z)").clicked() {
                self.restore_history(false);
            }
            if ui
                .add_enabled(!self.workspace.redo.is_empty(), egui::Button::new("↪"))
                .on_hover_text("Redo (Ctrl+Y)")
                .clicked()
            {
                self.restore_history(true);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().button_padding = Vec2::new(10.0, 3.0);
                if let Some((d, t)) = self.export_progress {
                    ui.add(
                        egui::ProgressBar::new(d as f32 / t.max(1) as f32)
                            .show_percentage()
                            .desired_width(90.0),
                    );
                }
                if let Some(job) = &self.job {
                    if ui_theme::danger(ui, "Batal", true).clicked() {
                        job.cancel();
                        self.status = "Membatalkan…".into();
                    }
                } else if ui_theme::primary(ui, "⬇ Ekspor MP4", true).clicked() {
                    self.do_export();
                }
                ui.menu_button("Tampilan", |ui| {
                    ui.checkbox(&mut self.show_handles, "Bingkai seleksi");
                    ui.checkbox(&mut self.show_bones, "Kerangka tulang");
                    ui.checkbox(&mut self.snap, "Snap ke grid");
                });
                ui.menu_button("Media", |ui| {
                    self.images_panel(ui);
                });
            });
        });
    }
    pub(super) fn status_strip(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().button_padding = Vec2::new(10.0, 4.0);
            if ui
                .button(if self.playing {
                    "⏸ Jeda"
                } else {
                    "▶ Putar"
                })
                .on_hover_text("Putar/Jeda (Spasi)")
                .clicked()
            {
                self.playing = !self.playing;
            }
            if ui.button("⏮").on_hover_text("Ke awal").clicked() {
                self.playhead = 0.0;
                self.dirty_preview = true;
            }
            if ui.button("⏪").on_hover_text("Frame sebelumnya").clicked() {
                self.playhead = (self.playhead - 1.0 / self.project.fps).max(0.0);
                self.dirty_preview = true;
            }
            if ui.button("⏩").on_hover_text("Frame berikutnya").clicked() {
                self.playhead += 1.0 / self.project.fps;
                self.dirty_preview = true;
            }
            ui.label(
                RichText::new(format!(
                    "frame {}/{} · {:.2}s",
                    (self.playhead * self.project.fps).round() as i64,
                    (self.project.duration * self.project.fps).round() as i64,
                    self.playhead
                ))
                .monospace()
                .small()
                .color(ui_theme::TEXT_SECONDARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_sized(
                    [90.0, ui.spacing().interact_size.y],
                    egui::Slider::new(&mut self.preview_scale, 0.15..=1.0).show_value(false),
                )
                .on_hover_text("Kualitas pratinjau");
                ui.label(
                    RichText::new("Pratinjau")
                        .small()
                        .color(ui_theme::TEXT_MUTED),
                );
                if ui_icons::button(ui, ui_icons::Icon::Rotate, "Pose", self.pose_mode)
                    .on_hover_text("Pilih sendi lalu atur pose")
                    .clicked()
                {
                    self.set_pose_mode(true);
                }
                if ui_icons::button(ui, ui_icons::Icon::Move, "Pindah", !self.pose_mode)
                    .on_hover_text("Tarik untuk memindahkan avatar atau properti")
                    .clicked()
                {
                    self.set_pose_mode(false);
                }
            });
        });
    }
    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.label(
                RichText::new(if self.pose_mode {
                    "✋ Mode Pose"
                } else {
                    "➤ Mode Pindah"
                })
                .small()
                .color(ui_theme::ACCENT),
            );
            ui.label(
                RichText::new(&self.status)
                    .small()
                    .color(ui_theme::TEXT_MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some((d, t)) = self.export_progress {
                    ui.add(
                        egui::ProgressBar::new(d as f32 / t.max(1) as f32)
                            .show_percentage()
                            .desired_width(140.0),
                    );
                }
                ui.label(
                    RichText::new(format!(
                        "{}×{} · {:.0} fps · {:.0}s",
                        self.project.width,
                        self.project.height,
                        self.project.fps,
                        self.project.duration
                    ))
                    .small()
                    .monospace()
                    .color(ui_theme::TEXT_MUTED),
                );
            });
        });
    }
    pub(super) fn workspace_dialogs(&mut self, ctx: &egui::Context) {
        if self.workspace.confirm_open {
            if self.project.to_json() == self.workspace.saved {
                self.workspace.confirm_open = false;
                self.open_project();
            } else {
                egui::Window::new("Perubahan belum disimpan")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label("Simpan proyek sebelum membuka proyek lain.");
                        ui.horizontal(|ui| {
                            if ui.button("Simpan").clicked() {
                                self.save_project(false);
                            }
                            if ui.button("Buka tanpa menyimpan").clicked() {
                                self.workspace.confirm_open = false;
                                self.open_project();
                            }
                            if ui.button("Batal").clicked() {
                                self.workspace.confirm_open = false;
                            }
                        });
                    });
            }
        }
        if !self.workspace.allow_close
            && ctx.input(|i| i.viewport().close_requested())
            && (self.project.to_json() != self.workspace.saved || self.job.is_some())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.workspace.confirm_close = true;
        }
        if self.workspace.confirm_close {
            egui::Window::new("Tutup Centaur Animator?")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("Perubahan belum disimpan atau ekspor masih berjalan.");
                    ui.horizontal(|ui| {
                        if ui.button("Simpan").clicked() {
                            self.save_project(false);
                        }
                        if ui.button("Tetap tutup").clicked() {
                            if let Some(job) = &self.job {
                                job.cancel();
                            }
                            self.workspace.confirm_close = false;
                            self.workspace.allow_close = true;
                            self.workspace.saved = self.project.to_json();
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        if ui.button("Batal").clicked() {
                            self.workspace.confirm_close = false;
                        }
                    });
                });
        }
    }
    pub(super) fn load_timeline_pose(&mut self) {
        self.pose = self.pose_for_t(self.selected_placement, self.playhead);
        let pi = self.selected_placement;
        if let Some(pl) = self.project.hero_placements.get(pi) {
            if let Some(hero) = self.project.heroes.get(pl.hero_index) {
                let sampled = self.project.anim.get(&pi).and_then(|keys| {
                    anim_studio::keyframe::sample_skeleton(keys, &hero.skeleton, self.playhead)
                });
                if let Some(skeleton) = sampled {
                    if let Some(hero) = self.project.heroes.get_mut(pl.hero_index) {
                        hero.skeleton = skeleton;
                    }
                }
            }
        }
        self.dirty_preview = true;
    }
}
