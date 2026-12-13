use anim_studio::keyframe::{self, Interp, Key2};
use anim_studio::rig::Pose;
use eframe::egui;
use egui::{Color32, RichText, Vec2};
pub struct Ctx<'a> {
    pub keys: &'a mut Vec<Key2>,
    pub playhead: &'a mut f32,
    pub playing: &'a mut bool,
    pub fps: f32,
    pub duration: f32,
    pub selected: &'a mut Option<usize>,
    pub status: &'a mut String,
    pub live_pose: &'a Pose,
    pub position: Option<[f32; 2]>,
    pub preset_of: &'a dyn Fn(usize) -> Pose,
    pub expression_names: &'a [String],
    pub skeleton: Option<&'a anim_studio::skeleton::Skeleton>,
    pub dirty: &'a mut bool,
}
pub fn frame_time(i: usize, fps: f32) -> f32 {
    i as f32 / fps.max(1.0)
}
pub fn frame_at(t: f32, fps: f32) -> usize {
    (t * fps.max(1.0)).round().max(0.0) as usize
}
pub fn requantise(keys: &mut [Key2], fps: f32) {
    for (i, k) in keys.iter_mut().enumerate() {
        k.t = frame_time(i, fps);
    }
}
pub fn insert_frame(
    keys: &mut Vec<Key2>,
    index: usize,
    fps: f32,
    live: &Pose,
    preset: &Pose,
    expression: usize,
) -> usize {
    insert_frame_sk(keys, index, fps, live, preset, expression, None)
}
pub fn insert_frame_sk(
    keys: &mut Vec<Key2>,
    index: usize,
    fps: f32,
    live: &Pose,
    preset: &Pose,
    expression: usize,
    skeleton: Option<&anim_studio::skeleton::Skeleton>,
) -> usize {
    let at = index.min(keys.len());
    let mut k = Key2::capture(frame_time(at, fps), expression, preset, live);
    if let Some(sk) = skeleton {
        k.bones.capture(sk);
    }
    k.interp = Interp::Step;
    keys.insert(at, k);
    requantise(keys, fps);
    at
}
pub fn playback_end(keys: &[Key2], fps: f32) -> f32 {
    keys.last().map(|k| k.t + 1.0 / fps.max(1.0)).unwrap_or(0.0)
}
pub fn bounded_head(keys: &[Key2], fps: f32, head: f32, playing: bool) -> f32 {
    let Some(last) = keys.last() else {
        return 0.0;
    };
    if !head.is_finite() || head < 0.0 {
        return 0.0;
    }
    if playing {
        if head >= playback_end(keys, fps) {
            0.0
        } else {
            head
        }
    } else {
        head.min(last.t)
    }
}
pub fn drawing_at(keys: &[Key2], head: f32) -> usize {
    keys.partition_point(|k| k.t <= head + 0.00001)
        .saturating_sub(1)
        .min(keys.len().saturating_sub(1))
}
pub fn draw(ui: &mut egui::Ui, c: &mut Ctx) {
    let fps = c.fps.max(1.0);
    let bounded = bounded_head(c.keys, fps, *c.playhead, *c.playing);
    if bounded != *c.playhead {
        *c.playhead = bounded;
        *c.dirty = true;
    }
    if c.keys.is_empty() {
        *c.playing = false;
    }
    let cur = drawing_at(c.keys, *c.playhead);
    ui.horizontal_wrapped(|ui| {
        let has_pose = true;
        if ui
            .add_enabled(has_pose, egui::Button::new("+ Frame"))
            .on_hover_text("tambah gambar baru setelah frame ini")
            .clicked()
        {
            let at = if c.keys.is_empty() { 0 } else { cur + 1 };
            let preset = (c.preset_of)(0);
            let i = insert_frame_sk(c.keys, at, fps, c.live_pose, &preset, 0, c.skeleton);
            c.keys[i].position = c.position;
            *c.selected = Some(i);
            *c.playhead = frame_time(i, fps);
            *c.dirty = true;
            *c.status = format!("Frame {} ditambah ({} gambar)", i, c.keys.len());
        }
        if ui
            .button("Duplikat")
            .on_hover_text("salin frame ini ke belakangnya")
            .clicked()
        {
            if cur < c.keys.len() {
                let mut k = c.keys[cur].clone();
                let at = cur + 1;
                k.t = frame_time(at, fps);
                c.keys.insert(at, k);
                requantise(c.keys, fps);
                *c.selected = Some(at);
                *c.playhead = frame_time(at, fps);
                *c.dirty = true;
                *c.status = format!("Frame {cur} diduplikat ke {at}");
            }
        }
        if ui
            .button("Hapus")
            .on_hover_text("hapus frame ini")
            .clicked()
        {
            if cur < c.keys.len() && c.keys.len() > 1 {
                c.keys.remove(cur);
                requantise(c.keys, fps);
                let n = c.keys.len();
                *c.selected = Some(cur.min(n - 1));
                *c.playhead = frame_time(cur.min(n - 1), fps);
                *c.dirty = true;
                *c.status = format!("Frame dihapus, sisa {} gambar", n);
            } else if c.keys.len() <= 1 {
                *c.status = "Minimal satu frame harus ada".into();
            }
        }
        if ui
            .button("Rekam pose")
            .on_hover_text("simpan pose, tulang, dan posisi X/Y pada frame ini")
            .clicked()
        {
            if cur < c.keys.len() {
                let expr = c.keys[cur].expression;
                let preset = (c.preset_of)(expr);
                let mut k = Key2::capture(frame_time(cur, fps), expr, &preset, c.live_pose);
                k.position = c.position;
                k.interp = c.keys[cur].interp;
                if let Some(sk) = c.skeleton {
                    k.bones.capture(sk);
                }
                let n = k.locked_count();
                c.keys[cur] = k;
                *c.dirty = true;
                *c.status = format!("Frame {cur} direkam · {n} channel");
            }
        }
        ui.separator();
        if c.keys.is_empty() {
            ui.label(
                RichText::new("belum ada frame — tekan + Frame")
                    .color(Color32::from_rgb(230, 170, 70)),
            );
        }
    });
    if let Some(i) = *c.selected {
        if i < c.keys.len() {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("Frame {i}")).strong());
                ui.label(
                    RichText::new(format!("{} channel", c.keys[i].locked_count()))
                        .small()
                        .weak(),
                );
                ui.separator();
                ui.label("transisi");
                let cur_i = c.keys[i].interp;
                egui::ComboBox::from_id_salt("frame_interp")
                    .selected_text(cur_i.label())
                    .show_ui(ui, |ui| {
                        for it in Interp::ALL {
                            if ui
                                .selectable_value(&mut c.keys[i].interp, it, it.label())
                                .clicked()
                            {
                                *c.status = format!("{}: {}", it.label(), it.hint());
                                *c.dirty = true;
                            }
                        }
                    });
                ui.label(RichText::new(c.keys[i].interp.hint()).small().weak());
                if !c.expression_names.is_empty() {
                    ui.separator();
                    ui.label("ekspresi");
                    let mut e = c.keys[i].expression.min(c.expression_names.len() - 1);
                    egui::ComboBox::from_id_salt("frame_expr")
                        .selected_text(c.expression_names.get(e).cloned().unwrap_or_default())
                        .show_ui(ui, |ui| {
                            for (j, n) in c.expression_names.iter().enumerate() {
                                ui.selectable_value(&mut e, j, n);
                            }
                        });
                    if e != c.keys[i].expression {
                        c.keys[i].expression = e;
                        *c.dirty = true;
                    }
                }
            });
        }
    }
    ui.separator();
    egui::ScrollArea::horizontal()
        .id_salt("frame_strip")
        .show(ui, |ui| {
            let strip_width = (c.keys.len() as f32 * 38.0 + 16.0).max(ui.available_width());
            let (resp, painter) =
                ui.allocate_painter(egui::vec2(strip_width, 74.0), egui::Sense::click_and_drag());
            let rect = resp.rect;
            painter.rect_filled(rect, 4.0, Color32::from_rgb(17, 20, 26));
            const CELL: f32 = 34.0;
            const GAP: f32 = 4.0;
            let per_row = c.keys.len().max(1);
            let mut hit: Option<usize> = None;
            let clip = ui.clip_rect();
            let first = ((clip.left() - rect.left() - 8.0) / (CELL + GAP))
                .floor()
                .max(0.0) as usize;
            let last = (((clip.right() - rect.left()) / (CELL + GAP))
                .ceil()
                .max(0.0) as usize
                + 1)
            .min(c.keys.len());
            for (i, k) in c.keys.iter().enumerate().take(last).skip(first) {
                let col = (i % per_row) as f32;
                let row = (i / per_row) as f32;
                let x = rect.left() + 8.0 + col * (CELL + GAP);
                let y = rect.top() + 6.0 + row * (CELL + GAP);
                if y + CELL > rect.bottom() {
                    continue;
                }
                let cell = egui::Rect::from_min_size(egui::pos2(x, y), Vec2::splat(CELL));
                let sel = *c.selected == Some(i);
                let is_play = i == cur;
                let fill = match k.interp {
                    Interp::Step => Color32::from_rgb(52, 78, 104),
                    Interp::Smooth => Color32::from_rgb(78, 66, 40),
                    Interp::Snap => Color32::from_rgb(94, 62, 44),
                    Interp::Pop => Color32::from_rgb(72, 54, 96),
                };
                painter.rect_filled(cell, 3.0, fill);
                let stroke = if is_play {
                    egui::Stroke::new(2.2, Color32::from_rgb(116, 156, 255))
                } else if sel {
                    egui::Stroke::new(1.8, Color32::from_rgb(155, 187, 255))
                } else {
                    egui::Stroke::new(1.0, Color32::from_rgb(49, 58, 71))
                };
                painter.rect_stroke(cell, 3.0, stroke, egui::StrokeKind::Inside);
                painter.text(
                    cell.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{i}"),
                    egui::FontId::monospace(12.0),
                    Color32::from_rgb(226, 222, 232),
                );
                let n = k.locked_count().min(4);
                for d in 0..n {
                    painter.circle_filled(
                        egui::pos2(cell.left() + 5.0 + d as f32 * 6.0, cell.bottom() - 5.0),
                        1.8,
                        Color32::from_rgb(140, 200, 255),
                    );
                }
                if resp.clicked() || resp.dragged() {
                    if let Some(p) = resp.interact_pointer_pos() {
                        if cell.contains(p) {
                            hit = Some(i);
                        }
                    }
                }
            }
            if c.keys.is_empty() {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "kosong — tambahkan frame pertama",
                    egui::FontId::proportional(12.0),
                    Color32::from_rgb(110, 104, 120),
                );
            }
            if let Some(i) = hit {
                *c.selected = Some(i);
                *c.playhead = c.keys[i].t;
                *c.dirty = true;
                *c.status = format!("Frame {i} dipilih");
            }
            painter.text(
                egui::pos2(rect.right() - 6.0, rect.top() + 3.0),
                egui::Align2::RIGHT_TOP,
                "warna: biru kaku · kuning halus · oranye hentak · ungu overshoot",
                egui::FontId::proportional(9.0),
                Color32::from_rgb(96, 90, 108),
            );
        });
    let _ = (c.duration, keyframe::key_at);
}
#[cfg(test)]
mod playback_bounds_tests {
    use super::*;
    fn keys(count: usize, fps: f32) -> Vec<Key2> {
        (0..count)
            .map(|i| {
                let mut k =
                    Key2::capture(frame_time(i, fps), 0, &Pose::default(), &Pose::default());
                k.interp = Interp::Step;
                k
            })
            .collect()
    }
    #[test]
    fn regression_390_of_299_audio_does_not_extend_drawings() {
        let k = keys(300, 30.0);
        assert!((playback_end(&k, 30.0) - 10.0).abs() < 0.0001);
        let head = bounded_head(&k, 30.0, 13.0, true);
        assert_eq!(head, 0.0);
        assert_eq!(drawing_at(&k, bounded_head(&k, 30.0, 13.0, false)), 299);
        for i in 0..6000 {
            let h = bounded_head(&k, 30.0, i as f32 / 300.0, true);
            assert!(h < 10.0);
            assert!(drawing_at(&k, h) <= 299);
        }
        assert_eq!(drawing_at(&k, 9.9999), 299);
        assert_eq!(bounded_head(&k, 30.0, 10.0, true), 0.0);
    }
    #[test]
    fn sparse_keys_keep_timing_and_valid_drawing_index() {
        let mut k = keys(2, 30.0);
        k[1].t = 5.0;
        assert!(playback_end(&k, 30.0) > 5.0);
        assert_eq!(drawing_at(&k, 4.0), 0);
        assert_eq!(drawing_at(&k, 5.01), 1);
        assert_eq!(bounded_head(&k, 30.0, 12.0, false), 5.0);
    }
    #[test]
    fn empty_single_and_changed_selection_bounds() {
        let empty = Vec::new();
        assert_eq!(playback_end(&empty, 30.0), 0.0);
        assert_eq!(bounded_head(&empty, 30.0, 13.0, true), 0.0);
        let k = keys(1, 30.0);
        assert_eq!(drawing_at(&k, 0.03), 0);
        assert_eq!(bounded_head(&k, 30.0, 13.0, true), 0.0);
        let short = keys(12, 30.0);
        assert_eq!(bounded_head(&short, 30.0, 8.0, false), short[11].t);
    }
}
