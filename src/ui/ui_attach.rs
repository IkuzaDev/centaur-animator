use super::*;
use anim_studio::skeleton::BoneRole;
impl Studio {
    pub(super) fn attachment_panel(&mut self, ui: &mut egui::Ui) {
        let index = self.selected_prop;
        if self.project.prop_placements.get(index).is_none() {
            return;
        }
        ui.separator();
        ui.heading("Pasang ke avatar");
        ui.label("Pilih avatar di scene, lalu titik pemasangan. Auto-fit dapat disesuaikan setelah dipasang.");
        let mut hero = self
            .project
            .attachments
            .get(&index)
            .map(|a| a.hero)
            .unwrap_or(self.selected_placement);
        egui::ComboBox::from_id_salt("attachment_avatar")
            .selected_text(format!("Avatar {}", hero + 1))
            .show_ui(ui, |ui| {
                for (i, pl) in self.project.hero_placements.iter().enumerate() {
                    if let Some(h) = self.project.heroes.get(pl.hero_index) {
                        ui.selectable_value(&mut hero, i, &h.name);
                    }
                }
            });
        ui.horizontal_wrapped(|ui| {
            for (label, role) in [
                ("Tangan kanan", BoneRole::HandR),
                ("Tangan kiri", BoneRole::HandL),
                ("Kepala", BoneRole::Head),
                ("Badan", BoneRole::Torso),
            ] {
                if crate::ui_icons::button(ui, crate::ui_icons::Icon::Link, label, false).clicked()
                {
                    self.status = match self.project.attach_prop(index, hero, role) {
                        Ok(()) => format!("Properti terpasang: {label}"),
                        Err(e) => e,
                    };
                    self.dirty_preview = true;
                }
            }
        });
        let mut refit = None;
        let mut detach = false;
        if let Some(a) = self.project.attachments.get_mut(&index) {
            let mut changed = false;
            changed |= ui
                .add(
                    egui::DragValue::new(&mut a.offset[0])
                        .speed(0.25)
                        .prefix("Offset X "),
                )
                .changed();
            changed |= ui
                .add(
                    egui::DragValue::new(&mut a.offset[1])
                        .speed(0.25)
                        .prefix("Offset Y "),
                )
                .changed();
            changed |= ui
                .add(
                    egui::Slider::new(&mut a.scale, 0.01..=20.0)
                        .logarithmic(true)
                        .text("Ukuran lokal"),
                )
                .changed();
            let mut deg = a.rotation.to_degrees();
            if ui
                .add(egui::DragValue::new(&mut deg).speed(0.5).suffix("°"))
                .changed()
            {
                a.rotation = deg.to_radians();
                changed = true;
            }
            if crate::ui_icons::button(ui, crate::ui_icons::Icon::Fit, "Auto-fit ulang", false)
                .clicked()
            {
                refit = Some((a.hero, a.bone));
            }
            detach = ui.button("Lepas dari avatar").clicked();
            self.dirty_preview |= changed;
        }
        if let Some((hero, bone)) = refit {
            let _ = self.project.attach_prop(index, hero, bone);
            self.dirty_preview = true;
        }
        if detach {
            self.project.detach_prop(index);
            self.dirty_preview = true;
        }
    }
}
