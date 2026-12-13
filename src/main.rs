use eframe::egui;
use egui::{RichText, Vec2};
use anim_studio::film;
use anim_studio::keyframe::{Interp, Key2};
use anim_studio::lipsync;
use anim_studio::placement;
use anim_studio::preset::PresetKind;
use anim_studio::project::{HeroPlacement, Project, PropPlacement};
use anim_studio::rig::{Hero, Pose, Prop};
#[path = "ui/inspector.rs"]
mod inspector;
#[path = "ui/library.rs"]
mod library;
#[path = "core/preview_audio.rs"]
mod preview_audio;
#[path = "ui/shell.rs"]
mod shell;
#[path = "ui/ui_ai.rs"]
mod ui_ai;
#[path = "ui/ui_attach.rs"]
mod ui_attach;
#[path = "ui/ui_audio.rs"]
mod ui_audio;
#[path = "ui/ui_audio_minimal.rs"]
mod ui_audio_minimal;
#[path = "ui/ui_avatar.rs"]
mod ui_avatar;
#[path = "ui/ui_bones.rs"]
mod ui_bones;
#[path = "ui/ui_builder.rs"]
mod ui_builder;
#[path = "ui/ui_dub.rs"]
mod ui_dub;
#[path = "ui/ui_flipbook.rs"]
mod ui_flipbook;
#[path = "ui/ui_icons.rs"]
mod ui_icons;
#[path = "ui/ui_images.rs"]
mod ui_images;
#[path = "ui/ui_parts.rs"]
mod ui_parts;
#[path = "ui/ui_pose.rs"]
mod ui_pose;
#[path = "ui/ui_preset.rs"]
mod ui_preset;
#[path = "ui/ui_prop_maker.rs"]
mod ui_prop_maker;
#[path = "ui/ui_stage.rs"]
mod ui_stage;
#[path = "ui/ui_test.rs"]
mod ui_test;
#[path = "ui/ui_theme.rs"]
mod ui_theme;
#[path = "ui/ui_tracks.rs"]
mod ui_tracks;
#[path = "ui/ui_workspace.rs"]
mod ui_workspace;
#[derive(Clone)]
pub enum AssetDrop {
    Hero(String),
    Prop(usize),
}
#[derive(PartialEq, Clone, Copy, Debug)]
enum LibTab {
    Heroes,
    Props,
    Parts,
}
#[derive(PartialEq, Clone, Copy)]
enum InspTab {
    Avatar,
    Objek,
    Rig,
    Tulang,
    Naskah,
    Ai,
    Preset,
}
#[derive(PartialEq, Clone, Copy)]
enum JobState {
    Idle,
    Running,
    Done,
    Failed,
}
pub struct Studio {
    project: Project,
    lib_tab: LibTab,
    insp_tab: InspTab,
    playhead: f32,
    playing: bool,
    preview: Option<egui::TextureHandle>,
    preview_scale: f32,
    pose: Pose,
    selected_placement: usize,
    selected_prop: usize,
    status: String,
    preset_kind: PresetKind,
    preset_name: String,
    part_lib: anim_studio::parts::PartLibrary,
    sel_part: Option<(usize, usize)>,
    show_bones: bool,
    pose_mode: bool,
    joint_move: bool,
    avatar_preview: Option<egui::TextureHandle>,
    avatar_signature: String,
    mirror_parts: bool,
    sel_frame: Option<usize>,
    job: Option<anim_studio::worker::Job>,
    job_state: JobState,
    export_progress: Option<(u32, u32)>,
    audio_path: Option<String>,
    dub: ui_dub::Panel,
    audio_preview: preview_audio::PreviewAudio,
    audio_started: bool,
    show_handles: bool,
    snap: bool,
    dirty_preview: bool,
    workspace: ui_workspace::Workspace,
    prop_maker: ui_prop_maker::Maker,
    ai: ui_ai::AiPanel,
    audio_tracks_ui: ui_audio::AudioTrackUI,
    track_popup: Option<ui_tracks::TrackFocus>,
}
impl Default for Studio {
    fn default() -> Self {
        Studio {
            project: Project::default(),
            lib_tab: LibTab::Heroes,
            insp_tab: InspTab::Avatar,
            playhead: 0.0,
            playing: false,
            preview: None,
            preview_scale: 0.34,
            pose: Pose::default(),
            selected_placement: 0,
            selected_prop: 0,
            status: "Siap. Tambah Hero dari Pustaka, lalu + Frame untuk mulai.".into(),
            preset_kind: PresetKind::Pose,
            preset_name: "pose baru".into(),
            part_lib: anim_studio::parts::PartLibrary::default(),
            sel_part: None,
            show_bones: false,
            pose_mode: false,
            joint_move: true,
            avatar_preview: None,
            avatar_signature: String::new(),
            mirror_parts: true,
            sel_frame: None,
            job: None,
            job_state: JobState::Idle,
            export_progress: None,
            audio_path: None,
            dub: Default::default(),
            audio_preview: Default::default(),
            audio_started: false,
            show_handles: true,
            snap: false,
            dirty_preview: true,
            prop_maker: Default::default(),
            ai: Default::default(),
            audio_tracks_ui: Default::default(),
            track_popup: if std::env::var("CA_DEBUG_MIXER").is_ok() {
                Some(ui_tracks::TrackFocus::Dub)
            } else {
                None
            },
            workspace: ui_workspace::Workspace {
                saved: Project::default().to_json(),
                ..Default::default()
            },
        }
    }
}
impl Studio {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui_theme::apply(&cc.egui_ctx);
        Self::default()
    }
    fn hero_index(&self) -> usize {
        self.project
            .hero_placements
            .get(self.selected_placement)
            .map(|p| p.hero_index)
            .unwrap_or(0)
    }
    fn current_hero(&self) -> Option<&Hero> {
        self.project.heroes.get(self.hero_index())
    }
    fn current_hero_mut(&mut self) -> Option<&mut Hero> {
        let i = self.hero_index();
        self.project.heroes.get_mut(i)
    }
    fn pose_for_t(&self, placement_index: usize, t_override: f32) -> Pose {
        anim_studio::anim::pose_resolved(&self.project, placement_index, t_override)
    }
    fn record_into(&mut self, pi: usize, idx: usize, expr: usize, interp: Option<Interp>) {
        let fps = self.project.fps;
        let preset_now = self
            .current_hero()
            .and_then(|h| h.expressions.get(expr))
            .map(Pose::from_expression)
            .unwrap_or_default();
        let hero_snapshot = self.current_hero().cloned();
        let live = self.pose;
        let position = anim_studio::anim::placement_at(&self.project, pi, self.playhead)
            .map(|pl| [pl.x, pl.y]);
        let keys = self.project.anim.entry(pi).or_default();
        if keys.is_empty() {
            let i = ui_flipbook::insert_frame(keys, 0, fps, &live, &preset_now, expr);
            if let (Some(h), Some(k)) = (&hero_snapshot, keys.get_mut(i)) {
                k.position = position;
                k.capture_bones(h);
            }
            self.playhead = ui_flipbook::frame_time(i, fps);
            self.sel_frame = Some(i);
            self.playing = false;
            self.dirty_preview = true;
            self.status = "Frame pertama direkam dari pose sekarang".into();
            return;
        }
        let i = idx.min(keys.len().saturating_sub(1));
        let mut k = Key2::capture(ui_flipbook::frame_time(i, fps), expr, &preset_now, &live);
        k.position = position;
        k.interp = interp.unwrap_or(keys[i].interp);
        if let Some(h) = &hero_snapshot {
            k.capture_bones(h);
        }
        let n = k.locked_count();
        keys[i] = k;
        self.sel_frame = Some(i);
        self.playhead = ui_flipbook::frame_time(i, fps);
        self.status = format!("Frame {i} direkam · {n} channel (termasuk tulang)");
        self.dirty_preview = true;
    }
    fn set_pose_mode(&mut self, enabled: bool) {
        if self.pose_mode == enabled {
            self.show_bones = enabled;
            return;
        }
        self.pose_mode = enabled;
        self.show_bones = enabled;
        self.sel_part = None;
        if enabled {
            self.load_timeline_pose();
            self.playing = false;
            self.status =
                "Mode Pose: klik titik sendi atau tulang, lalu tarik untuk memutar.".into();
        }
        self.dirty_preview = true;
    }
    fn refresh_preview(&mut self, ctx: &egui::Context) {
        if !self.dirty_preview && self.preview.is_some() {
            return;
        }
        let w = (self.project.width as f32 * self.preview_scale) as u32;
        let h = (self.project.height as f32 * self.preview_scale) as u32;
        let live = self.pose;
        let t = self.playhead;
        let proj = &self.project;
        let fps = self.project.fps;
        let sampling = !self.playing || self.job.is_none();
        let _ = sampling;
        let canvas = film::draw_frame_sk(
            &self.project,
            &self.project.script,
            t,
            w.max(16),
            h.max(16),
            |pi, tt| {
                if pi == self.selected_placement && !self.playing {
                    anim_studio::anim::with_envelope(&self.project, live, tt)
                } else {
                    self.pose_for_t(pi, tt)
                }
            },
            |pi| {
                let keys = proj.anim.get(&pi)?;
                let pl = proj.hero_placements.get(pi)?;
                let hero = proj.heroes.get(pl.hero_index)?;
                let mut sk = anim_studio::keyframe::sample_skeleton(keys, &hero.skeleton, t)?;
                if pi == self.selected_placement && !self.playing {
                    sk = hero.skeleton.clone();
                }
                let _ = fps;
                Some(sk)
            },
        );
        let img = egui::ColorImage::from_rgba_unmultiplied(
            [canvas.w as usize, canvas.h as usize],
            &canvas.px,
        );
        match &mut self.preview {
            Some(tex) => tex.set(img, egui::TextureOptions::LINEAR),
            None => {
                self.preview = Some(ctx.load_texture("preview", img, egui::TextureOptions::LINEAR))
            }
        }
        self.dirty_preview = false;
    }
    fn pump_job(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else { return };
        let mut finished = false;
        while let Some(msg) = job.poll() {
            match msg {
                anim_studio::worker::Progress::Frame(done, total) => {
                    self.export_progress = Some((done, total));
                    ctx.request_repaint();
                }
                anim_studio::worker::Progress::Muxing => {
                    self.status = "Menyatukan audio (−14 LUFS)...".into();
                    ctx.request_repaint();
                }
                anim_studio::worker::Progress::Done { path, frames, secs } => {
                    self.status = format!("Selesai: {path} — {frames} frame dalam {secs:.1}s");
                    self.job_state = JobState::Done;
                    self.export_progress = None;
                    finished = true;
                }
                anim_studio::worker::Progress::Failed(e) => {
                    self.status = format!("Export gagal: {e}");
                    self.job_state = JobState::Failed;
                    self.export_progress = None;
                    finished = true;
                }
                anim_studio::worker::Progress::Cancelled => {
                    self.status = "Export dibatalkan.".into();
                    self.job_state = JobState::Idle;
                    self.export_progress = None;
                    finished = true;
                }
            }
        }
        if finished {
            self.job = None;
        }
    }
    fn do_export(&mut self) {
        if self.job.is_some() {
            self.status = "Export sudah berjalan.".into();
            return;
        }
        let mut snap = self.project.clone();
        snap.duration = snap.render_duration();
        let Some(out) = rfd::FileDialog::new()
            .set_file_name("animation.mp4")
            .add_filter("MP4", &["mp4"])
            .save_file()
        else {
            self.status = "Export dibatalkan.".into();
            return;
        };
        let path = out.to_string_lossy().to_string();
        self.job = Some(anim_studio::worker::start(
            snap,
            path.clone(),
            self.project
                .audio_file
                .clone()
                .or_else(|| self.audio_path.clone()),
            1,
        ));
        self.job_state = JobState::Running;
        self.status = format!("Merender di latar belakang → {path}");
        self.playing = false;
    }
    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            egui::Frame::group(ui.style())
                .fill(crate::ui_theme::PANEL_BG)
                .inner_margin(egui::vec2(6.0, 4.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui_icons::button(
                            ui,
                            if self.playing {
                                ui_icons::Icon::Pause
                            } else {
                                ui_icons::Icon::Play
                            },
                            if self.playing { "Jeda" } else { "Putar" },
                            self.playing,
                        )
                        .on_hover_text("Spasi untuk play/pause")
                        .clicked()
                        {
                            self.playing = !self.playing;
                        }
                        if ui_icons::button(ui, ui_icons::Icon::Rewind, "Awal", false)
                            .on_hover_text("Kembali ke awal")
                            .clicked()
                        {
                            self.playhead = 0.0;
                            self.dirty_preview = true;
                        }
                        ui.separator();
                        ui.label(
                            RichText::new(format!(
                                "{} f",
                                (self.playhead * self.project.fps).round() as i64
                            ))
                            .monospace()
                            .color(ui_theme::TEXT_SECONDARY),
                        );
                    });
                });
            ui.separator();
            ui.label(
                RichText::new("Kanvas")
                    .small()
                    .strong()
                    .color(ui_theme::TEXT_MUTED),
            );
            ui.add_sized(
                [80.0, ui.spacing().interact_size.y],
                egui::Slider::new(&mut self.preview_scale, 0.15..=1.0).show_value(false),
            )
            .on_hover_text("Kualitas pratinjau");
            if ui_icons::button(ui, ui_icons::Icon::Move, "Pindah", !self.pose_mode)
                .on_hover_text("Tarik untuk memindahkan avatar atau properti")
                .clicked()
            {
                self.set_pose_mode(false);
            }
            if ui_icons::button(ui, ui_icons::Icon::Rotate, "Pose", self.pose_mode)
                .on_hover_text("Pilih sendi lalu atur pose")
                .clicked()
            {
                self.set_pose_mode(true);
            }
            ui.menu_button("Media", |ui| {
                self.images_panel(ui);
            });
            ui.menu_button("Tampilan", |ui| {
                ui.checkbox(&mut self.show_handles, "Bingkai seleksi");
                ui.checkbox(&mut self.show_bones, "Kerangka tulang");
                ui.checkbox(&mut self.snap, "Snap ke grid");
            });
            if ui_icons::button(
                ui,
                ui_icons::Icon::Chat,
                "Asisten",
                self.insp_tab == InspTab::Ai,
            )
            .clicked()
            {
                self.insp_tab = InspTab::Ai;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui_theme::primary(ui, "Ekspor MP4", self.job.is_none()).clicked() {
                    self.do_export();
                }
                if let Some((d, t)) = self.export_progress {
                    ui.add(
                        egui::ProgressBar::new(d as f32 / t as f32)
                            .show_percentage()
                            .desired_width(100.0),
                    );
                }
                if let Some(job) = &self.job {
                    if ui_theme::danger(ui, "Batal", true).clicked() {
                        job.cancel();
                        self.status = "Membatalkan…".into();
                    }
                }
                if ui.button("Muat audio").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Audio", &["wav"])
                        .pick_file()
                    {
                        match lipsync::read_wav(path.to_string_lossy().as_ref()) {
                            Ok(w) => {
                                let env = w.to_envelope(self.project.fps, self.project.duration);
                                let n = env.jaw.len();
                                let speech = env.jaw.iter().filter(|v| **v > 0.05).count();
                                self.project.envelope = env;
                                self.audio_path = Some(path.to_string_lossy().to_string());
                                self.project.audio_file = self.audio_path.clone();
                                self.dirty_preview = true;
                                self.status = format!("Audio dimuat · bicara {speech}/{n} frame");
                            }
                            Err(e) => self.status = format!("Audio gagal: {e}"),
                        }
                    }
                }
            });
        });
    }
}
fn col(ui: &mut egui::Ui, label: &str, v: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
    let mut moved = false;
    ui.vertical(|ui| {
        ui.label(RichText::new(label).size(9.0).weak());
        let w = 62.0;
        moved = ui
            .add_sized([w, 16.0], egui::Slider::new(v, range).show_value(false))
            .changed();
        ui.label(RichText::new(format!("{:.2}", v)).size(9.0).monospace());
    });
    moved
}
fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([980.0, 640.0])
            .with_title("Centaur Animator"),
        ..Default::default()
    };
    eframe::run_native(
        "Centaur Animator",
        opts,
        Box::new(|cc| Ok(Box::new(Studio::new(cc)))),
    )
}
