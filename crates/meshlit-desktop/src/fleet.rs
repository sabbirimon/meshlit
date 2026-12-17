// SPDX-License-Identifier: Apache-2.0
//! Session-only local model selection. Each resident GGUF owns a separate child.
use super::*;
use std::path::Path;
use sysinfo::System;

const MIB: u64 = 1024 * 1024;
const RESERVE: u64 = 1536 * MIB;

fn capacity(cores: usize, total: u64) -> usize {
    (cores / 2)
        .clamp(1, 4)
        .min((total / (2 * 1024 * MIB)).clamp(1, 4) as usize)
}

fn fits(count: usize, slots: usize, free: u64, bytes: u64) -> bool {
    count < slots && bytes.saturating_add(512 * MIB).saturating_add(RESERVE) <= free
}

#[derive(Default)]
pub struct Fleet {
    pub parked: Vec<model::Model>,
    pub path: String,
    pub router: router::Router,
}

impl Desktop {
    pub(super) fn load_file(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
    ) -> Result<(), Box<dyn Error>> {
        let file = path.canonicalize()?;
        if !file.is_file()
            || file
                .extension()
                .is_none_or(|s| !s.eq_ignore_ascii_case("gguf"))
        {
            return Err("Choose a regular GGUF model file.".into());
        }
        let mut magic = [0; 4];
        std::fs::File::open(&file)?.read_exact(&mut magic)?;
        if &magic != b"GGUF" {
            return Err("This file has no GGUF header.".into());
        }
        if self
            .model
            .iter()
            .chain(&self.fleet.parked)
            .any(|m| m.file == file)
        {
            return Err("That model is already loaded.".into());
        }
        let mut system = System::new();
        system.refresh_memory();
        let cores = thread::available_parallelism().map_or(1, usize::from);
        let slots = capacity(cores, system.total_memory());
        let count = self.fleet.parked.len() + usize::from(self.model.is_some());
        if !fits(
            count,
            slots,
            system.available_memory(),
            file.metadata()?.len(),
        ) {
            return Err(format!(
                "Insufficient free RAM or CPU slots. Unload a model first (limit {slots})."
            )
            .into());
        }
        let server = model::files()
            .ok_or("Install the complete desktop bundle.")?
            .0;
        let new = model::Model::start_with_files(server, file)?;
        if let Some(previous) = self.model.take() {
            self.fleet.parked.push(previous);
        }
        self.track_model(ctx, new);
        Ok(())
    }

