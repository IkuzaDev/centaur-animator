use super::*;
impl eframe::App for Studio {
    fn ui(&mut self, root: &mut egui::Ui, _f: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        let ctx = &ctx;
        self.workspace.history_restored = false;
        let first_snapshot = self.workspace.observed.is_empty();
        let may_edit = first_snapshot
            || self.ai.has_queued_actions()
            || self.dub.job.is_some()
            || ctx.input(|i| {
                i.pointer.any_down()
                    || i.events
                        .iter()
                        .any(|e| !matches!(e, egui::Event::PointerMoved(_)))
            });
        let before = if first_snapshot {
            self.project.to_json()
        } else {
            std::mem::take(&mut self.workspace.observed)
        };
        self.workspace.unsaved = before != self.workspace.saved;
        let pose_before = self.pose;
        self.poll_ai_actions(ctx);
        self.poll_dub(ctx);
        let pose_before_json = serde_json::to_string(&self.pose).unwrap_or_default();
        let history_action = ctx.input(|i| {
            i.modifiers.command && (i.key_pressed(egui::Key::Z) || i.key_pressed(egui::Key::Y))
        });
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            self.save_project(ctx.input(|i| i.modifiers.shift));
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::O)) {
            self.workspace.confirm_open = true;
        }
        if history_action && !self.prop_maker.open && !ctx.egui_wants_keyboard_input() {
            self.restore_history(ctx.input(|i| i.modifiers.shift || i.key_pressed(egui::Key::Y)));
        }
        if !self.prop_maker.open
            && !ctx.egui_wants_keyboard_input()
            && ctx.input(|i| i.key_pressed(egui::Key::Space))
        {
            self.playing = !self.playing;
        }
        if !self.audio_started {
            self.audio_started = true;
            if let Err(e) = self.audio_preview.start() {
                self.status = e;
            }
        }
        let audio = self
            .project
            .audio_file
            .as_deref()
            .or(self.audio_path.as_deref());
        let preview_keys = self
            .project
            .anim
            .get(&self.selected_placement)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let end = ui_flipbook::playback_end(preview_keys, self.project.fps);
        let bounded =
            ui_flipbook::bounded_head(preview_keys, self.project.fps, self.playhead, self.playing);
        if bounded != self.playhead {
            self.playhead = bounded;
            self.dirty_preview = true;
        }
        if end <= 0.0 {
            self.playing = false;
        }
        let voice_gain = if self.project.voice_stabilize {
            self.project.voice_volume.min(0.9)
        } else {
            self.project.voice_volume
        };
        let head = self.audio_preview.tick_with_volume(
            audio,
            self.playing && self.job.is_none(),
            self.playhead,
            end,
            voice_gain,
        );
        let head = ui_flipbook::bounded_head(preview_keys, self.project.fps, head, self.playing);
        if (head - self.playhead).abs() > 0.00001 {
            self.playhead = head;
            self.dirty_preview = true;
        }
        if self.playing {
            ctx.request_repaint();
        }
        self.pump_job(ctx);
        self.refresh_preview(ctx);
        let _ = &ctx;
        egui::Panel::top("menubar").show(root, |ui| {
            self.workspace_bar(ui);
        });
        egui::Panel::bottom("timeline")
            .resizable(true)
            .default_size(360.0)
            .show(root, |ui| {
                self.status_strip(ui);
                ui.separator();
                self.timeline_panel(ui);
                let mut c = ui_tracks::Ctx {
                    project: &mut self.project,
                    playhead: &mut self.playhead,
                    selected_music: &mut self.audio_tracks_ui.focus_index,
                    dirty: &mut self.dirty_preview,
                    popup: self.track_popup.take(),
                };
                if ui_tracks::draw(ui, &mut c) {
                    self.workspace.unsaved = true;
                }
                self.track_popup = c.popup;
            });
        egui::Panel::bottom("statusbar")
            .resizable(false)
            .default_size(24.0)
            .show(root, |ui| {
                self.status_bar(ui);
            });
        egui::Panel::left("library")
            .resizable(true)
            .default_size(230.0)
            .min_size(200.0)
            .max_size(300.0)
            .show(root, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.library(ui));
            });
        egui::Panel::right("inspector")
            .resizable(true)
            .default_size(320.0)
            .min_size(280.0)
            .max_size(520.0)
            .show(root, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.inspector(ui));
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ui_theme::BACKGROUND)
                    .inner_margin(8.0),
            )
            .show(root, |ui| {
                let mut dirty = false;
                let tex = self.preview.as_ref();
                let mut selh = Some(self.selected_placement);
                let mut selp = Some(self.selected_prop);
                let mut selb = self.sel_part;
                let mut status = std::mem::take(&mut self.status);
                let t = self.playhead;
                {
                    let mut c = ui_parts::PartStage {
                        project: &mut self.project,
                        texture: tex,
                        selected_hero: &mut selh,
                        selected_prop: &mut selp,
                        selected_bone: &mut selb,
                        status: &mut status,
                        dirty: &mut dirty,
                        show_handles: self.show_handles,
                        show_bones: self.show_bones,
                        pose_mode: self.pose_mode,
                        joint_move: self.joint_move,
                        snap: self.snap,
                        t,
                    };
                    ui_parts::draw(ui, &mut c);
                }
                self.status = status;
                self.sel_part = selb;
                if let Some(i) = selh {
                    self.selected_placement = i;
                }
                if let Some(i) = selp {
                    self.selected_prop = i;
                }
                if dirty {
                    self.playing = false;
                }
                if dirty {
                    self.dirty_preview = true;
                }
                ui.separator();
                ui.label(RichText::new(&self.status).size(11.0).weak());
            });
        self.audio_preview.sync(
            self.project
                .audio_file
                .as_deref()
                .or(self.audio_path.as_deref()),
            self.playing && self.job.is_none(),
            self.playhead,
            end,
        );
        self.property_maker(ctx);
        self.workspace_dialogs(ctx);
        let after = if may_edit || self.workspace.history_restored {
            Some(self.project.to_json())
        } else {
            None
        };
        let project_changed = after.as_ref().is_some_and(|after| *after != before);
        if project_changed {
            self.dirty_preview = true;
            ctx.request_repaint();
        }
        let pointer_down = ctx.input(|i| i.pointer.any_down());
        if !history_action
            && !self.workspace.history_restored
            && (project_changed
                || pose_before_json != serde_json::to_string(&self.pose).unwrap_or_default())
        {
            if !pointer_down || !self.workspace.dragging {
                self.workspace.undo.push((before.clone(), pose_before));
                self.workspace.dragging = pointer_down;
                if self.workspace.undo.len() > 64 {
                    self.workspace.undo.remove(0);
                }
                self.workspace.redo.clear();
            }
        }
        self.workspace.observed = after.unwrap_or(before);
        let mut history_bytes = self
            .workspace
            .undo
            .iter()
            .map(|(s, _)| s.len())
            .sum::<usize>();
        while history_bytes > 32 * 1024 * 1024 && self.workspace.undo.len() > 1 {
            history_bytes -= self.workspace.undo.remove(0).0.len();
        }
        if !pointer_down {
            self.workspace.dragging = false;
        }
        if self.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
    }
}
impl Studio {
    pub(super) fn timeline_panel(&mut self, ui: &mut egui::Ui) {
        if self.project.hero_placements.is_empty() {
            ui.label("Tambahkan hero untuk mulai membuat animasi.");
            return;
        }
        let pi = self.selected_placement;
        let presets: Vec<Pose> = self
            .current_hero()
            .map(|h| h.expressions.iter().map(Pose::from_expression).collect())
            .unwrap_or_default();
        let preset_of = move |i: usize| presets.get(i).copied().unwrap_or_default();
        let expr_names: Vec<String> = self
            .current_hero()
            .map(|h| h.expressions.iter().map(|e| e.name.clone()).collect())
            .unwrap_or_default();
        let live = self.pose;
        let mut status = std::mem::take(&mut self.status);
        let mut playing = self.playing;
        let mut head = self.playhead;
        let mut sel = self.sel_frame;
        let mut dirty = false;
        let dur = self
            .project
            .script
            .duration()
            .max(self.project.duration)
            .max(1.0);
        {
            let sk_snapshot = self
                .project
                .hero_placements
                .get(pi)
                .and_then(|pl| self.project.heroes.get(pl.hero_index))
                .map(|h| h.skeleton.clone());
            let position = anim_studio::anim::placement_at(&self.project, pi, self.playhead)
                .map(|pl| [pl.x, pl.y]);
            let keys = self.project.anim.entry(pi).or_default();
            let mut c = ui_flipbook::Ctx {
                position,
                skeleton: sk_snapshot.as_ref(),
                keys,
                playhead: &mut head,
                playing: &mut playing,
                fps: self.project.fps,
                duration: dur,
                selected: &mut sel,
                status: &mut status,
                live_pose: &live,
                preset_of: &preset_of,
                expression_names: &expr_names,
                dirty: &mut dirty,
            };
            ui_flipbook::draw(ui, &mut c);
        }
        self.status = status;
        self.playing = playing;
        if (head - self.playhead).abs() > 1e-6 {
            self.playhead = head;
            dirty = true;
        }
        let selection_changed = self.sel_frame != sel;
        self.sel_frame = sel;
        if !self.playing && (dirty || selection_changed) {
            self.load_timeline_pose();
        }
        if dirty {
            self.dirty_preview = true;
        }
    }
}

