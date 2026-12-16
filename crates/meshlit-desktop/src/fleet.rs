// SPDX-License-Identifier: Apache-2.0
//! Session-only local model selection. Each resident GGUF owns a separate child.
use super::*;
use std::path::Path;
use std::{
    collections::HashMap,
    time::{Duration, Instant, SystemTime},
};
use sysinfo::System;

struct Sleeping {
    path: PathBuf,
    role: router::Role,
    stamp: (u64, SystemTime),
}
fn stamp(file: &Path) -> std::io::Result<(u64, SystemTime)> {
    let meta = file.metadata()?;
    Ok((meta.len(), meta.modified()?))
}

const MIB: u64 = 1024 * 1024;
const RESERVE: u64 = 1536 * MIB;

fn capacity(cores: usize, total: u64) -> usize {
    (cores / 2)
        .clamp(1, 4)
        .min((total / (2 * 1024 * MIB)).clamp(1, 4) as usize)
}

fn available_for_load(system: &System) -> u64 {
    // sysinfo 0.33 subtracts compressed pages from the macOS free + inactive
    // pool even though those pages already contribute to used_memory.
    // Include reclaimable memory only under normal system pressure.
    #[cfg(target_os = "macos")]
    {
        let normal = Command::new("/usr/sbin/sysctl")
            .args(["-n", "kern.memorystatus_vm_pressure_level"])
            .output()
            .is_ok_and(|r| r.status.success() && r.stdout == b"1\n");
        if normal {
            return system.total_memory().saturating_sub(system.used_memory());
        }
        return system.free_memory();
    }
    #[cfg(not(target_os = "macos"))]
    system.available_memory()
}

fn fits(count: usize, slots: usize, free: u64, bytes: u64) -> bool {
    count < slots && bytes.saturating_add(512 * MIB).saturating_add(RESERVE) <= free
}

#[derive(Default)]
pub struct Fleet {
    pub used: HashMap<PathBuf, Instant>,
    sleeping: Vec<Sleeping>,
    idle_minutes: u32,
    restoring: Option<model::Model>,
    last_check: Option<Instant>,
    pub parked: Vec<model::Model>,
    pub path: String,
    pub router: router::Router,
}

