use eframe::egui::{self, RichText, Slider};
use egui::{Color32, Stroke, Ui};
use std::path::Path;
pub struct AudioTrackUI {
    pub focus_index: Option<usize>,
}
impl Default for AudioTrackUI {
    fn default() -> Self {
        AudioTrackUI { focus_index: None }
    }
}
pub fn audio_panel(
    ui: &mut Ui,
    project: &mut anim_studio::project::Project,
    tracks_ui: &mut AudioTrackUI,
    playhead: f32,
    on_change: &mut bool,
) -> bool {
    let mut changed = false;
    let mut delete_requested: Option<usize> = None;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("MUSIK")
                    .strong()
                    .size(12.5)
                    .color(super::ui_theme::TEXT),
            );
            ui.label(
                RichText::new(format!("{} trek", project.audio_tracks.len()))
                    .small()
                    .color(super::ui_theme::MUTED),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if super::ui_theme::ghost_stroke(ui, "+ Impor", true)
                .on_hover_text("Impor musik dari file (wav/mp3/ogg/flac/aac/m4a)")
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Audio", &["wav", "mp3", "ogg", "flac", "aac", "m4a"])
                    .pick_file()
                {
                    let name = Path::new(&path)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Audio")
                        .to_string();
                    project.audio_tracks.push(anim_studio::project::AudioTrack {
                        name,
                        path: Some(path.to_string_lossy().into()),
                        r#loop: true,
                        ..Default::default()
                    });
                    *on_change = true;
                    changed = true;
                }
            }
        });
    });
    ui.horizontal(|ui| {
        if super::ui_theme::ghost(ui, "+ Trek kosong", true).clicked() {
            project
                .audio_tracks
                .push(anim_studio::project::AudioTrack::default());
            *on_change = true;
            changed = true;
        }
        if project.audio_tracks.len() > 1
            && super::ui_theme::ghost(ui, "Hapus semua", true).clicked()
        {
            project.audio_tracks.clear();
            *on_change = true;
            changed = true;
        }
    });
    ui.separator();
    if project.audio_tracks.is_empty() {
        ui.add_space(8.0);
        ui.label(
            RichText::new("Belum ada musik. Klik \"+ Impor\" untuk menambahkan.")
                .small()
                .color(super::ui_theme::TEXT_MUTED),
        );
        ui.add_space(8.0);
    } else {
        for (i, track) in project.audio_tracks.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                let is_focused = tracks_ui.focus_index == Some(i);
                let header_bg = if is_focused {
                    super::ui_theme::PANEL_ACTIVE
                } else {
                    super::ui_theme::PANEL_BG
                };
                egui::Frame::group(ui.style())
                    .fill(header_bg)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let expanded = tracks_ui.focus_index == Some(i);
                            if super::ui_theme::icon_only(
                                ui,
                                if expanded { "▼" } else { "▶" },
                                if expanded { "Sembunyikan" } else { "Perbesar" },
                                true,
                                true,
                            )
                            .clicked()
                            {
                                tracks_ui.focus_index = if expanded { None } else { Some(i) };
                                changed = true;
                            }
                            ui.add_space(4.0);
                            let _ = ui.add(
                                egui::TextEdit::singleline(&mut track.name).desired_width(120.0),
                            );
                            ui.add_space(4.0);
                            ui.separator();
                            ui.add_space(4.0);
                            let mute_color = if track.muted {
                                super::ui_theme::ERROR
                            } else {
                                super::ui_theme::TEXT_SECONDARY
                            };
                            let solo_color = if track.solo {
                                super::ui_theme::WARNING
                            } else {
                                super::ui_theme::TEXT_SECONDARY
                            };
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new("M").strong().color(mute_color),
                                        )
                                        .fill(if track.muted {
                                            Color32::from_rgb(60, 40, 40)
                                        } else {
                                            Color32::TRANSPARENT
                                        })
                                        .stroke(Stroke::new(1.0, mute_color))
                                        .corner_radius(4)
                                        .min_size(egui::vec2(28.0, 24.0)),
                                    )
                                    .clicked()
                                {
                                    track.muted = !track.muted;
                                    *on_change = true;
                                    changed = true;
                                }
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new("S").strong().color(solo_color),
                                        )
                                        .fill(if track.solo {
                                            Color32::from_rgb(60, 50, 30)
                                        } else {
                                            Color32::TRANSPARENT
                                        })
                                        .stroke(Stroke::new(1.0, solo_color))
                                        .corner_radius(4)
                                        .min_size(egui::vec2(28.0, 24.0)),
                                    )
                                    .clicked()
                                {
                                    track.solo = !track.solo;
                                    *on_change = true;
                                    changed = true;
                                }
                            });
                        });
                        if tracks_ui.focus_index == Some(i) {
                            ui.add_space(4.0);
                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "Durasi: {:.1}s · Mulai: {:.1}s",
                                        track.duration.max(0.0),
                                        track.start_time
                                    ))
                                    .small()
                                    .color(super::ui_theme::TEXT_MUTED),
                                );
                                ui.add_space(8.0);
                                if let Some(ref path) = track.path {
                                    ui.label(RichText::new(format!("📁 {}", path)).small());
                                } else {
                                    ui.label(
                                        RichText::new("(belum ada file)")
                                            .small()
                                            .color(super::ui_theme::TEXT_MUTED),
                                    );
                                }
                            });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Volume")
                                        .small()
                                        .strong()
                                        .color(super::ui_theme::TEXT_SECONDARY),
                                );
                                ui.add_space(8.0);
                                if ui
                                    .add(Slider::new(&mut track.volume, 0.0..=1.0).text(""))
                                    .changed()
                                {
                                    *on_change = true;
                                    changed = true;
                                }
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!("{:.0}%", track.volume * 100.0))
                                        .small()
                                        .monospace()
                                        .color(super::ui_theme::TEXT_SECONDARY),
                                );
                            });
                            ui.add_space(4.0);
                            ui.separator();
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Stereo")
                                        .small()
                                        .strong()
                                        .color(super::ui_theme::TEXT_SECONDARY),
                                );
                                ui.add_space(8.0);
                                if ui
                                    .add(Slider::new(&mut track.pan, -1.0..=1.0).text("L ↔ R"))
                                    .changed()
                                {
                                    *on_change = true;
                                    changed = true;
                                }
                            });
                            ui.add_space(4.0);
                            ui.separator();
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Mulai di")
                                        .small()
                                        .strong()
                                        .color(super::ui_theme::TEXT_SECONDARY),
                                );
                                ui.add_space(8.0);
                                if ui
                                    .add(
                                        Slider::new(&mut track.start_time, 0.0..=project.duration)
                                            .text("s"),
                                    )
                                    .changed()
                                {
                                    *on_change = true;
                                    changed = true;
                                }
                            });
                            ui.add_space(4.0);
                            ui.separator();
                            ui.add_space(4.0);
                            ui.checkbox(&mut track.r#loop, "Ulangi");
                            ui.add_space(4.0);
                            if super::ui_theme::ghost_stroke(ui, "Hapus trek", true).clicked() {
                                delete_requested = Some(i);
                            }
                        }
                    });
                if i > 0 {
                    ui.add_space(2.0);
                }
                let track_end = track.start_time + track.duration.max(0.01);
                let track_width = ((track_end / project.duration.max(1.0))
                    - (track.start_time / project.duration.max(1.0)))
                .max(0.01)
                .min(1.0)
                    * ui.available_width();
                if track_width > 20.0 {
                    let track_color = if track.muted {
                        Color32::from_rgb(80, 80, 80)
                    } else if track.solo {
                        Color32::from_rgb(255, 185, 50)
                    } else {
                        Color32::from_rgb(0, 156, 255)
                    };
                    egui::Frame::group(ui.style())
                        .fill(Color32::from_rgb(20, 22, 26))
                        .stroke(Stroke::new(1.0, super::ui_theme::BORDER))
                        .inner_margin(egui::Margin::same(2))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let bar_width = (track_width - 8.0).max(10.0);
                                ui.allocate_rect(
                                    egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        egui::vec2(bar_width, 16.0),
                                    ),
                                    egui::Sense::hover(),
                                );
                                let painter = ui.painter();
                                painter.rect_filled(
                                    egui::Rect::from_min_size(
                                        egui::Pos2::new(4.0, 2.0),
                                        egui::vec2(bar_width, 14.0),
                                    ),
                                    0.0,
                                    track_color,
                                );
                                if track.volume < 0.5 {
                                    let alpha = ((1.0 - track.volume) * 128.0) as u8;
                                    painter.rect_filled(
                                        egui::Rect::from_min_size(
                                            egui::Pos2::new(4.0, 2.0),
                                            egui::vec2(bar_width, 14.0),
                                        ),
                                        0.0,
                                        Color32::from_black_alpha(alpha),
                                    );
                                }
                                let start_x = 4.0
                                    + (track.start_time / project.duration.max(1.0)) * bar_width;
                                painter.line_segment(
                                    [
                                        egui::Pos2::new(start_x, 1.0),
                                        egui::Pos2::new(start_x, 16.0),
                                    ],
                                    egui::Stroke::new(
                                        1.0,
                                        if track.muted {
                                            Color32::from_rgb(150, 150, 150)
                                        } else {
                                            Color32::WHITE
                                        },
                                    ),
                                );
                                if playhead >= track.start_time && playhead <= track_end {
                                    let ph_x = 4.0
                                        + ((playhead - track.start_time)
                                            / track.duration.max(0.01))
                                            * bar_width;
                                    painter.line_segment(
                                        [egui::Pos2::new(ph_x, 0.0), egui::Pos2::new(ph_x, 18.0)],
                                        egui::Stroke::new(1.5, super::ui_theme::SUCCESS),
                                    );
                                    painter.circle_filled(
                                        egui::Pos2::new(ph_x, 9.0),
                                        3.0,
                                        super::ui_theme::SUCCESS,
                                    );
                                }
                                ui.label(
                                    RichText::new(format!("{:.1}s", track.duration.max(0.01)))
                                        .small()
                                        .monospace()
                                        .color(super::ui_theme::TEXT_SECONDARY),
                                );
                            });
                        });
                }
            });
        }
    }
    if let Some(idx) = delete_requested {
        if idx < project.audio_tracks.len() {
            project.audio_tracks.remove(idx);
            tracks_ui.focus_index = None;
            *on_change = true;
            changed = true;
        }
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("MASTER")
                .strong()
                .size(11.0)
                .color(super::ui_theme::TEXT_MUTED),
        );
        ui.label(
            RichText::new(format!("{:.0}%", project.master_volume * 100.0))
                .small()
                .monospace()
                .color(super::ui_theme::TEXT_SECONDARY),
        );
        ui.add_space(8.0);
        if ui
            .add(Slider::new(&mut project.master_volume, 0.0..=1.0).text(""))
            .changed()
        {
            *on_change = true;
            changed = true;
        }
    });
    changed
}
pub fn play_audio_preview(
    project: &anim_studio::project::Project,
    playhead: f32,
) -> Vec<(f32, f32)> {
    let mut result = Vec::new();
    if !project.envelope.jaw.is_empty() {
        let i = (playhead * project.fps).round().max(0.0) as usize;
        if i < project.envelope.jaw.len() {
            result.push((playhead, project.envelope.jaw[i].clamp(0.0, 1.0)));
        }
    }
    for track in &project.audio_tracks {
        if track.muted || track.path.is_none() {
            continue;
        }
        let track_start = track.start_time;
        let track_end = track_start + track.duration.max(0.01);
        if playhead >= track_start && playhead < track_end {
            let mut vol = track.volume;
            if track.fade_in > 0.0 {
                let time_since_start = playhead - track_start;
                if time_since_start < track.fade_in {
                    vol *= time_since_start / track.fade_in;
                }
            }
            if track.fade_out > 0.0 {
                let time_to_end = track_end - playhead;
                if time_to_end < track.fade_out {
                    vol *= time_to_end / track.fade_out;
                }
            }
            let any_solo = project
                .audio_tracks
                .iter()
                .any(|t| t.solo && !t.muted && t.path.is_some());
            if any_solo && !track.solo {
                continue;
            }
            result.push((playhead, vol.max(0.0)));
        }
    }
    result
}
pub fn has_active_audio(project: &anim_studio::project::Project, playhead: f32) -> bool {
    if !project.envelope.jaw.is_empty() {
        let i = (playhead * project.fps).round().max(0.0) as usize;
        if i < project.envelope.jaw.len() && project.envelope.jaw[i] > 0.01 {
            return true;
        }
    }
    for track in &project.audio_tracks {
        if track.muted || track.path.is_none() {
            continue;
        }
        let track_start = track.start_time;
        let track_end = track_start + track.duration.max(0.01);
        if playhead >= track_start && playhead < track_end {
            if track.volume > 0.01 {
                return true;
            }
        }
    }
    false
}
