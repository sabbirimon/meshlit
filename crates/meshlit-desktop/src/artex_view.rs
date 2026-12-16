// SPDX-License-Identifier: Apache-2.0
use crate::artex::{self, Report, LEVELS};
use eframe::egui;
#[derive(Default)]
pub struct Review {
    path: String,
    report: Option<Report>,
    error: String,
    filter: String,
    level: String,
    page: usize,
    reply: String,
    pending: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    reviewer: String,
}
impl Review {
    fn open(&mut self) {
        self.reply.clear();
        self.pending = None;
        self.report = None;
        self.filter.clear();
        self.level.clear();
        self.page = 0;
        self.error.clear();
        match artex::load(std::path::Path::new(self.path.trim())) {
            Ok(r) => self.report = Some(r),
            Err(e) => self.error = e,
        }
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        provider: &crate::advisor::Provider,
        agent: &crate::room::Species,
        available: bool,
    ) -> Option<String> {
        ui.heading("ARTEX findings");
        ui.label("Drop an exported JSON report here or enter its local path. Findings and verification labels come from the report.");
        if let Some(p) = ui
            .ctx()
            .input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()))
        {
            self.path = p.to_string_lossy().into();
            self.open();
        }
        ui.horizontal_wrapped(|ui| {
            let input =
                ui.add(egui::TextEdit::singleline(&mut self.path).hint_text("Report file path"));
            if ui.button("Open report").clicked()
                || (input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            {
                self.open();
            }
            if ui.button("Clear").clicked() {
                *self = Self::default();
            }
        });
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
        let report = self.report.as_ref()?;
        ui.strong(&report.overview);
        ui.label("The reviewer receives totals only. Report text, file paths and chat history stay on this device.");
        if ui
            .add_enabled(
                available,
                egui::Button::new("Draft local review in a fresh chat"),
            )
            .clicked()
        {
            return Some(crate::advisor::question(&report.overview));
        }
        if !available {
            ui.weak("Finish the current reply or clear your draft first.");
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => {
                    self.reply = result.unwrap_or_else(|error| error);
                    self.pending = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.error = "Review interrupted.".into();
                }
                Err(_) => {
                    ui.spinner();
                    ui.label("Waiting for the provider…");
                }
            }
        } else if let Some(target) = provider.destination() {
            ui.label(&target);
            if ui.button("Send counts for cloud review").clicked() {
                self.reply.clear();
                self.reviewer = format!("{} · {target}", agent.name);
                match provider.submit(ui.ctx().clone(), report.overview.clone(), agent.voice) {
                    Ok(rx) => self.pending = Some(rx),
                    Err(error) => self.error = error,
                }
            }
        } else {
            ui.weak("Configure an optional HTTPS reviewer in Settings.");
        }
        if !self.reply.is_empty() {
            ui.strong(&self.reviewer);
            ui.label(&self.reply);
        }
        ui.separator();
        if ui.button("Copy counts only").clicked() {
            ui.ctx().copy_text(report.overview.clone());
        }
        if ui
            .add(
                egui::TextEdit::singleline(&mut self.filter)
                    .hint_text("Search titles, status and summaries"),
            )
            .changed()
        {
            self.page = 0;
        }
        ui.horizontal_wrapped(|ui| {
            for s in std::iter::once("").chain(LEVELS) {
                if ui
                    .selectable_value(
                        &mut self.level,
                        s.into(),
                        if s.is_empty() { "All" } else { s },
                    )
                    .changed()
                {
                    self.page = 0;
                }
            }
        });
        let q = self.filter.to_lowercase();
        let matches: Vec<_> = report
            .findings
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                (self.level.is_empty() || self.level == f.severity)
                    && [&f.title, &f.summary, &f.status, &f.verification]
                        .iter()
                        .any(|s| s.to_lowercase().contains(&q))
            })
            .collect();
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{} matching findings", matches.len()));
            if ui
                .add_enabled(self.page > 0, egui::Button::new("Previous"))
                .clicked()
            {
                self.page -= 1;
            }
            if ui
                .add_enabled(
                    (self.page + 1) * 25 < matches.len(),
                    egui::Button::new("Next"),
                )
                .clicked()
            {
                self.page += 1;
            }
        });
        for (i, f) in matches.into_iter().skip(self.page * 25).take(25) {
            egui::CollapsingHeader::new(format!("{} · {}", f.severity, f.title))
                .id_salt(i)
                .show(ui, |ui| {
                    if !f.status.is_empty() {
                        ui.label(format!("Reported status: {}", f.status));
                    }
                    if !f.verification.is_empty() {
                        ui.label(format!("Reported verification: {}", f.verification));
                    }
                    ui.label(&f.summary);
                });
        }
        None
    }
}
