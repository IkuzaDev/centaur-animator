use super::*;
use anim_studio::dub::{self, Event};
pub struct Panel {
    pub(super) job: Option<dub::Job>,
    snapshot: String,
    message: String,
    progress: Option<(usize, usize)>,
    voices: Vec<anim_studio::dub_voices::Voice>,
    locale: String,
    query: String,
    catalog: Option<std::sync::mpsc::Receiver<Result<Vec<anim_studio::dub_voices::Voice>, String>>>,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            job: None,
            snapshot: String::new(),
            message: String::new(),
            progress: None,
            voices: anim_studio::dub_voices::bundled(),
            locale: String::new(),
            query: String::new(),
            catalog: None,
        }
    }
}
impl Studio {
    pub(super) fn start_dub(&mut self) -> Result<(), String> {
        if self.dub.job.is_some() {
            return Err("Auto dub sedang berjalan".into());
        }
        dub::clips(&self.project)?;
        self.dub.snapshot = self.project.to_json();
        self.dub.progress = None;
        self.dub.message = "Memeriksa Edge TTS…".into();
        self.dub.job = Some(dub::start(self.project.clone())?);
        Ok(())
    }
    pub(super) fn poll_dub(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.dub.catalog {
            match rx.try_recv() {
                Ok(result) => {
                    self.dub.catalog = None;
                    match result {
                        Ok(voices) => {
                            self.dub.message =
                                format!("Katalog diperbarui: {} suara", voices.len());
                            self.dub.voices = voices;
                        }
                        Err(e) => {
                            self.dub.message = format!(
                                "Pembaruan katalog gagal; katalog bawaan tetap tersedia: {e}"
                            )
                        }
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.dub.catalog = None;
                    self.dub.message =
                        "Worker katalog berhenti; katalog bawaan tetap tersedia".into();
                }
                Err(_) => {}
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if self.dub.job.is_none() {
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(80));
        loop {
            let event = self.dub.job.as_ref().and_then(|j| j.poll());
            let Some(event) = event else { break };
            match event {
                Event::Progress(done, total, label) => {
                    self.dub.progress = Some((done, total));
                    self.dub.message = format!("{label} · {done}/{total}");
                }
                Event::Done(output) => {
                    self.dub.job = None;
                    self.dub.progress = None;
                    if self.project.to_json() != self.dub.snapshot {
                        output.discard();
                        self.dub.message="Proyek berubah saat dub dibuat; hasil lama dibatalkan. Buat dub lagi dari naskah terbaru.".into();
                        break;
                    }
                    self.project.envelope = output.envelope;
                    for (line, dur) in output.line_durations {
                        if let Some(l) = self.project.script.lines.get_mut(line) {
                            l.dur = dur;
                        }
                    }
                    self.project.audio_file = Some(output.audio.to_string_lossy().into());
                    self.audio_path = self.project.audio_file.clone();
                    self.dirty_preview = true;
                    self.dub.message = format!(
                        "Dub {} scene siap; audio MP4 dan lipsync terpasang",
                        output.scenes
                    );
                    self.status = self.dub.message.clone();
                    ctx.request_repaint();
                    break;
                }
                Event::Failed(e) => {
                    self.dub.job = None;
                    self.dub.progress = None;
                    self.dub.message = format!("Auto dub gagal: {e}");
                    self.status = self.dub.message.clone();
                    break;
                }
                Event::Cancelled => {
                    self.dub.job = None;
                    self.dub.progress = None;
                    self.dub.message = "Auto dub dibatalkan; audio lama dipertahankan".into();
                    break;
                }
            }
        }
    }
    pub(super) fn dub_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Auto Dub · Edge TTS");
        ui.checkbox(&mut self.audio_preview.muted, "Bisukan preview");
        if let Some(error) = self.audio_preview.error() {
            ui.label(format!("Audio preview: {error}"));
        }
        let busy = self.dub.job.is_some();
        ui.add_enabled_ui(!busy, |ui| {
            let locales: std::collections::BTreeSet<_> =
                self.dub.voices.iter().map(|v| v.locale.clone()).collect();
            ui.label(format!(
                "{} suara · {} bahasa/locale",
                self.dub.voices.len(),
                locales.len()
            ));
            egui::ComboBox::from_id_salt("dub_locale")
                .selected_text(if self.dub.locale.is_empty() {
                    "Semua bahasa"
                } else {
                    &self.dub.locale
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.dub.locale, String::new(), "Semua bahasa");
                    for locale in locales {
                        ui.selectable_value(&mut self.dub.locale, locale.clone(), locale);
                    }
                });
            ui.add(
                egui::TextEdit::singleline(&mut self.dub.query)
                    .hint_text("Cari suara / locale / gender")
                    .char_limit(120)
                    .desired_width(230.0),
            );
            let filtered = anim_studio::dub_voices::matching(
                &self.dub.voices,
                &self.dub.locale,
                &self.dub.query,
            );
            egui::ComboBox::from_id_salt("dub_voice")
                .selected_text(&self.project.dub.voice)
                .height(240.0)
                .show_ui(ui, |ui| {
                    for voice in &filtered {
                        ui.selectable_value(
                            &mut self.project.dub.voice,
                            voice.name.clone(),
                            format!("{} · {}", voice.name, voice.gender),
                        );
                    }
                });
            ui.small(format!(
                "{} hasil; mengganti filter tidak mengganti suara terpilih",
                filtered.len()
            ));
            if ui
                .add_enabled(
                    self.dub.catalog.is_none(),
                    egui::Button::new("Perbarui katalog online"),
                )
                .clicked()
            {
                let (tx, rx) = std::sync::mpsc::channel();
                match std::thread::Builder::new()
                    .name("edge-voices".into())
                    .spawn(move || {
                        let _ = tx.send(anim_studio::dub_voices::refresh());
                    }) {
                    Ok(_) => {
                        self.dub.catalog = Some(rx);
                        self.dub.message = "Memuat katalog Edge TTS…".into();
                    }
                    Err(e) => self.dub.message = e.to_string(),
                }
            }
            ui.horizontal(|ui| {
                ui.label("Voice ID");
                ui.add(
                    egui::TextEdit::singleline(&mut self.project.dub.voice)
                        .char_limit(120)
                        .desired_width(170.0),
                );
            });
            ui.add(egui::Slider::new(&mut self.project.dub.rate, -50..=100).text("kecepatan %"));
            ui.add(egui::Slider::new(&mut self.project.dub.pitch, -100..=100).text("pitch Hz"));
            ui.add(egui::Slider::new(&mut self.project.dub.volume, -100..=100).text("volume %"));
            ui.checkbox(
                &mut self.project.dub.fit_scene,
                "Sesuaikan audio panjang ke durasi scene",
            );
        });
        let mut generate = false;
        ui.horizontal_wrapped(|ui| {
            generate = ui
                .add_enabled(!busy, egui::Button::new("Buat dub + lipsync"))
                .clicked();
            if busy && ui.button("Batalkan dub").clicked() {
                if let Some(j) = &self.dub.job {
                    j.cancel();
                }
            }
            if ui
                .add_enabled(
                    !busy && self.project.audio_file.is_some(),
                    egui::Button::new("Simpan WAV dub"),
                )
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new().set_file_name("dub.wav").save_file() {
                    if let Some(source) = &self.project.audio_file {
                        if std::path::Path::new(source) != path {
                            self.dub.message = match std::fs::copy(source, &path) {
                                Ok(_) => format!("Audio disalin ke {}", path.display()),
                                Err(e) => format!("Simpan audio gagal: {e}"),
                            };
                        }
                    }
                }
            }
        });
        if generate {
            match self.start_dub() {
                Ok(()) => {
                    self.playhead = 0.0;
                    self.dirty_preview = true;
                    self.playing = true;
                }
                Err(e) => self.dub.message = e,
            }
        }
        if let Some((d, t)) = self.dub.progress {
            ui.add(egui::ProgressBar::new(d as f32 / t.max(1) as f32).show_percentage());
        }
        if !self.dub.message.is_empty() {
            ui.label(&self.dub.message);
        }
        ui.small("Membaca kolom ucap; jika kosong memakai teks naskah. Suara dibuat online per scene. Timing animasi tetap; audio pendek diisi hening. Audio otomatis terpasang ke preview dan MP4. Putar/Jeda mengikuti playhead realtime; pembuatan suara online tetap menunggu Edge TTS.");
        ui.collapsing("Edge TTS native Rust",|ui|{ui.small("Langsung terhubung ke layanan Edge TTS online. Tidak perlu Python, pip, FFmpeg, atau API key AI. Ekspor video dan pemrosesan audio berjalan di dalam aplikasi.");});
    }
}
