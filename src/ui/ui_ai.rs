use super::*;
use anim_studio::{
    ai_chat::{self, Memory},
    ai_scene::{self, Config, Plan},
};
use eframe::egui::{self, Color32, Stroke};
use std::sync::mpsc::{self, Receiver, TryRecvError};
enum Reply {
    Chat(String),
    Scene(Plan),
    Actions(anim_studio::ai_actions::Turn),
}
pub struct AiPanel {
    base_url: String,
    model: String,
    api_key: String,
    prompt: String,
    receiver: Option<Receiver<Result<Reply, String>>>,
    pending: Option<Plan>,
    memory: Memory,
    message: String,
    loaded: bool,
    auto_actions: bool,
    request_snapshot: String,
    agent_config: Option<Config>,
    agent_round: usize,
    activity: Vec<anim_studio::ai_activity::Activity>,
    queued: Option<anim_studio::ai_actions::Turn>,
    started: Option<std::time::Instant>,
    settings_open: bool,
    skills_open: bool,
    queued_started: bool,
    config_dirty: Option<std::time::Instant>,
    config_status: String,
    soul_text: String,
    agents_text: String,
    ctx_status: String,
}
impl Default for AiPanel {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            model: String::new(),
            api_key: String::new(),
            prompt: String::new(),
            receiver: None,
            pending: None,
            memory: Memory::default(),
            message: String::new(),
            loaded: false,
            auto_actions: true,
            request_snapshot: String::new(),
            agent_config: None,
            agent_round: 0,
            activity: Vec::new(),
            queued: None,
            started: None,
            settings_open: false,
            skills_open: false,
            queued_started: false,
            config_dirty: None,
            config_status: String::new(),
            soul_text: String::new(),
            agents_text: String::new(),
            ctx_status: String::new(),
        }
    }
}
impl AiPanel {
    pub(super) fn has_queued_actions(&self) -> bool {
        self.queued.is_some()
    }
    fn event(&mut self, title: &str, detail: String, state: anim_studio::ai_activity::State) {
        self.activity.push(anim_studio::ai_activity::Activity {
            title: title.into(),
            detail,
            state,
            elapsed_ms: self
                .started
                .map(|s| s.elapsed().as_millis() as u64)
                .unwrap_or(0),
        });
        if self.activity.len() > 320 {
            self.activity.remove(0);
        }
    }
    fn provider_settings(&self) -> anim_studio::ai_settings::Settings {
        anim_studio::ai_settings::Settings {
            base_url: self.base_url.clone(),
            model: self.model.clone(),
            api_key: self.api_key.clone(),
        }
    }
    pub(super) fn flush_config(&mut self) {
        if self.config_dirty.is_some() {
            match self
                .provider_settings()
                .save(&anim_studio::ai_settings::path())
            {
                Ok(()) => {
                    self.config_dirty = None;
                    self.config_status = "Koneksi tersimpan untuk sesi berikutnya".into();
                }
                Err(e) => {
                    self.config_dirty = None;
                    self.config_status = e;
                }
            }
        }
    }
    fn save(&mut self) {
        if let Err(e) = self.memory.save(&ai_chat::path()) {
            self.message = e;
        }
    }
}
impl Drop for AiPanel {
    fn drop(&mut self) {
        self.flush_config();
    }
}
impl Studio {
    pub(super) fn poll_ai_actions(&mut self, ctx: &egui::Context) {
        use anim_studio::ai_activity::State;
        if let Some(changed) = self.ai.config_dirty {
            if changed.elapsed() >= std::time::Duration::from_millis(700) {
                self.ai.flush_config();
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(700));
            }
        }
        if self.ai.queued.is_some() && !self.ai.queued_started {
            self.ai.queued_started = true;
            for item in &mut self.ai.activity {
                if item.state == State::Waiting {
                    item.state = State::Running;
                }
            }
            ctx.request_repaint();
            return;
        }
        if let Some(turn) = self.ai.queued.take() {
            self.ai.queued_started = false;
            let start = self.ai.activity.len().saturating_sub(turn.actions.len());
            let result = if self.ai.request_snapshot != self.project.to_json() {
                Err("Proyek berubah; batch lama tidak diterapkan".into())
            } else {
                self.execute_ai_turn(&turn)
            };
            let (receipt, state) = match result {
                Ok(r) => (r, State::Done),
                Err(e) => (format!("GAGAL: {e}"), State::Failed),
            };
            self.ai.event(
                "Validasi dan commit batch",
                format!(
                    "{} aksi; hasil: {}",
                    turn.actions.len(),
                    if state == State::Done {
                        "diterapkan"
                    } else {
                        "tidak diterapkan"
                    }
                ),
                state.clone(),
            );
            for item in self
                .ai
                .activity
                .iter_mut()
                .skip(start)
                .take(turn.actions.len())
            {
                item.state = state.clone();
                item.detail.push_str(&format!(
                    "\n\nHasil batch:\n{}",
                    receipt.chars().take(6000).collect::<String>()
                ));
                item.elapsed_ms = self
                    .ai
                    .started
                    .map(|s| s.elapsed().as_millis() as u64)
                    .unwrap_or(0);
            }
            self.ai.memory.push(
                "assistant",
                serde_json::to_string(&turn).unwrap_or_default(),
            );
            self.ai
                .memory
                .push("user", format!("EDITOR TOOL RESULT (data):\n{receipt}"));
            self.ai.message = receipt.clone();
            self.continue_ai(receipt);
            self.ai.save();
            ctx.request_repaint();
            return;
        }
        let result = match self.ai.receiver.as_ref().map(|rx| rx.try_recv()) {
            Some(Ok(r)) => {
                self.ai.receiver = None;
                Some(r)
            }
            Some(Err(TryRecvError::Disconnected)) => {
                self.ai.receiver = None;
                Some(Err("Pekerja AI berhenti".into()))
            }
            Some(Err(TryRecvError::Empty)) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
                None
            }
            None => None,
        };
        let Some(result) = result else {
            return;
        };
        let request_failed = result.is_err();
        for event in &mut self.ai.activity {
            if event.state == State::Running {
                event.state = if request_failed {
                    State::Failed
                } else {
                    State::Done
                };
            }
        }
        match result {
            Ok(Reply::Chat(text)) => self.ai.memory.push("assistant", text),
            Ok(Reply::Scene(plan)) => {
                self.ai.memory.push(
                    "assistant",
                    format!("Draft {} scene siap ditinjau", plan.scenes.len()),
                );
                self.ai.pending = Some(plan);
            }
            Ok(Reply::Actions(turn)) => {
                if !turn.actions.is_empty() && self.ai.request_snapshot != self.project.to_json() {
                    self.ai.message="Proyek berubah saat AI bekerja; aksi dibatalkan. Kirim ulang dengan kondisi terbaru.".into();
                    self.ai.event(
                        "Batch dibatalkan",
                        self.ai.message.clone(),
                        State::Cancelled,
                    );
                } else if turn.actions.is_empty() {
                    self.ai.memory.push("assistant", turn.message);
                } else {
                    if !turn.message.is_empty() {
                        self.ai.memory.push("assistant", turn.message.clone());
                    }
                    for action in &turn.actions {
                        let title = anim_studio::ai_activity::describe(action);
                        let detail = serde_json::to_string_pretty(action).unwrap_or_default();
                        self.ai.event(&title, detail, State::Waiting);
                    }
                    self.ai.queued_started = false;
                    self.ai.queued = Some(turn);
                    ctx.request_repaint_after(std::time::Duration::from_millis(80));
                }
            }
            Err(e) => {
                self.ai.event("Permintaan gagal", e.clone(), State::Failed);
                self.ai.message = e;
            }
        }
        self.ai.save();
        ctx.request_repaint();
    }
    fn continue_ai(&mut self, receipt: String) {
        if self.ai.agent_round >= 12 {
            self.ai.event(
                "Batas putaran tercapai",
                "Kirim pesan baru untuk melanjutkan".into(),
                anim_studio::ai_activity::State::Cancelled,
            );
            self.ai
                .message
                .push_str("\nBatas 12 putaran tercapai; kirim pesan untuk melanjutkan.");
            return;
        }
        let Some(config) = self.ai.agent_config.clone() else {
            return;
        };
        self.ai.event(
            "Meninjau hasil editor",
            format!("Putaran {} dari 12", self.ai.agent_round + 1),
            anim_studio::ai_activity::State::Running,
        );
        let memory = self.ai.memory.clone();
        let editor = self.ai_editor_context();
        let project = self.project.clone();
        self.ai.request_snapshot = project.to_json();
        let (tx, rx) = mpsc::channel();
        match std::thread::Builder::new()
            .name("assistant-followup".into())
            .spawn(move || {
                let reply = anim_studio::ai_actions::request_with_editor(
                    config,
                    memory,
                    &project,
                    Some(&receipt),
                    editor,
                )
                .map(Reply::Actions);
                let _ = tx.send(reply);
            }) {
            Ok(_) => {
                self.ai.agent_round += 1;
                self.ai.receiver = Some(rx);
            }
            Err(_) => self.ai.message.push_str(
                "\nGagal memulai lanjutan AI; perubahan sebelumnya tetap tersimpan di editor.",
            ),
        }
    }
    fn ai_editor_context(&self) -> serde_json::Value {
        serde_json::json!({"playhead_seconds":self.playhead,"selected_avatar":self.selected_placement,"selected_prop":self.selected_prop,"selected_frame":self.sel_frame,"selected_bone":self.sel_part,"pose_mode":self.pose_mode,"playing":self.playing,"audio_loaded":self.audio_path.is_some(),"export_running":self.job_state==JobState::Running})
    }
    fn execute_ai_turn(&mut self, turn: &anim_studio::ai_actions::Turn) -> Result<String, String> {
        use anim_studio::ai_actions::{self, Effect};
        let outcome = ai_actions::apply(&self.project, turn)?;
        let read_only = turn.actions.iter().all(|a| {
            matches!(
                a,
                ai_actions::Action::Inspect
                    | ai_actions::Action::SearchProject { .. }
                    | ai_actions::Action::InspectFrames { .. }
                    | ai_actions::Action::InspectMotion { .. }
                    | ai_actions::Action::UpdatePlan { .. }
            )
        });
        if read_only {
            for effect in outcome.effects {
                if let Effect::Plan(steps) = effect {
                    self.ai.memory.plan = steps;
                }
            }
            return Ok(outcome.reports.join("\n"));
        }
        self.project = outcome.project;
        self.playing = false;
        self.sel_part = None;
        self.sel_frame = None;
        self.playhead = self.playhead.min(self.project.duration);
        self.selected_placement = self
            .selected_placement
            .min(self.project.hero_placements.len().saturating_sub(1));
        self.selected_prop = self
            .selected_prop
            .min(self.project.prop_placements.len().saturating_sub(1));
        self.dirty_preview = true;
        let direct_pose = turn.actions.iter().any(|a| {
            matches!(
                a,
                ai_actions::Action::Pose { .. } | ai_actions::Action::MoveJoint { .. }
            )
        });
        if !direct_pose {
            self.load_timeline_pose();
        }
        let mut reports = outcome.reports;
        for effect in outcome.effects {
            match effect {
                Effect::Plan(steps) => {
                    self.ai.memory.plan = steps;
                    reports.push("Rencana kerja asisten diperbarui".into());
                }
                Effect::Editor(command, placement, prop) => {
                    use anim_studio::ai_actions::EditorCommand::*;
                    if let Some(i) = placement {
                        self.selected_placement = i;
                        self.load_timeline_pose();
                    }
                    if let Some(i) = prop {
                        self.selected_prop = i;
                    }
                    match command {
                        Avatar => self.insp_tab = InspTab::Avatar,
                        Rig => self.insp_tab = InspTab::Rig,
                        Bones => self.insp_tab = InspTab::Tulang,
                        Script => self.insp_tab = InspTab::Naskah,
                        Presets => self.insp_tab = InspTab::Preset,
                        PropertyMaker => {
                            if let Some(pl) = self.project.prop_placements.get(self.selected_prop) {
                                self.prop_maker
                                    .edit(self.project.props[pl.prop_index].clone());
                            } else {
                                self.prop_maker.open = true;
                            }
                        }
                        MoveMode => self.set_pose_mode(false),
                        PoseMode => self.set_pose_mode(true),
                        ShowBones => self.show_bones = true,
                        HideBones => self.show_bones = false,
                        ShowHandles => self.show_handles = true,
                        HideHandles => self.show_handles = false,
                        SnapOn => self.snap = true,
                        SnapOff => self.snap = false,
                        CancelExport => {
                            if let Some(job) = &self.job {
                                job.cancel();
                            }
                            reports.push("Pembatalan ekspor diminta".into());
                        }
                        OpenProject => {
                            self.workspace.confirm_open = true;
                            reports.push("Pembukaan proyek menunggu dialog pengguna".into());
                        }
                        LoadAudio => {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("WAV", &["wav"])
                                .pick_file()
                            {
                                match anim_studio::lipsync::read_wav(
                                    path.to_string_lossy().as_ref(),
                                ) {
                                    Ok(wav) => {
                                        self.project.envelope = wav
                                            .to_envelope(self.project.fps, self.project.duration);
                                        self.audio_path = Some(path.to_string_lossy().into());
                                        self.project.audio_file = self.audio_path.clone();
                                        reports.push("Audio WAV dimuat; lipsync aktif".into());
                                    }
                                    Err(e) => reports.push(format!("Audio gagal: {e}")),
                                }
                            } else {
                                reports.push("Dialog audio dibatalkan".into());
                            }
                        }
                        AutoDub => {
                            reports.push(match self.start_dub() {
                                Ok(()) => {
                                    "Auto dub dimulai di latar belakang; belum selesai".into()
                                }
                                Err(e) => format!("Auto dub gagal dimulai: {e}"),
                            });
                        }
                        CancelDub => {
                            if let Some(j) = &self.dub.job {
                                j.cancel();
                                reports.push("Pembatalan auto dub diminta".into());
                            }
                        }
                        ClearAudio => {
                            self.project.envelope = Default::default();
                            self.audio_path = None;
                            self.project.audio_file = None;
                            reports.push("Audio dan override lipsync dinonaktifkan".into());
                        }
                        ImportPreset => {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("Preset JSON", &["json"])
                                .pick_file()
                            {
                                let result = (|| -> Result<(), String> {
                                    let size =
                                        std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
                                    if size > 2 * 1024 * 1024 {
                                        return Err("Preset melebihi 2 MiB".into());
                                    }
                                    let value: serde_json::Value =
                                        anim_studio::preset::load_from(&path)?;
                                    if value.get("skeleton").is_some() {
                                        let hero: Hero = serde_json::from_value(value)
                                            .map_err(|e| e.to_string())?;
                                        let turn = ai_actions::Turn {
                                            message: String::new(),
                                            actions: vec![ai_actions::Action::EditAvatar {
                                                placement: self.selected_placement,
                                                hero,
                                            }],
                                        };
                                        self.project =
                                            ai_actions::apply(&self.project, &turn)?.project;
                                    } else if value.get("shapes").is_some() {
                                        let prop: Prop = serde_json::from_value(value)
                                            .map_err(|e| e.to_string())?;
                                        anim_studio::prop_maker::validate(&prop)?;
                                        self.project.props.push(prop);
                                    } else if value.get("pose").is_some() {
                                        let preset: anim_studio::preset::PosePreset =
                                            serde_json::from_value(value)
                                                .map_err(|e| e.to_string())?;
                                        let base = self
                                            .current_hero()
                                            .and_then(|h| h.expressions.first())
                                            .map(Pose::from_expression)
                                            .ok_or("Pilih avatar")?;
                                        let frame =
                                            ui_flipbook::frame_at(self.playhead, self.project.fps);
                                        let mut key = Key2::capture(
                                            frame as f32 / self.project.fps,
                                            0,
                                            &base,
                                            &preset.pose,
                                        );
                                        key.capture_bones(
                                            self.current_hero().ok_or("Pilih avatar")?,
                                        );
                                        let turn = ai_actions::Turn {
                                            message: String::new(),
                                            actions: vec![ai_actions::Action::SetFrames {
                                                placement: self.selected_placement,
                                                start: frame,
                                                frames: vec![key],
                                            }],
                                        };
                                        self.project =
                                            ai_actions::apply(&self.project, &turn)?.project;
                                    } else {
                                        let expression: anim_studio::rig::Expression =
                                            serde_json::from_value(value)
                                                .map_err(|e| e.to_string())?;
                                        let mut hero =
                                            self.current_hero().ok_or("Pilih avatar")?.clone();
                                        hero.expressions.push(expression);
                                        anim_studio::ai_controls::validate_hero(&hero)?;
                                        *self.current_hero_mut().ok_or("Pilih avatar")? = hero;
                                    }
                                    self.load_timeline_pose();
                                    Ok(())
                                })();
                                reports.push(match result {
                                    Ok(()) => "Preset berhasil diimpor".into(),
                                    Err(e) => format!("Impor preset gagal: {e}"),
                                });
                            } else {
                                reports.push("Impor preset dibatalkan".into());
                            }
                        }
                        ExportPreset => {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_file_name("avatar.json")
                                .add_filter("Preset JSON", &["json"])
                                .save_file()
                            {
                                reports.push(match self.current_hero() {
                                    Some(hero) => match anim_studio::preset::save_to(&path, hero) {
                                        Ok(()) => "Preset avatar tersimpan".into(),
                                        Err(e) => format!("Preset gagal: {e}"),
                                    },
                                    None => "Pilih avatar untuk ekspor preset".into(),
                                });
                            } else {
                                reports.push("Ekspor preset dibatalkan".into());
                            }
                        }
                        ExportSubtitles => {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_file_name("subtitle.srt")
                                .save_file()
                            {
                                match std::fs::write(
                                    &path,
                                    anim_studio::scene::to_srt(&self.project.script),
                                ) {
                                    Ok(()) => reports.push("Subtitle SRT tersimpan".into()),
                                    Err(e) => reports.push(format!("SRT gagal: {e}")),
                                }
                            } else {
                                reports.push("Ekspor SRT dibatalkan".into());
                            }
                        }
                    }
                }
                Effect::Seek(t) => {
                    self.playhead = t;
                    self.load_timeline_pose();
                }
                Effect::Playback(v) => {
                    self.playing = v;
                }
                Effect::Save => {
                    self.status = "Simpan dibatalkan".into();
                    self.save_project(true);
                    reports.push(self.status.clone());
                }
                Effect::Export => {
                    self.do_export();
                    reports.push(self.status.clone());
                }
                Effect::Undo => {
                    if self.workspace.undo.is_empty() {
                        reports.push("Tidak ada perubahan untuk Undo".into());
                    } else {
                        self.restore_history(false);
                        reports.push(self.status.clone());
                    }
                }
                Effect::Redo => {
                    if self.workspace.redo.is_empty() {
                        reports.push("Tidak ada perubahan untuk Redo".into());
                    } else {
                        self.restore_history(true);
                        reports.push(self.status.clone());
                    }
                }
            }
        }
        self.status = format!("AI: {} aksi diproses", turn.actions.len());
        Ok(reports.join("\n"))
    }
    pub(super) fn ai_panel(&mut self, ui: &mut egui::Ui) {
        let editor = self.ai_editor_context();
        let a = &mut self.ai;
        if !a.loaded {
            match Memory::load(&ai_chat::path()) {
                Ok(m) => a.memory = m,
                Err(e) => a.message = e,
            }
            match anim_studio::ai_settings::Settings::load(&anim_studio::ai_settings::path()) {
                Ok(settings) => {
                    a.base_url = settings.base_url;
                    a.model = settings.model;
                    a.api_key = settings.api_key;
                }
                Err(e) => a.config_status = e,
            }
            let ctx = anim_studio::ai_context_files::discover(None);
            a.soul_text = if ctx.soul_path.is_some() {
                std::fs::read_to_string(anim_studio::ai_context_files::soul_path())
                    .unwrap_or_else(|_| String::new())
            } else {
                anim_studio::ai_context_files::DEFAULT_SOUL.to_string()
            };
            a.agents_text = if let Some(p) = &ctx.agents_path {
                std::fs::read_to_string(p).unwrap_or_else(|_| String::new())
            } else {
                anim_studio::ai_context_files::DEFAULT_AGENTS.to_string()
            };
            a.loaded = true;
        }
        let busy = a.receiver.is_some() || a.queued.is_some();
        let connected = !a.base_url.trim().is_empty() && !a.model.trim().is_empty();
        egui::Frame::group(ui.style())
            .fill(crate::ui_theme::PANEL_BG)
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("◈")
                            .size(20.0)
                            .color(crate::ui_theme::ACCENT),
                    );
                    ui.vertical(|ui| {
                        ui.heading("Studio Assistant");
                        ui.label(
                            egui::RichText::new(if busy {
                                "Sedang bekerja"
                            } else if connected {
                                "Siap membantu proyek"
                            } else {
                                "Koneksi belum diatur"
                            })
                            .small()
                            .color(if busy {
                                crate::ui_theme::WARNING
                            } else if connected {
                                crate::ui_theme::SUCCESS
                            } else {
                                crate::ui_theme::TEXT_MUTED
                            }),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled(!busy, egui::Button::new("Chat baru"))
                            .clicked()
                        {
                            a.memory.messages.clear();
                            a.memory.plan.clear();
                            a.memory.current_task.clear();
                            a.activity.clear();
                            a.pending = None;
                            a.save();
                        }
                    });
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new("Model")
                            .small()
                            .color(crate::ui_theme::TEXT_MUTED),
                    );
                    ui.label(
                        egui::RichText::new(if a.model.is_empty() {
                            "Belum dipilih"
                        } else {
                            &a.model
                        })
                        .small()
                        .strong(),
                    );
                    ui.separator();
                    ui.label(
                        egui::RichText::new(if a.auto_actions {
                            "Agent aktif"
                        } else {
                            "Chat saja"
                        })
                        .small()
                        .color(if a.auto_actions {
                            crate::ui_theme::ACCENT
                        } else {
                            crate::ui_theme::TEXT_SECONDARY
                        }),
                    );
                });
            });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut a.settings_open, false, "Percakapan");
            ui.selectable_value(&mut a.settings_open, true, "Koneksi");
            ui.selectable_value(&mut a.skills_open, true, "Skills");
            ui.selectable_value(&mut a.skills_open, false, "Tutup skills");
        });
        ui.add_enabled_ui(!busy, |ui| {
            ui.checkbox(
                &mut a.auto_actions,
                "Boleh mengubah proyek setelah validasi batch",
            );
        });
        egui::Frame::group(ui.style())
            .fill(crate::ui_theme::PANEL_BG)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.label(egui::RichText::new("KONTEKS EDITOR AKTIF").size(10.0).strong().color(crate::ui_theme::TEXT_MUTED));
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Waktu {:.2}s", self.playhead));
                    ui.separator();
                    ui.label(format!("Avatar {}", self.selected_placement + 1));
                    ui.separator();
                    ui.label(format!("Properti {}", self.selected_prop + 1));
                    if let Some(frame) = self.sel_frame { ui.separator(); ui.label(format!("Frame {}", frame + 1)); }
                    if self.pose_mode { ui.separator(); ui.label(egui::RichText::new("Mode Pose").color(crate::ui_theme::ACCENT)); }
                });
                ui.small("Asisten dapat memeriksa proyek, keyframe, gerak, dan membuat perubahan editor yang tervalidasi. Hasil inspeksi ditampilkan sebagai data.");
                if !a.memory.plan.is_empty() {
                    ui.collapsing(format!("Rencana kerja · {} langkah", a.memory.plan.len()), |ui| {
                        for step in &a.memory.plan {
                            let (label, color) = match step.status {
                                anim_studio::ai_context::TaskStatus::Pending => ("Menunggu", crate::ui_theme::TEXT_MUTED),
                                anim_studio::ai_context::TaskStatus::InProgress => ("Berjalan", crate::ui_theme::ACCENT),
                                anim_studio::ai_context::TaskStatus::Completed => ("Selesai", crate::ui_theme::SUCCESS),
                            };
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(label).small().color(color));
                                ui.label(&step.title);
                            });
                        }
                    });
                }
            });
        if a.model.is_empty() {
            ui.small("Buka Pengaturan untuk mengisi koneksi AI.");
        }
        if a.settings_open {
            egui::CollapsingHeader::new("Koneksi API")
                .default_open(true)
                .show(ui, |ui| {
                    let mut changed = false;
                    ui.label(egui::RichText::new("Provider kompatibel OpenAI").small().color(crate::ui_theme::TEXT_SECONDARY));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("Base URL").small().strong());
                    changed|=ui.add(egui::TextEdit::singleline(&mut a.base_url).desired_width(f32::INFINITY).hint_text("https://api.example.com/v1")).changed();
                    ui.label(egui::RichText::new("Model ID").small().strong());
                    changed|=ui.add(egui::TextEdit::singleline(&mut a.model).desired_width(f32::INFINITY).hint_text("model-name")).changed();
                    ui.label(egui::RichText::new("API key").small().strong());
                    changed|=ui.add(egui::TextEdit::singleline(&mut a.api_key).password(true).desired_width(f32::INFINITY).hint_text("Opsional jika endpoint lokal")).changed();
                    if changed{a.config_dirty=Some(std::time::Instant::now());a.config_status="Menyimpan koneksi…".into();ui.ctx().request_repaint_after(std::time::Duration::from_millis(700));}
                    ui.horizontal_wrapped(|ui|{
                        if crate::ui_theme::primary(ui, "Simpan koneksi", true).clicked(){a.config_dirty=Some(std::time::Instant::now());a.flush_config();}
                        if ui.button("Hapus API key").clicked(){a.api_key.clear();a.config_dirty=Some(std::time::Instant::now());a.flush_config();}
                    });
                    ui.label(egui::RichText::new(&a.config_status).small().color(if a.config_status.contains("gagal") { crate::ui_theme::ERROR } else { crate::ui_theme::SUCCESS }));
                    if cfg!(windows){ui.small("API key diproteksi Windows DPAPI untuk akun ini.");}else{ui.small("Konfigurasi lokal hanya dapat dibaca pemilik file (0600); tidak dienkripsi.");}
                });
            egui::CollapsingHeader::new("SOUL.md & AGENTS.md (konteks Hermes-style)").show(ui, |ui| {
                ui.small(
                    "SOUL.md menentukan identitas asisten (global). AGENTS.md aturan khusus proyek ini (per-project > global > bawaan). Keduanya disuntikkan ke system prompt setiap panggilan AI. Simpan untuk mengunci template ke disk.",
                );
                ui.label(
                    egui::RichText::new(format!(
                        "SOUL: {} · AGENTS: {}",
                        anim_studio::ai_context_files::soul_path().display(),
                        anim_studio::ai_context_files::agents_path().display()
                    ))
                    .small()
                    .color(crate::ui_theme::TEXT_MUTED),
                );
                ui.label(egui::RichText::new("SOUL.md").strong().size(11.0));
                ui.add(
                    egui::TextEdit::multiline(&mut a.soul_text)
                        .desired_rows(6)
                        .desired_width(f32::INFINITY)
                        .char_limit(20000),
                );
                ui.label(egui::RichText::new("AGENTS.md").strong().size(11.0));
                ui.add(
                    egui::TextEdit::multiline(&mut a.agents_text)
                        .desired_rows(5)
                        .desired_width(f32::INFINITY)
                        .char_limit(20000),
                );
                if ui.button("Simpan konteks ke disk").clicked() {
                    let r = anim_studio::ai_context_files::save_soul(&a.soul_text)
                        .and_then(|_| anim_studio::ai_context_files::save_agents(&a.agents_text));
                    a.ctx_status = match r {
                        Ok(()) => "SOUL.md & AGENTS.md tersimpan".into(),
                        Err(e) => format!("Gagal menyimpan konteks: {e}"),
                    };
                }
                if !a.ctx_status.is_empty() {
                    ui.label(
                        egui::RichText::new(&a.ctx_status)
                            .small()
                            .color(crate::ui_theme::ACCENT),
                    );
                }
            });
            egui::CollapsingHeader::new("Catatan memori").show(ui, |ui| {
                ui.label(
                    egui::RichText::new("Catatan ini ikut dikirim sebagai konteks ke endpoint AI.")
                        .small()
                        .color(crate::ui_theme::TEXT_MUTED),
                );
                ui.add(
                    egui::TextEdit::multiline(&mut a.memory.notes)
                        .desired_rows(4)
                        .desired_width(f32::INFINITY)
                        .char_limit(8000),
                );
                if ui.button("Simpan catatan").clicked() {
                    a.save();
                }
            });
        }
        if a.skills_open {
            let mut changed = false;
            egui::CollapsingHeader::new("Playbook asisten")
                .default_open(true)
                .show(ui, |ui| {
                    ui.small(
                        "Instruksi kerja lokal, bukan plugin kode. Aktifkan skill yang diperlukan.",
                    );
                    ui.add_enabled_ui(!busy, |ui| {
                        for skill in &mut a.memory.skills {
                            changed |= ui.checkbox(&mut skill.enabled, &skill.name).changed();
                            egui::CollapsingHeader::new(&skill.description)
                                .id_salt(&skill.id)
                                .show(ui, |ui| {
                                    changed |= ui
                                        .add(
                                            egui::TextEdit::singleline(&mut skill.name)
                                                .char_limit(80),
                                        )
                                        .changed();
                                    changed |= ui
                                        .add(
                                            egui::TextEdit::multiline(&mut skill.instructions)
                                                .desired_rows(4)
                                                .char_limit(6000),
                                        )
                                        .changed();
                                });
                        }
                        if a.memory.skills.len() < 20 && ui.button("Tambah skill kustom").clicked()
                        {
                            let mut n = a.memory.skills.len();
                            while a
                                .memory
                                .skills
                                .iter()
                                .any(|s| s.id == format!("custom-{n}"))
                            {
                                n += 1;
                            }
                            a.memory.skills.push(anim_studio::ai_skills::Skill {
                                id: format!("custom-{n}"),
                                name: "Skill baru".into(),
                                description: "Instruksi kustom".into(),
                                instructions: String::new(),
                                enabled: true,
                            });
                            changed = true;
                        }
                    });
                });
            if changed {
                a.save();
            }
        }
        ui.separator();
        ui.label(
            egui::RichText::new("PERCAKAPAN")
                .size(10.0)
                .strong()
                .color(crate::ui_theme::TEXT_MUTED),
        );
        let mut remember = None;
        egui::ScrollArea::vertical()
            .id_salt("assistant_conversation")
            .max_height((ui.available_height()-if a.activity.is_empty(){190.0}else{330.0}).clamp(100.0,360.0))
            .stick_to_bottom(true)
            .show(ui, |ui| {
                if a.memory.messages.is_empty() {
                    egui::Frame::group(ui.style()).fill(crate::ui_theme::PANEL_BG).inner_margin(12.0).show(ui, |ui| {
                        ui.label(egui::RichText::new("Mulai dengan tujuan animasimu").strong());
                        ui.label(egui::RichText::new("Contoh: ‘Buat intro 5 detik, host melambaikan tangan, lalu muncul judul.’").small().color(crate::ui_theme::TEXT_SECONDARY));
                        ui.label(egui::RichText::new("Asisten akan membaca konteks editor dan menjelaskan aksi yang diterapkan.").small().color(crate::ui_theme::TEXT_MUTED));
                    });
                }
                for (i, m) in a.memory.messages.iter().enumerate() {
                    ui.push_id(i, |ui| {
                        let is_user = m.role == "user";
                        egui::Frame::group(ui.style())
                            .fill(if is_user { Color32::from_rgb(31, 48, 73) } else { crate::ui_theme::PANEL_BG })
                            .stroke(Stroke::new(1.0, if is_user { Color32::from_rgb(53, 78, 115) } else { crate::ui_theme::BORDER }))
                            .inner_margin(10.0)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(if is_user { "ANDA" } else if m.content.starts_with("Hasil editor:") { "HASIL EDITOR" } else { "ASISTEN" }).size(9.0).strong().color(if is_user { crate::ui_theme::ACCENT } else { crate::ui_theme::TEXT_MUTED }));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("Salin").clicked() { ui.ctx().copy_text(m.content.clone()); }
                                        if ui.small_button("Simpan ke memori").clicked() { remember = Some(i); }
                                    });
                                });
                                ui.add_space(4.0);
                                ui.add(egui::Label::new(&m.content).wrap().selectable(true));
                            });
                        ui.add_space(5.0);
                    });
                }
            });
        if let Some(i) = remember {
            if let Some(m) = a.memory.messages.get(i) {
                let note = m.content.clone();
                a.memory.notes = format!("{}\n{}", a.memory.notes, note)
                    .chars()
                    .take(8000)
                    .collect();
                a.save();
            }
        }
        if !a.activity.is_empty() {
            let finished = a
                .activity
                .iter()
                .filter(|x| {
                    matches!(
                        x.state,
                        anim_studio::ai_activity::State::Done
                            | anim_studio::ai_activity::State::Failed
                            | anim_studio::ai_activity::State::Cancelled
                    )
                })
                .count();
            let total = a.activity.len();
            let failed = a
                .activity
                .iter()
                .filter(|x| x.state == anim_studio::ai_activity::State::Failed)
                .count();
            egui::Frame::group(ui.style()).fill(crate::ui_theme::PANEL_BG).inner_margin(10.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("AKTIVITAS").size(10.0).strong().color(crate::ui_theme::TEXT_MUTED));
                    ui.label(egui::RichText::new(format!("{finished}/{total}")).small().monospace().color(if failed > 0 { crate::ui_theme::ERROR } else { crate::ui_theme::SUCCESS }));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Salin log").clicked() {
                            ui.ctx().copy_text(serde_json::to_string_pretty(&a.activity).unwrap_or_default());
                        }
                    });
                });
                ui.add(egui::ProgressBar::new(finished as f32 / total.max(1) as f32).desired_height(5.0));
                ui.small("Setiap perubahan editor diterapkan sebagai satu batch tervalidasi. Buka langkah untuk melihat receipt.");
                egui::ScrollArea::vertical().id_salt("agent_activity").max_height(150.0).stick_to_bottom(true).show(ui, |ui| {
                    for (i, item) in a.activity.iter().enumerate() {
                        use anim_studio::ai_activity::State;
                        let (label, color) = match item.state {
                            State::Waiting => ("Antrean", crate::ui_theme::TEXT_MUTED),
                            State::Running => ("Berjalan", crate::ui_theme::ACCENT),
                            State::Done => ("Selesai", crate::ui_theme::SUCCESS),
                            State::Failed => ("Gagal", crate::ui_theme::ERROR),
                            State::Cancelled => ("Dibatalkan", crate::ui_theme::WARNING),
                        };
                        ui.push_id(i, |ui| {
                            egui::CollapsingHeader::new(egui::RichText::new(format!("●  {label}  ·  {}", item.title)).color(color).size(11.0))
                                .show(ui, |ui| {
                                    ui.small(format!("Waktu proses {:.1}s", item.elapsed_ms as f64 / 1000.0));
                                    ui.add(egui::Label::new(&item.detail).wrap().selectable(true));
                                });
                        });
                    }
                });
            });
        }
        if a.receiver.is_some() || a.queued.is_some() {
            egui::Frame::group(ui.style()).fill(crate::ui_theme::PANEL_ACTIVE).inner_margin(10.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(egui::RichText::new(format!("Memproses · putaran {}/12", a.agent_round)).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::ui_theme::danger(ui, "Hentikan", true).clicked() {
                            a.queued = None;
                            for item in &mut a.activity {
                                if matches!(item.state, anim_studio::ai_activity::State::Running | anim_studio::ai_activity::State::Waiting) { item.state = anim_studio::ai_activity::State::Cancelled; }
                            }
                            a.receiver = None;
                            a.agent_config = None;
                            a.message = "Asisten dihentikan. Perubahan yang sudah diterapkan bisa di-Undo.".into();
                        }
                    });
                });
            });
        }
        ui.add_space(5.0);
        let input = ui.add(
            egui::TextEdit::multiline(&mut a.prompt)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .char_limit(16000)
                .hint_text("Jelaskan adegan yang ingin dibuat atau perubahan yang diinginkan…"),
        );
        if a.prompt.trim().is_empty() && !busy {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Coba:")
                        .small()
                        .color(crate::ui_theme::TEXT_MUTED),
                );
                for suggestion in [
                    "Periksa pose aktif",
                    "Buat gerak melambaikan tangan",
                    "Tambah adegan pembuka",
                ] {
                    if ui.small_button(suggestion).clicked() {
                        a.prompt = suggestion.into();
                    }
                }
            });
        }
        let ready = a.receiver.is_none()
            && a.queued.is_none()
            && !a.prompt.trim().is_empty()
            && !a.model.trim().is_empty();
        let mut send = input.has_focus()
            && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));
        let mut scene = false;
        ui.horizontal(|ui| {
            send |= crate::ui_theme::primary(ui, "Kirim ke asisten  ↗", ready).clicked();
            scene = ui
                .add_enabled(
                    ready,
                    egui::Button::new("Buat scene draft")
                        .stroke(Stroke::new(1.0, crate::ui_theme::BORDER)),
                )
                .clicked();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new("Ctrl+Enter untuk kirim")
                        .small()
                        .color(crate::ui_theme::TEXT_MUTED),
                );
            });
        });
        if !connected {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Perlu Base URL dan Model ID untuk mulai.")
                        .small()
                        .color(crate::ui_theme::WARNING),
                );
                if ui.small_button("Atur koneksi").clicked() {
                    a.settings_open = true;
                }
            });
        }
        if !a.message.is_empty() {
            egui::Frame::group(ui.style())
                .fill(
                    if a.message.contains("gagal") || a.message.contains("GAGAL") {
                        Color32::from_rgb(55, 30, 34)
                    } else {
                        crate::ui_theme::PANEL_BG
                    },
                )
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.add(egui::Label::new(&a.message).wrap().selectable(true));
                });
        }
        if ready && (send || scene) {
            match ai_scene::endpoint(&a.base_url) {
                Err(e) => a.message = e,
                Ok(_) => {
                    let cfg = Config {
                        base_url: a.base_url.clone(),
                        model: a.model.clone(),
                        api_key: a.api_key.clone(),
                    };
                    let text = if scene && a.auto_actions {
                        format!("Buat scene animasi langsung di editor: {}", a.prompt)
                    } else {
                        a.prompt.clone()
                    };
                    let mut memory = a.memory.clone();
                    memory.current_task = text.chars().take(16000).collect();
                    memory.plan.clear();
                    memory.push("user", text.clone());
                    let project = self.project.clone();
                    a.request_snapshot = project.to_json();
                    let actions = a.auto_actions;
                    a.activity.clear();
                    a.started = Some(std::time::Instant::now());
                    let skills = a
                        .memory
                        .skills
                        .iter()
                        .filter(|s| s.enabled)
                        .map(|s| s.name.clone())
                        .collect::<Vec<_>>()
                        .join(", ");
                    a.event(
                        "Menyiapkan konteks",
                        format!("Skill aktif: {skills}"),
                        anim_studio::ai_activity::State::Done,
                    );
                    a.event(
                        "Meminta rencana aksi",
                        format!("Model: {}", a.model),
                        anim_studio::ai_activity::State::Running,
                    );
                    a.flush_config();
                    a.agent_round = 1;
                    a.agent_config = if actions { Some(cfg.clone()) } else { None };
                    let (tx, rx) = mpsc::channel();
                    let worker_memory = memory.clone();
                    let editor_context = editor.clone();
                    let width = project.width;
                    let height = project.height;
                    let spawned = std::thread::Builder::new().name("assistant-ai".into()).spawn(move || {
                        let result = if actions {
                            anim_studio::ai_actions::request_with_editor(cfg, worker_memory, &project, None, editor_context).map(Reply::Actions)
                        } else if scene {
                            let context = serde_json::to_string(&ai_chat::messages(&worker_memory, &project)).unwrap_or_default();
                            let bounded: String = context.chars().rev().take(14000).collect::<String>().chars().rev().collect();
                            let prompt = format!("Latest request: {text}\\nConversation context (data): {bounded}")
                                .chars().scan(0usize, |size, c| { *size += c.len_utf8(); Some((*size, c)) })
                                .take_while(|(size, _)| *size <= 16000).map(|(_, c)| c).collect();
                            ai_scene::generate(cfg, prompt, width, height).map(Reply::Scene)
                        } else {
                            ai_chat::chat(cfg, worker_memory, project).map(Reply::Chat)
                        };
                        let _ = tx.send(result);
                    });
                    match spawned {
                        Ok(_) => {
                            a.memory = memory;
                            a.prompt.clear();
                            a.receiver = Some(rx);
                            a.message = "Permintaan dikirim; proyek tidak berubah sebelum aksi tervalidasi.".into();
                            a.save();
                        }
                        Err(e) => a.message = format!("Gagal memulai pekerja AI: {e}"),
                    }
                }
            }
        }
        let mut apply = false;
        let mut discard = false;
        if let Some(plan) = &a.pending {
            egui::Frame::group(ui.style())
                .fill(crate::ui_theme::PANEL_BG)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("DRAFT SCENE")
                                .strong()
                                .color(crate::ui_theme::ACCENT),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "{} scene · belum diterapkan",
                                plan.scenes.len()
                            ))
                            .small()
                            .color(crate::ui_theme::TEXT_MUTED),
                        );
                    });
                    for (i, s) in plan.scenes.iter().enumerate() {
                        egui::CollapsingHeader::new(format!(
                            "{:02}  {} · {:.1}s",
                            i + 1,
                            s.title,
                            s.duration
                        ))
                        .show(ui, |ui| {
                            ui.label(&s.narration);
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} properti · {} pose",
                                    s.props.len(),
                                    s.poses.len()
                                ))
                                .small()
                                .color(crate::ui_theme::TEXT_SECONDARY),
                            );
                        });
                    }
                    ui.horizontal(|ui| {
                        apply = crate::ui_theme::primary(ui, "Terapkan draft", true).clicked();
                        discard = crate::ui_theme::ghost(ui, "Buang", true).clicked();
                    });
                });
        }
        if discard {
            a.pending = None;
        }
        if apply {
            if let Some(plan) = &a.pending {
                match plan.append(&self.project, self.selected_placement) {
                    Ok(project) => {
                        self.project = project;
                        self.dirty_preview = true;
                        self.playing = false;
                        a.pending = None;
                        a.memory.push("assistant","Draft scene diterapkan ke proyek aktif. Simpan proyek untuk menyimpan perubahan.".into());
                        a.save();
                    }
                    Err(e) => a.message = e,
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use anim_studio::ai_actions::{Action, Turn};
    #[test]
    fn read_tools_preserve_editor_focus_and_plan_reaches_memory() {
        let mut studio = Studio::default();
        studio.project.duration = 2.0;
        studio.playhead = 0.5;
        studio.playing = true;
        studio.sel_frame = Some(3);
        let before = studio.project.to_json();
        let t=anim_studio::ai_actions::parse(r#"{"message":"inspect","actions":[{"action":"update_plan","steps":[{"title":"Review motion","status":"in_progress"}]},{"action":"inspect_motion","placement":0,"start":0,"end":1,"samples":5}]}"#).unwrap();
        let receipt = studio.execute_ai_turn(&t).unwrap();
        assert!(receipt.contains("max_sampled_angular_speed_rad_s"));
        assert_eq!(before, studio.project.to_json());
        assert!(studio.playing);
        assert_eq!(studio.sel_frame, Some(3));
        assert_eq!(studio.playhead, 0.5);
        assert_eq!(studio.ai.memory.plan.len(), 1);
        assert_eq!(studio.ai_editor_context()["playhead_seconds"], 0.5);
    }
    #[test]
    fn large_timeline_renders_only_visible_cells_without_history_growth() {
        let mut studio = Studio::default();
        studio.project.anim.insert(
            0,
            (0..7201).map(|i| Key2::new(i as f32 / 30.0, 0)).collect(),
        );
        let ctx = egui::Context::default();
        let mut raw = egui::RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1440.0, 900.0),
        ));
        let mut output = ctx.run_ui(raw.clone(), |ui| studio.timeline_panel(ui));
        output.textures_delta.clear();
        assert!(
            output.shapes.len() < 1500,
            "timeline drew offscreen cells: {}",
            output.shapes.len()
        );
        assert_eq!(studio.project.anim[&0].len(), 7201);
        assert!(studio.workspace.undo.is_empty());
    }
    #[test]
    fn native_editor_commands_and_face_drive_actual_studio_state() {
        use anim_studio::ai_actions::EditorCommand;
        let mut studio = Studio::default();
        let turn = ai_actions_for_test(vec![
            Action::Face {
                placement: 0,
                time: 0.0,
                until: None,
                channels: std::collections::BTreeMap::from([("eye_l".into(), 0.0)]),
                arc: None,
            },
            Action::Editor {
                command: EditorCommand::PoseMode,
                placement: Some(0),
                prop: None,
            },
        ]);
        studio.execute_ai_turn(&turn).unwrap();
        assert!(studio.pose_mode && studio.show_bones);
        assert_eq!(studio.pose.eye_l, 0.0);
        for (command, tab) in [
            (EditorCommand::Avatar, InspTab::Avatar),
            (EditorCommand::Rig, InspTab::Rig),
            (EditorCommand::Bones, InspTab::Tulang),
            (EditorCommand::Script, InspTab::Naskah),
            (EditorCommand::Presets, InspTab::Preset),
        ] {
            studio
                .execute_ai_turn(&ai_actions_for_test(vec![Action::Editor {
                    command,
                    placement: None,
                    prop: None,
                }]))
                .unwrap();
            assert!(studio.insp_tab == tab);
        }
        studio
            .execute_ai_turn(&ai_actions_for_test(vec![
                Action::Editor {
                    command: EditorCommand::SnapOff,
                    placement: None,
                    prop: None,
                },
                Action::Editor {
                    command: EditorCommand::PropertyMaker,
                    placement: None,
                    prop: None,
                },
            ]))
            .unwrap();
        assert!(!studio.snap);
        assert!(studio.prop_maker.open);
    }
    fn ai_actions_for_test(actions: Vec<Action>) -> Turn {
        Turn {
            message: String::new(),
            actions,
        }
    }
    #[test]
    fn queued_actions_expose_running_state_before_commit() {
        use anim_studio::ai_activity::State;
        let mut studio = Studio::default();
        studio.ai.request_snapshot = studio.project.to_json();
        studio.ai.queued = Some(Turn {
            message: String::new(),
            actions: vec![Action::MoveAvatar {
                placement: 0,
                x: 123.0,
                y: 1400.0,
                scale: 1.0,
                flip: false,
                visible: true,
            }],
        });
        studio
            .ai
            .event("Memindahkan avatar", String::new(), State::Waiting);
        let before = studio.project.to_json();
        studio.poll_ai_actions(&egui::Context::default());
        assert_eq!(studio.project.to_json(), before);
        assert_eq!(studio.ai.activity[0].state, State::Running);
        assert!(studio.ai.queued.is_some());
    }
    #[test]
    fn editor_executes_batch_and_native_undo_redo() {
        let mut studio = Studio::default();
        let before = studio.project.to_json();
        let pose = studio.pose;
        let turn = Turn {
            message: String::new(),
            actions: vec![
                Action::MoveAvatar {
                    placement: 0,
                    x: 123.0,
                    y: 1400.0,
                    scale: 1.0,
                    flip: false,
                    visible: true,
                },
                Action::Seek { time: 0.0 },
            ],
        };
        let receipt = studio.execute_ai_turn(&turn).unwrap();
        assert!(receipt.contains("action 1: ok"));
        assert_eq!(studio.project.hero_placements[0].x, 123.0);
        studio.workspace.undo.push((before.clone(), pose));
        studio
            .execute_ai_turn(&Turn {
                message: String::new(),
                actions: vec![Action::Undo],
            })
            .unwrap();
        assert_eq!(studio.project.to_json(), before);
        studio
            .execute_ai_turn(&Turn {
                message: String::new(),
                actions: vec![Action::Redo],
            })
            .unwrap();
        assert_eq!(studio.project.hero_placements[0].x, 123.0);
    }
}