    pub(super) fn model_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Local models");
        ui.label("Keep several GGUF models ready and switch between them. The limit adapts to CPU count and RAM. Switching starts a fresh conversation.");
        let busy = self.pending.is_some() || self.queued || self.readiness.is_some();
        ui.add_enabled_ui(!busy, |ui| {
            self.fleet.router.controls(ui);
            if let Some(m) = self.model.as_ref() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Selected · {}", m.name()));
                    self.fleet.router.picker(ui, m);
                });
            }
            let mut activate = None;
            let mut unload = None;
            for (i, m) in self.fleet.parked.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(m.name());
                    self.fleet.router.picker(ui, m);
                    if ui.button("Use in chat").clicked() {
                        activate = Some(i);
                    }
                    if ui.button("Unload").clicked() {
                        unload = Some(i);
                    }
                });
            }
            if let Some(i) = unload {
                self.fleet.parked.remove(i);
            }
            if let Some(i) = activate {
                let mut next = self.fleet.parked.remove(i);
                if matches!(next.process.try_wait(), Ok(None)) {
                    self.end_scene();
                    if let Some(active) = self.model.take() {
                        self.fleet.parked.push(active);
                    }
                    self.port = next.port.to_string();
                    self.model_ready = true;
                    self.model = Some(next);
                } else {
                    self.error = Some("That server exited. Load the file again.".into());
                }
            }
            if let Some(path) = ui
                .ctx()
                .input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()))
            {
                self.fleet.path = path.display().to_string();
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.fleet.path)
                    .hint_text("Drop a trusted GGUF here or enter its path")
                    .desired_width(f32::INFINITY),
            );
            if ui.button("Load and select").clicked() {
                let path = PathBuf::from(self.fleet.path.trim());
                match self.load_file(ui.ctx(), &path) {
                    Ok(()) => {
                        self.end_scene();
                        self.fleet.path.clear();
                    }
                    Err(e) => self.error = Some(e.to_string()),
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn admission_limits_concurrent_models() {
        assert_eq!(capacity(2, 16384 * MIB), 1);
        assert_eq!(capacity(16, 4096 * MIB), 2);
        assert!(fits(1, 2, 4096 * MIB, 1024 * MIB));
        assert!(!fits(2, 2, 8192 * MIB, 1024 * MIB));
        assert!(!fits(1, 2, 2500 * MIB, 1024 * MIB));
        assert!(!fits(0, 2, 4096 * MIB, u64::MAX));
    }
}

#[cfg(test)]
mod runtime_checks {
    use super::*;
    use std::time::Duration;

    // Copy the compiled test executable beside the verified packaged runtime and starter.
    // MESHLIT_SECOND_GGUF must refer to a different trusted model.
    #[test]
    #[ignore = "requires a packaged runtime and two real GGUFs"]
    fn switch_resident_models() {
        let ctx = egui::Context::default();
        let room = Room::default();
        let mut app = Desktop {
            port: room.port.clone(),
            room,
            path: Default::default(),
            tab: Tab::Settings,
            artex: Default::default(),
            fleet: Default::default(),
            provider: Default::default(),
            dressed: None,
            portraits: vec![],
            backdrops: vec![],
            scene: None,
            premise: String::new(),
            animation: None,
            approval: None,
            names: VecDeque::new(),
            notice: String::new(),
            rename: String::new(),
            prepare: None,
            model: None,
            model_ready: false,
            queued: false,
            readiness: None,
            bundled: true,
            pins: vec![],
            jump: None,
            history: Default::default(),
            turns: VecDeque::new(),
            draft: String::new(),
            error: None,
            pending: None,
        };
        let second =
            PathBuf::from(std::env::var_os("MESHLIT_SECOND_GGUF").expect("provide second model"));
        let ready = |app: &mut Desktop| {
            assert!(app
                .readiness
                .take()
                .unwrap()
                .recv_timeout(Duration::from_secs(90))
                .unwrap());
            app.model_ready = true;
        };
        let ask = |app: &Desktop| {
            let m = app.model.as_ref().unwrap();
            assert_eq!(app.port, m.port.to_string());
            let answer = Chat::new(&app.port)
                .unwrap()
                .ask_authenticated(
                    "What is 2+2? Respond briefly.",
                    &app.room.persona(),
                    Some(&m.key),
                )
                .unwrap();
            assert!(!answer.trim().is_empty());
            println!("{} replied: {}", m.name(), answer);
        };
        app.start_model(&ctx).unwrap();
        ready(&mut app);
        let original = app.model.as_ref().unwrap().process.id();
        ask(&app);
        app.load_file(&ctx, &second).unwrap();
        ready(&mut app);
        assert_eq!(app.fleet.parked.len(), 1);
        let first = &app.fleet.parked[0];
        let expected = (first.port.to_string(), Some(first.key.clone()));
        app.fleet
            .router
            .roles
            .insert(first.file.clone(), router::Role::Code);
        assert_eq!(app.destination("debug python").unwrap(), expected);
        assert_eq!(app.destination("hello").unwrap().0, app.port);
        assert!(app.load_file(&ctx, &second).is_err());
        ask(&app);
        app.turns
            .push_back(("prior prompt".into(), "prior reply".into()));
        let frame = |app: &mut Desktop, events| {
            ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| app.model_panel(ui));
                },
            )
        };
        let panel = frame(&mut app, vec![]);
        let pos = panel
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::epaint::Shape::Text(t) if t.galley.text() == "Use in chat" => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .expect("parked model switch");
        for pressed in [true, false] {
            frame(
                &mut app,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
        assert!(app.turns.is_empty());
        assert_eq!(app.model.as_ref().unwrap().process.id(), original);
        assert!(app.fleet.parked[0].process.try_wait().unwrap().is_none());
        ask(&app);
    }
}