impl Fleet {
    pub(super) fn has_sleeping(&self) -> bool {
        !self.sleeping.is_empty()
    }
}
impl Desktop {
    // Wake only a previously admitted file with unchanged metadata. The
    // selected model stays alive while the specialist becomes ready.
    pub(super) fn wake_role(
        &mut self,
        ctx: &egui::Context,
        role: router::Role,
    ) -> Result<bool, Box<dyn Error>> {
        if self.fleet.idle_minutes == 0
            || (role == router::Role::Adult && !self.room.adult_conversation())
        {
            return Ok(false);
        }
        let Some(saved) = self.fleet.sleeping.iter().find(|m| m.role == role) else {
            return Ok(false);
        };
        if saved.path.canonicalize()? != saved.path || stamp(&saved.path)? != saved.stamp {
            return Err("The idle model changed on disk. Load the file manually.".into());
        }
        let path = saved.path.clone();
        self.load_file(ctx, &path)?;
        self.fleet.restoring = self.fleet.parked.pop();
        self.fleet.router.status = "Waking an idle model…".into();
        Ok(true)
    }
    pub(super) fn finish_wake(&mut self) {
        if let Some(m) = self.fleet.restoring.take() {
            if let Some(woken) = self.model.replace(m) {
                self.fleet.parked.push(woken);
            }
            self.model_ready = true;
            self.port = self.model.as_ref().unwrap().port.to_string();
        }
    }
    pub(super) fn release_idle(&mut self) {
        let fleet = &mut self.fleet;
        let minutes = fleet.idle_minutes;
        if minutes == 0
            || self.pending.is_some()
            || self.readiness.is_some()
            || self.queued
            || self.approval.is_some()
        {
            return;
        }
        let now = Instant::now();
        if fleet
            .last_check
            .is_some_and(|t| now.duration_since(t) < Duration::from_secs(5))
        {
            return;
        }
        fleet.last_check = Some(now);
        let limit = Duration::from_secs(60 * u64::from(minutes));
        fleet.parked.retain(|m| {
            let used = fleet.used.entry(m.file.clone()).or_insert(now);
            if now.duration_since(*used) < limit || fleet.sleeping.len() >= 16 {
                return true;
            }
            let stamp = m.loaded_stamp;
            fleet.sleeping.push(Sleeping {
                path: m.file.clone(),
                role: fleet.router.role(m),
                stamp,
            });
            fleet.used.remove(&m.file);
            false
        });
    }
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
        let available = available_for_load(&system);
        let bytes = file.metadata()?.len();
        if !fits(count, slots, available, bytes) {
            let need = bytes
                .saturating_add(512 * MIB)
                .saturating_add(RESERVE)
                .div_ceil(MIB);
            let free = available / MIB;
            return Err(format!(
                "Models {count}/{slots} · {free} MiB available, {need} MiB required including reserve. Unload a model or free memory."
            )
            .into());
        }
        let server = model::files()
            .ok_or("Install the complete desktop bundle.")?
            .0;
        let new = model::Model::start_with_files(server, file)?;
        self.fleet.sleeping.retain(|m| m.path != new.file);
        self.fleet.used.insert(new.file.clone(), Instant::now());
        if let Some(previous) = self.model.take() {
            self.fleet
                .used
                .insert(previous.file.clone(), Instant::now());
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
            ui.horizontal_wrapped(|ui|{
                ui.label("Unload idle background models");
                for (minutes,label) in [(0,"Never"),(5,"5 min"),(15,"15 min"),(30,"30 min")]{
                    ui.selectable_value(&mut self.fleet.idle_minutes,minutes,label);
                }
            });
            if self.fleet.idle_minutes==0 { self.fleet.sleeping.clear(); }
            else {
                ui.weak("Auto can reload an idle specialist when its role is needed. The selected model stays ready. Set Never to forget idle paths.");
                self.fleet.sleeping.retain(|m|ui.horizontal_wrapped(|ui|{
                    ui.label(format!("Idle · {:?} · {}",m.role,m.path.file_name().unwrap_or_default().to_string_lossy()));
                    !ui.button("Forget").clicked()
                }).inner);
            }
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
                let m=self.fleet.parked.remove(i);
                self.fleet.used.remove(&m.file);
            }
            if let Some(i) = activate {
                let mut next = self.fleet.parked.remove(i);
                if matches!(next.process.try_wait(), Ok(None)) {
                    self.end_scene();
                    if let Some(active) = self.model.take() {
                        self.fleet.used.insert(active.file.clone(),Instant::now());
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
            pairing: Default::default(),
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
        app.fleet.router.complete();
        assert_eq!(app.destination("make it faster").unwrap(), expected);
        assert_eq!(app.destination("hello").unwrap().0, app.port);
        app.fleet.idle_minutes = 5;
        let path = app.fleet.parked[0].file.clone();
        app.fleet
            .used
            .insert(path.clone(), Instant::now() - Duration::from_secs(360));
        app.queued = true;
        app.release_idle();
        assert_eq!(app.fleet.parked.len(), 1);
        app.queued = false;
        app.release_idle();
        assert!(app.fleet.parked.is_empty());
        assert_eq!(app.fleet.sleeping.len(), 1);
        let active = app.model.as_ref().unwrap().process.id();
        assert!(app.plan_route(&ctx, "debug python").unwrap());
        ready(&mut app);
        app.finish_wake();
        assert_eq!(app.model.as_ref().unwrap().process.id(), active);
        assert!(app.fleet.sleeping.is_empty());
        assert_eq!(app.fleet.parked[0].file, path);
        let reloaded = app.fleet.parked[0].process.id();
        assert_ne!(original, reloaded);
        assert_eq!(
            app.destination("debug python").unwrap().0,
            app.fleet.parked[0].port.to_string()
        );
        app.fleet.router.reset();
        app.fleet.router.semantic = true;
        assert!(app
            .plan_route(
                &ctx,
                "My web page throws a TypeError on click. How do I fix the handler?"
            )
            .unwrap());
        for _ in 0..110 {
            if !app.fleet.router.waiting() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(
            app.destination("My web page throws a TypeError on click. How do I fix the handler?")
                .unwrap()
                .0,
            app.fleet.parked[0].port.to_string()
        );
        assert!(app.fleet.router.status.starts_with("Local model"));
        println!("Decision: {}", app.fleet.router.status);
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
        assert_eq!(app.model.as_ref().unwrap().process.id(), reloaded);
        assert!(app.fleet.parked[0].process.try_wait().unwrap().is_none());
        ask(&app);
    }
}
