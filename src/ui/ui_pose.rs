use super::*;
use anim_studio::skeleton::BoneRole;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn record_and_recapture_keep_position_on_selected_frame() {
        let mut studio = Studio::default();
        studio.project.hero_placements[0].x = 210.0;
        studio.record_into(0, 0, 0, None);
        assert_eq!(studio.project.anim[&0][0].position.unwrap()[0], 210.0);
        let k = studio.project.anim[&0][0].clone();
        studio.project.anim.get_mut(&0).unwrap().push(k);
        ui_flipbook::requantise(studio.project.anim.get_mut(&0).unwrap(), studio.project.fps);
        studio.playhead = 1.0 / studio.project.fps;
        anim_studio::anim::set_position_at(
            &mut studio.project,
            0,
            studio.playhead,
            [700.0, 1400.0],
        )
        .unwrap();
        studio.record_into(0, 1, 0, None);
        assert_eq!(studio.project.anim[&0][1].position, Some([700.0, 1400.0]));
        assert_eq!(studio.project.anim[&0][0].position.unwrap()[0], 210.0);
        studio.playhead = 0.0;
        studio.load_timeline_pose();
        assert_eq!(
            anim_studio::anim::placement_at(&studio.project, 0, 0.0)
                .unwrap()
                .x,
            210.0
        );
    }
    #[test]
    fn entering_pose_mode_shows_bones_and_stops_playback() {
        let mut studio = Studio::default();
        studio.playing = true;
        assert!(!studio.show_bones);
        studio.set_pose_mode(true);
        assert!(studio.pose_mode && studio.show_bones);
        assert!(!studio.playing);
        assert!(studio.dirty_preview);
        studio.set_pose_mode(false);
        assert!(!studio.pose_mode && !studio.show_bones);
    }
    #[test]
    fn reselecting_pose_mode_preserves_unrecorded_joint_changes() {
        let mut studio = Studio::default();
        studio.record_into(0, 0, 0, None);
        studio.set_pose_mode(true);
        let head = studio
            .current_hero()
            .unwrap()
            .skeleton
            .find(BoneRole::Head)
            .unwrap();
        studio.current_hero_mut().unwrap().skeleton.bones[head].angle = 0.3;
        studio.set_pose_mode(true);
        assert_eq!(
            studio.current_hero().unwrap().skeleton.bones[head].angle,
            0.3
        );
    }
    #[test]
    fn quick_pose_records_the_skeleton_used_by_the_renderer() {
        let mut studio = Studio::default();
        studio.apply_quick_pose(1);
        studio.record_into(0, 0, 0, None);
        let key = &studio.project.anim[&0][0];
        assert_eq!(key.bones.get(BoneRole::UpperArmR), -1.8);
        let first = anim_studio::worker::render_still(&studio.project, 0.0, 270, 480);
        studio.apply_quick_pose(0);
        studio.record_into(0, 0, 0, None);
        let rest = anim_studio::worker::render_still(&studio.project, 0.0, 270, 480);
        assert_ne!(first.px, rest.px);
    }
}
impl Studio {
    pub(super) fn pose_controls(&mut self, ui: &mut egui::Ui, compact: bool) {
        if self
            .project
            .hero_placements
            .get(self.selected_placement)
            .is_none()
        {
            ui.label("Pilih avatar untuk mengatur pose.");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if crate::ui_icons::button(
                ui,
                crate::ui_icons::Icon::Move,
                "Geser / IK",
                self.joint_move,
            )
            .clicked()
            {
                self.joint_move = true;
            }
            if crate::ui_icons::button(ui, crate::ui_icons::Icon::Rotate, "Putar", !self.joint_move)
                .clicked()
            {
                self.joint_move = false;
            }
        });
        ui.label("Geser: tarik pergelangan tangan/kaki ke tujuan. Putar: tarik kiri/kanan; Shift untuk presisi.");
        if let Some((pi, bi)) = self.sel_part {
            if let Some(pl) = self.project.hero_placements.get(pi) {
                let hi = pl.hero_index;
                if let Some(hero) = self.project.heroes.get_mut(hi) {
                    if let Some(bone) = hero.skeleton.bones.get_mut(bi) {
                        ui.label(RichText::new(format!("Sendi: {}", bone.role.label())).strong());
                        let mut degrees = bone.angle.to_degrees();
                        if ui
                            .add(egui::DragValue::new(&mut degrees).speed(0.25).suffix("°"))
                            .changed()
                        {
                            bone.angle = degrees.to_radians();
                            self.dirty_preview = true;
                            self.playing = false;
                        }
                    }
                }
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Pose cepat").strong());
            for (label, preset) in [("Istirahat", 0), ("Menyapa", 1), ("Menunjuk", 2)] {
                if ui.button(label).clicked() {
                    self.apply_quick_pose(preset);
                }
            }
        });
        if ui.button("Rekam pose ke frame").clicked() {
            let pi = self.selected_placement;
            let index = ui_flipbook::frame_at(self.playhead, self.project.fps);
            let expression = self
                .project
                .anim
                .get(&pi)
                .and_then(|keys| keys.get(index))
                .map(|key| key.expression)
                .unwrap_or(0);
            self.record_into(pi, index, expression, None);
        }
        let mut changed = false;
        if let Some(hero) = self.current_hero_mut() {
            let channels = [
                ("Bahu kanan", BoneRole::UpperArmR, -2.2, 2.2),
                ("Siku kanan", BoneRole::LowerArmR, -2.6, 0.6),
                ("Bahu kiri", BoneRole::UpperArmL, -2.2, 2.2),
                ("Siku kiri", BoneRole::LowerArmL, -2.6, 0.6),
                ("Badan", BoneRole::Torso, -0.45, 0.45),
                ("Kepala", BoneRole::Head, -0.6, 0.6),
                ("Paha kanan", BoneRole::ThighR, -1.5, 1.5),
                ("Lutut kanan", BoneRole::ShinR, -0.05, 1.7),
                ("Paha kiri", BoneRole::ThighL, -1.5, 1.5),
                ("Lutut kiri", BoneRole::ShinL, -0.05, 1.7),
            ];
            if compact {
                ui.horizontal(|ui| {
                    for (label, role, min, max) in channels {
                        if let Some(index) = hero.skeleton.find(role) {
                            changed |=
                                col(ui, label, &mut hero.skeleton.bones[index].angle, min..=max);
                        }
                    }
                });
            } else {
                ui.label("Sudut sendi dalam derajat. Anak sendi mengikuti induknya.");
                for (label, role, min, max) in channels {
                    if let Some(index) = hero.skeleton.find(role) {
                        let angle = &mut hero.skeleton.bones[index].angle;
                        let mut degrees = angle.to_degrees();
                        if ui
                            .add(
                                egui::Slider::new(
                                    &mut degrees,
                                    min.to_degrees()..=max.to_degrees(),
                                )
                                .text(label)
                                .suffix("°"),
                            )
                            .changed()
                        {
                            *angle = degrees.to_radians();
                            changed = true;
                        }
                    }
                }
            }
        }
        if !compact {
            ui.separator();
            ui.label(RichText::new("Ekspresi wajah").strong());
            changed |= ui
                .add(egui::Slider::new(&mut self.pose.head_turn, -1.0..=1.0).text("Arah wajah"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut self.pose.brow, -1.0..=1.5).text("Alis"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut self.pose.mouth.curve, -1.0..=1.0).text("Senyum"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut self.pose.mouth.jaw, 0.0..=1.0).text("Buka mulut"))
                .changed();
            let eye_changed = ui
                .add(egui::Slider::new(&mut self.pose.eye_l, 0.4..=1.6).text("Ukuran mata"))
                .changed();
            if eye_changed {
                self.pose.eye_r = self.pose.eye_l;
                changed = true;
            }
            changed |= ui
                .add(egui::Slider::new(&mut self.pose.blush, 0.0..=1.0).text("Rona pipi"))
                .changed();
        }
        if changed {
            self.playing = false;
            self.dirty_preview = true;
        }
        ui.label(
            RichText::new("Tekan Rekam pose pada timeline untuk menyimpan perubahan ke frame.")
                .small()
                .weak(),
        );
    }
    fn apply_quick_pose(&mut self, preset: usize) {
        if let Some(hero) = self.current_hero_mut() {
            let rest = anim_studio::skeleton::Skeleton::default();
            for bone in &mut hero.skeleton.bones {
                bone.angle = rest.bone(bone.role).map(|bone| bone.angle).unwrap_or(0.0);
            }
            let angles: &[(BoneRole, f32)] = match preset {
                1 => &[(BoneRole::UpperArmR, -1.8), (BoneRole::LowerArmR, -1.0)],
                2 => &[(BoneRole::UpperArmR, -1.25), (BoneRole::LowerArmR, -0.1)],
                _ => &[],
            };
            for &(role, angle) in angles {
                if let Some(index) = hero.skeleton.find(role) {
                    hero.skeleton.bones[index].angle = angle;
                }
            }
        }
        self.pose.head_tilt = 0.0;
        self.playing = false;
        self.dirty_preview = true;
        self.status = "Pose diterapkan; tekan Rekam pose untuk menyimpan ke frame.".into();
    }
}
