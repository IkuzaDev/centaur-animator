use anim_studio::skeleton::{Bone, BoneRole, Skeleton, SkeletonPreset};
use eframe::egui;
use egui::RichText;
pub struct Ctx<'a> {
    pub skeleton: &'a mut Skeleton,
    pub selected: &'a mut Option<usize>,
    pub status: &'a mut String,
}
pub fn draw(ui: &mut egui::Ui, c: &mut Ctx) {
    ui.heading("Kerangka tulang");
    let (total, visible) = c.skeleton.stats();
    ui.label(
        RichText::new(format!(
            "{total} tulang · {visible} tampil · klik di kanvas atau pilih di sini"
        ))
        .small(),
    );
    ui.horizontal(|ui| {
        if ui.button("+ tulang").clicked() {
            let parent = c.selected.unwrap_or(0);
            let id = c
                .skeleton
                .add_child(parent, "tulang baru", BoneRole::Helper);
            *c.selected = Some(id);
            *c.status = format!("Tulang ditambah di bawah #{}", parent);
        }
        if ui.button("hapus").clicked() {
            if let Some(id) = *c.selected {
                if id == 0
                    || !matches!(
                        c.skeleton.bones[id].role,
                        BoneRole::Helper | BoneRole::Accessory
                    )
                {
                    *c.status = "ID rig utama tetap; sembunyikan tulang atau ubah ukurannya".into();
                } else {
                    c.skeleton.remove(id);
                    *c.selected = Some(0);
                    *c.status = "Tulang dihapus, anak dipindah ke induk".into();
                }
            }
        }
        if ui.button("reset").clicked() {
            *c.skeleton = Skeleton::default();
            *c.selected = Some(0);
            *c.status = "Kerangka dikembalikan ke standar".into();
        }
    });
    ui.horizontal(|ui| {
        ui.label("preset");
        for p in SkeletonPreset::builtin() {
            if ui.small_button(&p.name).clicked() {
                *c.skeleton = p.skeleton;
                *c.selected = Some(0);
                *c.status = format!("Kerangka: {}", p.name);
            }
        }
    });
    ui.separator();
    ui.label(RichText::new("Daftar tulang").strong());
    let depths: Vec<usize> = (0..c.skeleton.bones.len())
        .map(|i| {
            c.skeleton.bones[i]
                .parent
                .map(|p| depth_of(c.skeleton, p, 0) + 1)
                .unwrap_or(0)
        })
        .collect();
    egui::ScrollArea::vertical()
        .max_height(260.0)
        .show(ui, |ui| {
            for (i, b) in c.skeleton.bones.iter().enumerate() {
                let indent = "  ".repeat(depths.get(i).copied().unwrap_or(0));
                let label = format!("{indent}{} · {}", b.name, b.role.rig_id());
                let selected = *c.selected == Some(i);
                let mut text = RichText::new(label);
                if !b.visible {
                    text = text.weak();
                }
                if selected {
                    text = text.strong().color(egui::Color32::from_rgb(232, 180, 58));
                }
                if ui.selectable_label(selected, text).clicked() {
                    *c.selected = Some(i);
                }
            }
        });
    ui.separator();
    let Some(id) = *c.selected else {
        ui.label(RichText::new("belum ada tulang dipilih").italics());
        return;
    };
    if id >= c.skeleton.bones.len() {
        *c.selected = None;
        return;
    }
    ui.label(RichText::new("Tulang terpilih").strong());
    let bone_count = c.skeleton.bones.len();
    let mut edited: Option<Bone> = None;
    {
        let b = &c.skeleton.bones[id];
        ui.horizontal(|ui| {
            ui.label("nama");
            let mut name = b.name.clone();
            if ui.text_edit_singleline(&mut name).changed() {
                edited = Some(Bone { name, ..b.clone() });
            }
        });
        ui.horizontal(|ui| {
            ui.label("ID rig tetap");
            let mut role = b.role;
            egui::ComboBox::from_id_salt("bone_role")
                .selected_text(role.rig_id())
                .show_ui(ui, |ui| {
                    for r in BoneRole::ALL {
                        let available = matches!(r, BoneRole::Helper | BoneRole::Accessory)
                            || r == b.role
                            || c.skeleton.find(r).is_none();
                        ui.add_enabled_ui(available, |ui| {
                            ui.selectable_value(&mut role, r, r.rig_id());
                        });
                    }
                });
            if role != b.role && matches!(b.role, BoneRole::Helper | BoneRole::Accessory) {
                edited = Some(Bone { role, ..b.clone() });
            }
        });
        ui.label(format!(
            "dunia: ({:.0}, {:.0}) · sudut {:.1}°",
            c.skeleton.world(id).0,
            c.skeleton.world(id).1,
            c.skeleton.world_angle(id).to_degrees()
        ));
    }
    {
        let b = &mut c.skeleton.bones[id];
        ui.add(egui::Slider::new(&mut b.x, -400.0..=400.0).text("x"));
        ui.add(egui::Slider::new(&mut b.y, -900.0..=200.0).text("y"));
        ui.add(egui::Slider::new(&mut b.angle, -3.14..=3.14).text("sudut"));
        ui.add(egui::Slider::new(&mut b.len, 4.0..=260.0).text("panjang"));
        ui.add(egui::Slider::new(&mut b.width, 0.0..=220.0).text("lebar gambar"));
        ui.checkbox(&mut b.visible, "tampil");
        ui.checkbox(&mut b.locked, "kunci (tidak bisa diklik)");
    }
    if let Some(b) = edited {
        c.skeleton.bones[id] = b;
    }
    ui.separator();
    ui.label(RichText::new("induk").strong());
    let cur_parent = c.skeleton.bones[id].parent;
    let mut new_parent = cur_parent;
    egui::ComboBox::from_id_salt("bone_parent")
        .selected_text(
            cur_parent
                .map(|p| {
                    c.skeleton
                        .bones
                        .get(p)
                        .map(|b| b.name.clone())
                        .unwrap_or_else(|| "-".into())
                })
                .unwrap_or_else(|| "tidak ada".into()),
        )
        .show_ui(ui, |ui| {
            if ui
                .selectable_value(&mut new_parent, None, "tidak ada")
                .clicked()
            {}
            for j in 0..bone_count {
                if j == id {
                    continue;
                }
                if is_descendant(c.skeleton, j, id) {
                    continue;
                }
                let nm = format!(
                    "{} · {}",
                    c.skeleton.bones[j].name,
                    c.skeleton.bones[j].role.label()
                );
                ui.selectable_value(&mut new_parent, Some(j), nm);
            }
        });
    if new_parent != cur_parent {
        c.skeleton.bones[id].parent = new_parent;
        *c.status = "Induk tulang diubah".into();
    }
}
fn depth_of(sk: &Skeleton, id: usize, guard: usize) -> usize {
    if guard > 32 {
        return 0;
    }
    match sk.bones.get(id).and_then(|b| b.parent) {
        Some(p) => depth_of(sk, p, guard + 1) + 1,
        None => 0,
    }
}
fn is_descendant(sk: &Skeleton, candidate: usize, root: usize) -> bool {
    let mut cur = Some(candidate);
    let mut guard = 0;
    while let Some(c) = cur {
        if c == root {
            return true;
        }
        cur = sk.bones.get(c).and_then(|b| b.parent);
        guard += 1;
        if guard > 64 {
            break;
        }
    }
    false
}
