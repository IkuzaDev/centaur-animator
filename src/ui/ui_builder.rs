use anim_studio::parts::{PartDrag, PartLibrary, Slot};
use anim_studio::rig::{HairStyle, Hero};
use eframe::egui;
pub struct Ctx<'a> {
    pub lib: &'a PartLibrary,
    pub hero: &'a mut Hero,
    pub status: &'a mut String,
    pub mirror: &'a mut bool,
}
fn assign(c: &mut Ctx, slot: Slot, id: &str) {
    if c.lib.for_slot(id, slot).is_none() {
        return;
    }
    if *c.mirror {
        c.hero.outfit.set_mirrored(slot, id);
    } else {
        c.hero.outfit.set(slot, id);
    }
    if slot == Slot::Hair {
        c.hero.hair = match id {
            "hair.bob" => HairStyle::Bob,
            "hair.crew" => HairStyle::Crew,
            "hair.none" => HairStyle::None,
            _ => HairStyle::Quiff,
        };
    }
    if slot == Slot::Accessory {
        if id == "acc.glasses" {
            c.hero.glasses = true;
        }
        if id == "acc.none" {
            c.hero.glasses = false;
        }
        c.hero.outfit.accessory_fit = Default::default();
    }
    *c.status = format!("{} diperbarui", slot.label());
}
pub fn draw(ui: &mut egui::Ui, c: &mut Ctx) {
    ui.heading("Pakaian & bagian");
    ui.label("Pilih bagian dari menu. Kartu juga dapat ditarik ke baris bagian yang sesuai.");
    ui.checkbox(c.mirror, "Samakan kiri dan kanan");
    ui.separator();
    for slot in Slot::ALL {
        ui.push_id(slot as u8, |ui| {
            let current = c.hero.outfit.part_id(slot).unwrap_or("").to_string();
            let name = c
                .lib
                .get(&current)
                .map(|part| part.name.as_str())
                .unwrap_or("Belum dipilih");
            let mut selected = current.clone();
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.label(egui::RichText::new(slot.label()).strong());
                let response = egui::ComboBox::from_id_salt("part_choice")
                    .width(ui.available_width().clamp(80.0, 200.0))
                    .selected_text(name)
                    .show_ui(ui, |ui| {
                        for part in c
                            .lib
                            .parts
                            .iter()
                            .filter(|part| c.lib.for_slot(&part.id, slot).is_some())
                        {
                            ui.selectable_value(&mut selected, part.id.clone(), &part.name);
                        }
                    })
                    .response;
                if let Some(payload) = response.dnd_release_payload::<PartDrag>() {
                    selected = payload.part_id.clone();
                }
                let payload = PartDrag {
                    part_id: current.clone(),
                    slot,
                };
                ui.dnd_drag_source(ui.scope_id().with("part_drag"), payload, |ui| {
                    ui.small("Tarik bagian ini");
                });
            });
            if selected != current {
                assign(c, slot, &selected);
            }
        });
    }
}
