use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use std::path::Path;
use crate::ui_theme;
const LABEL_W: f32 = 84.0;
const ROW_H: f32 = 34.0;
const RULER_H: f32 = 18.0;
const CLIP_MUSIK: Color32 = Color32::from_rgb(46, 140, 96);
const CLIP_MUSIK_HI: Color32 = Color32::from_rgb(78, 190, 134);
const CLIP_DUB: Color32 = Color32::from_rgb(168, 112, 40);
const CLIP_DUB_HI: Color32 = Color32::from_rgb(214, 152, 72);
const PLAYHEAD: Color32 = Color32::from_rgb(255, 80, 80);
#[derive(Clone, Copy, PartialEq)]
pub enum TrackFocus {
    Dub,
    Music(usize),
}
pub struct Ctx<'a> {
    pub project: &'a mut anim_studio::project::Project,
    pub playhead: &'a mut f32,
    pub selected_music: &'a mut Option<usize>,
    pub dirty: &'a mut bool,
    pub popup: Option<TrackFocus>,
}
pub fn draw(ui: &mut egui::Ui, c: &mut Ctx) -> bool {
    let mut changed = false;
    let dur = c.project.script.duration().max(c.project.duration).max(1.0);
    let playhead = *c.playhead;
    let track_w = (ui.available_width() - LABEL_W - 12.0).max(200.0);
    let pps = track_w / dur;
    let (ruler_rect, ruler_resp) = ui.allocate_exact_size(
        Vec2::new(LABEL_W + track_w, RULER_H),
        Sense::click_and_drag(),
    );
    {
        let painter = ui.painter_at(ruler_rect);
        painter.rect_filled(ruler_rect, 2.0, Color32::from_rgb(22, 25, 30));
        let mut t = 0.0f32;
        while t <= dur {
            let x = ruler_rect.left() + LABEL_W + t * pps;
            let major = (t as i64) % 30 == 0;
            painter.line_segment(
                [
                    Pos2::new(x, ruler_rect.bottom() - if major { 7.0 } else { 4.0 }),
                    Pos2::new(x, ruler_rect.bottom()),
                ],
                Stroke::new(
                    1.0,
                    if major {
                        Color32::from_rgb(80, 88, 100)
                    } else {
                        Color32::from_rgb(55, 60, 70)
                    },
                ),
            );
            if major {
                painter.text(
                    Pos2::new(x + 3.0, ruler_rect.top() + 1.0),
                    egui::Align2::LEFT_TOP,
                    format!("{}s", t as i64),
                    egui::FontId::proportional(9.5),
                    Color32::from_rgb(120, 130, 148),
                );
            }
            t += 10.0;
        }
        let px = ruler_rect.left() + LABEL_W + playhead * pps;
        painter.line_segment(
            [
                Pos2::new(px, ruler_rect.top()),
                Pos2::new(px, ruler_rect.bottom()),
            ],
            Stroke::new(1.5, PLAYHEAD),
        );
        painter.circle_filled(Pos2::new(px, ruler_rect.top() + 2.0), 3.0, PLAYHEAD);
    }
    if ruler_resp.dragged() || ruler_resp.clicked() {
        if let Some(p) = ruler_resp.interact_pointer_pos() {
            let nt = ((p.x - ruler_rect.left() - LABEL_W) / pps).clamp(0.0, dur);
            if (playhead - nt).abs() > 0.001 {
                *c.playhead = nt;
                *c.dirty = true;
                changed = true;
            }
        }
    }
    {
        let scenes = c.project.script.scenes.clone();
        let env = c.project.envelope.clone();
        changed |= track_row(
            ui,
            "Dub/Voice",
            CLIP_DUB,
            playhead,
            pps,
            |ui, rect, painter| {
            let label_r = Rect::from_min_max(
                Pos2::new(rect.left(), rect.top()),
                Pos2::new(rect.left() + LABEL_W, rect.bottom()),
            );
            if ui.allocate_rect(label_r, Sense::click()).clicked() {
                c.popup = Some(TrackFocus::Dub);
            }
            for sc in &scenes {
                    let x0 = rect.left() + LABEL_W + sc.t0 * pps;
                    let x1 = rect.left() + LABEL_W + sc.t1.max(sc.t0 + 0.4) * pps;
                    let clip = Rect::from_min_max(
                        Pos2::new(x0.max(rect.left() + LABEL_W), rect.top() + 3.0),
                        Pos2::new(x1.min(rect.right()), rect.bottom() - 3.0),
                    );
                    if clip.width() < 4.0 {
                        continue;
                    }
                    painter.rect_filled(clip, 4.0, CLIP_DUB);
                    if !env.jaw.is_empty() {
                        let fps = env.fps.max(1.0);
                        let n = ((clip.width() / 3.0) as usize).clamp(4, 120);
                        for k in 0..n {
                            let ts = sc.t0 + (k as f32 / n as f32) * (sc.t1 - sc.t0).max(0.1);
                            let idx = ((ts * fps) as usize).min(env.jaw.len() - 1);
                            let h = (env.jaw[idx] * (clip.height() - 8.0)).max(1.5);
                            let cx = clip.left() + (k as f32 + 0.5) * (clip.width() / n as f32);
                            painter.line_segment(
                                [
                                    Pos2::new(cx, clip.center().y - h * 0.5),
                                    Pos2::new(cx, clip.center().y + h * 0.5),
                                ],
                                Stroke::new(1.6, CLIP_DUB_HI),
                            );
                        }
                    }
                    painter.text(
                        Pos2::new(clip.left() + 5.0, clip.top() + 2.0),
                        egui::Align2::LEFT_TOP,
                        sc.name.clone(),
                        egui::FontId::proportional(9.5),
                        Color32::from_rgb(255, 236, 210),
                    );
                    let r = ui.allocate_rect(clip, Sense::click());
                    if r.clicked() && (playhead - sc.t0).abs() > 0.001 {
                        *c.playhead = sc.t0;
                        *c.dirty = true;
                        changed = true;
                    }
                }
            },
        );
        ui.horizontal(|ui| {
            ui.add_space(LABEL_W);
            ui.label(egui::RichText::new("Vol dub").size(10.0).color(CLIP_DUB_HI));
            let mut v = c.project.voice_volume;
            if ui
                .add_sized(
                    [110.0, 14.0],
                    egui::Slider::new(&mut v, 0.0..=1.0).show_value(false),
                )
                .changed()
            {
                c.project.voice_volume = v;
                *c.dirty = true;
                changed |= true;
            }
            ui.label(
                egui::RichText::new(format!("{:.0}%", c.project.voice_volume * 100.0))
                    .size(9.5)
                    .monospace()
                    .color(ui_theme::TEXT_MUTED),
            );
        });
    }
    let mut remove: Option<usize> = None;
    for ti in 0..c.project.audio_tracks.len() {
        let sel = *c.selected_music == Some(ti);
        let row_changed = track_row(
            ui,
            &format!("Musik {}", ti + 1),
            CLIP_MUSIK,
            playhead,
            pps,
            |ui, rect, painter| {
                let tr = &c.project.audio_tracks[ti];
                let _ = painter;
                let len = if tr.duration > 0.0 {
                    tr.duration
                } else {
                    (dur - tr.start_time).max(1.0)
                };
                let x0 = rect.left() + LABEL_W + tr.start_time * pps;
                let x1 = rect.left() + LABEL_W + (tr.start_time + len).min(dur) * pps;
                let clip = Rect::from_min_max(
                    Pos2::new(x0.max(rect.left() + LABEL_W), rect.top() + 3.0),
                    Pos2::new(x1.max(x0 + 12.0).min(rect.right()), rect.bottom() - 3.0),
                );
                if clip.width() >= 4.0 {
                    painter.rect_filled(clip, 4.0, if sel { CLIP_MUSIK_HI } else { CLIP_MUSIK });
                    painter.rect_filled(
                        Rect::from_min_max(clip.min, Pos2::new(clip.min.x + 3.0, clip.max.y)),
                        4.0,
                        Color32::from_rgba_unmultiplied(255, 255, 255, 60),
                    );
                    painter.text(
                        Pos2::new(clip.left() + 6.0, clip.top() + 2.0),
                        egui::Align2::LEFT_TOP,
                        if tr.muted {
                            format!("🔇 {}", tr.name)
                        } else {
                            tr.name.clone()
                        },
                        egui::FontId::proportional(9.5),
                        Color32::from_rgb(232, 255, 242),
                    );
                }
                let label_r = Rect::from_min_max(
                    Pos2::new(rect.left(), rect.top()),
                    Pos2::new(rect.left() + LABEL_W, rect.bottom()),
                );
                if ui.allocate_rect(label_r, Sense::click()).clicked() {
                    c.popup = Some(TrackFocus::Music(ti));
                }
                let r = ui.allocate_rect(clip, Sense::click_and_drag());
                if r.clicked() {
                    *c.selected_music = Some(ti);
                }
                if r.dragged() {
                    if let Some(p) = r.interact_pointer_pos() {
                        let nt = ((p.x - rect.left() - LABEL_W) / pps - len * 0.5).clamp(0.0, dur);
                        if (c.project.audio_tracks[ti].start_time - nt).abs() > 0.01 {
                            c.project.audio_tracks[ti].start_time = nt;
                            *c.dirty = true;
                            changed = true;
                        }
                    }
                }
                let _ = sel;
                let _ = painter;
            },
        );
        changed |= row_changed;
        if let Some(rm) = remove {
            c.project.audio_tracks.remove(rm);
            *c.selected_music = None;
            *c.dirty = true;
            changed = true;
            break;
        }
    }
    ui.horizontal(|ui| {
        ui.add_space(LABEL_W);
        ui.label(
            egui::RichText::new("Vol musik")
                .size(10.0)
                .color(CLIP_MUSIK_HI),
        );
        let mut v = c.project.music_volume;
        if ui
            .add_sized(
                [110.0, 14.0],
                egui::Slider::new(&mut v, 0.0..=1.0).show_value(false),
            )
            .changed()
        {
            c.project.music_volume = v;
            *c.dirty = true;
            changed |= true;
        }
        ui.label(
            egui::RichText::new(format!("{:.0}%", c.project.music_volume * 100.0))
                .size(9.5)
                .monospace()
                .color(ui_theme::TEXT_MUTED),
        );
    });
    if let Some(si) = *c.selected_music {
        ui.horizontal(|ui| {
            if let Some(tr) = c.project.audio_tracks.get_mut(si) {
                ui_theme::label_muted(ui, &format!("Trek: {}", tr.name));
                ui.add(egui::Slider::new(&mut tr.volume, 0.0..=1.0).text("Vol"));
                if ui
                    .selectable_label(tr.muted, egui::RichText::new("🔇 Bisu").size(11.0))
                    .clicked()
                {
                    tr.muted = !tr.muted;
                }
                if ui.button("✕ Hapus trek").clicked() {
                    c.project.audio_tracks.remove(si);
                    *c.selected_music = None;
                    *c.dirty = true;
                    changed = true;
                }
            }
        });
    }
    ui.horizontal(|ui| {
        if ui_theme::ghost(ui, "+ Impor musik", true).clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Audio", &["wav", "mp3", "ogg", "flac", "aac", "m4a"])
                .pick_file()
            {
                let name = Path::new(&path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Audio")
                    .to_string();
                c.project
                    .audio_tracks
                    .push(anim_studio::project::AudioTrack {
                        name,
                        path: Some(path.to_string_lossy().into()),
                        ..Default::default()
                    });
                changed = true;
            }
        }
        if ui_theme::ghost(ui, "+ Trek", true)
            .on_hover_text("Tambah baris trek musik kosong")
            .clicked()
        {
            let n = c.project.audio_tracks.len();
            c.project
                .audio_tracks
                .push(anim_studio::project::AudioTrack {
                    name: format!("Trek {}", n + 1),
                    ..Default::default()
                });
            *c.selected_music = Some(n);
            changed = true;
        }
        ui_theme::label_muted(
            ui,
            "Klik label trek untuk buka mixer · geser clip musik untuk memindahkan",
        );
    });
    if let Some(focus) = c.popup {
        match focus {
            TrackFocus::Dub => mixer_popup(
                ui.ctx(),
                "mixer_dub",
                "Dub / Voice",
                &mut c.project.voice_volume,
                &mut c.project.voice_stabilize,
                None,
                &mut changed,
                &mut c.popup,
            ),
            TrackFocus::Music(ti) => {
                if let Some(tr) = c.project.audio_tracks.get_mut(ti) {
                    let name = tr.name.clone();
                    let muted = tr.muted;
                    let solo = tr.solo;
                    let mut vol = tr.volume;
                    let mut stab = tr.stabilize;
                    let mut close = false;
                    egui::Window::new(format!("Mixer — {}", name))
                        .id(egui::Id::new("mixer_music"))
                        .collapsible(false)
                        .resizable(false)
                        .default_width(240.0)
                        .show(ui.ctx(), |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("VOLUME")
                                        .size(10.0)
                                        .color(CLIP_MUSIK_HI),
                                );
                                ui.add(
                                    egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false),
                                );
                                ui.label(
                                    egui::RichText::new(format!("{:.0}%", vol * 100.0))
                                        .size(10.0)
                                        .monospace(),
                                );
                            });
                            let (mr, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 8.0),
                                Sense::hover(),
                            );
                            let painter = ui.painter_at(mr);
                            painter.rect_filled(mr, 2.0, Color32::from_rgb(20, 23, 28));
                            let lim = if stab { 0.9 } else { 1.0 };
                            let w = mr.width() * (vol.min(lim) / lim.max(0.001));
                            painter.rect_filled(
                                Rect::from_min_max(
                                    mr.min,
                                    Pos2::new(mr.left() + w, mr.bottom()),
                                ),
                                2.0,
                                if vol > lim { WARNING } else { CLIP_MUSIK_HI },
                            );
                            ui.checkbox(&mut stab, "Stabilizer (batasi puncak 90%)");
                            ui.horizontal(|ui| {
                                if ui.selectable_label(muted, "🔇 Bisu").clicked() {
                                    tr.muted = !tr.muted;
                                }
                                if ui.selectable_label(solo, "🎧 Solo").clicked() {
                                    tr.solo = !tr.solo;
                                }
                                if ui.button("Tutup").clicked() {
                                    close = true;
                                }
                            });
                        });
                    tr.volume = vol;
                    tr.stabilize = stab;
                    if close {
                        c.popup = None;
                    }
                    changed = true;
                } else {
                    c.popup = None;
                }
            }
        }
    }
    changed
}
const WARNING: Color32 = Color32::from_rgb(255, 185, 50);
#[allow(clippy::too_many_arguments)]
fn mixer_popup(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    volume: &mut f32,
    stabilize: &mut bool,
    _extra: Option<()>,
    changed: &mut bool,
    popup: &mut Option<TrackFocus>,
) {
    let mut close = false;
    egui::Window::new(format!("Mixer — {}", title))
        .id(egui::Id::new(id))
        .collapsible(false)
        .resizable(false)
        .default_width(240.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("VOLUME").size(10.0).color(CLIP_DUB_HI));
                ui.add(egui::Slider::new(volume, 0.0..=1.0).show_value(false));
                ui.label(
                    egui::RichText::new(format!("{:.0}%", *volume * 100.0))
                        .size(10.0)
                        .monospace(),
                );
            });
            let (mr, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::hover());
            let painter = ui.painter_at(mr);
            painter.rect_filled(mr, 2.0, Color32::from_rgb(20, 23, 28));
            let lim = if *stabilize { 0.9 } else { 1.0 };
            let w = mr.width() * (volume.min(lim) / lim.max(0.001));
            painter.rect_filled(
                Rect::from_min_max(mr.min, Pos2::new(mr.left() + w, mr.bottom())),
                2.0,
                if *volume > lim { WARNING } else { CLIP_DUB_HI },
            );
            ui.checkbox(stabilize, "Stabilizer (batasi puncak 90%)");
            if ui.button("Tutup").clicked() {
                close = true;
            }
        });
    *changed = true;
    if close {
        *popup = None;
    }
}
fn track_row(
    ui: &mut egui::Ui,
    label: &str,
    base: Color32,
    playhead: f32,
    pps: f32,
    body: impl FnOnce(&mut egui::Ui, Rect, &egui::Painter),
) -> bool {
    let width = (ui.available_width() - 12.0).max(200.0);
    let (rect, _resp) = ui.allocate_exact_size(Vec2::new(width, ROW_H), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, Color32::from_rgb(24, 27, 32));
    painter.line_segment(
        [
            Pos2::new(rect.left(), rect.bottom()),
            Pos2::new(rect.right(), rect.bottom()),
        ],
        Stroke::new(1.0, Color32::from_rgb(40, 44, 52)),
    );
    painter.rect_filled(
        Rect::from_min_max(rect.min, Pos2::new(rect.left() + LABEL_W, rect.max.y)),
        3.0,
        Color32::from_rgb(28, 31, 37),
    );
    painter.text(
        Pos2::new(rect.left() + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(10.5),
        base,
    );
    body(ui, rect, &painter);
    let px = rect.left() + LABEL_W + playhead * pps;
    if px >= rect.left() + LABEL_W && px <= rect.right() {
        painter.line_segment(
            [Pos2::new(px, rect.top()), Pos2::new(px, rect.bottom())],
            Stroke::new(1.5, PLAYHEAD),
        );
    }
    false
}
