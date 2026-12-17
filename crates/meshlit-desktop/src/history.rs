// SPDX-License-Identifier: Apache-2.0
//! Only normal conversations cross the filesystem boundary.
use super::*;
use crate::sealed::{Session, FAILURE, TIMEOUT};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, BufRead, BufReader},
    path::Path,
    time::{Instant, SystemTime},
};
use zeroize::Zeroize;

#[derive(Default)]
pub(super) struct History {
    saved: VecDeque<Summary>,
    pub(super) active: Option<usize>,
    read_error: bool,
    private: Option<Session>,
}

struct Summary {
    path: PathBuf,
    title: String,
    modified: SystemTime,
}

#[derive(Serialize, Deserialize)]
struct Thread {
    turns: VecDeque<Turn>,
    names: VecDeque<String>,
    #[serde(default)]
    pins: Vec<usize>,
}

impl History {
    // Scan only the title line on startup. Open at most one page of turns on demand.
    pub(super) fn load(path: &Path) -> Self {
        let mut history = Self::default();
        let directory = match fs::read_dir(path.with_file_name("chat-history")) {
            Ok(files) => files,
            Err(e) => {
                history.read_error = e.kind() != io::ErrorKind::NotFound;
                return history;
            }
        };
        for entry in directory.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|ext| ext != "jsonl")
                || !entry.file_type().is_ok_and(|t| t.is_file())
            {
                continue;
            }
            let read = || -> io::Result<Summary> {
                let file = fs::File::open(&path)?;
                let modified = file.metadata()?.modified()?;
                let mut title = String::new();
                BufReader::new(file).take(1024).read_line(&mut title)?;
                Ok(Summary {
                    path,
                    modified,
                    title: serde_json::from_str(&title)?,
                })
            };
            match read() {
                Ok(row) => history.saved.push_back(row),
                Err(_) => history.read_error = true,
            }
        }
        history
            .saved
            .make_contiguous()
            .sort_by_key(|s| std::cmp::Reverse(s.modified));
        history
    }

    fn read(&self, index: usize) -> io::Result<Thread> {
        let mut r = BufReader::new(fs::File::open(&self.saved[index].path)?);
        r.skip_until(b'\n')?;
        let t: Thread = serde_json::from_reader(r.take(32 * 1024 * 1024))?;
        if t.turns.len() > MAX_TRANSCRIPT
            || t.turns.len() != t.names.len()
            || t.pins.iter().any(|i| *i >= t.turns.len())
        {
            return Err(io::Error::other("Invalid saved chat"));
        }
        Ok(t)
    }

    fn write(&mut self, path: &Path, thread: Thread) -> io::Result<()> {
        if self.private.is_some() {
            return Err(io::Error::other("Private session"));
        }
        let dir = path.with_file_name("chat-history");
        fs::create_dir_all(&dir)?;
        let title: String = thread.turns[0].0.chars().take(45).collect();
        let mut f = tempfile::NamedTempFile::new_in(&dir)?;
        serde_json::to_writer(&mut f, &title)?;
        f.write_all(b"\n")?;
        serde_json::to_writer(&mut f, &thread)?;
        f.as_file().sync_all()?;
        let path = if let Some(i) = self.active {
            let dest = self.saved[i].path.clone();
            f.persist(&dest)?;
            self.saved.remove(i);
            dest
        } else {
            let mut random = [0; 16];
            getrandom::fill(&mut random).map_err(|_| io::Error::other("Cannot create chat ID"))?;
            let dest = dir.join(format!("{:032x}.jsonl", u128::from_be_bytes(random)));
            f.persist_noclobber(&dest)?;
            dest
        };
        self.saved.push_front(Summary {
            path,
            title,
            modified: SystemTime::now(),
        });
        self.active = Some(0);
        Ok(())
    }

    pub(super) fn private_context(&self) -> Result<Vec<Turn>, &'static str> {
        self.private.as_ref().ok_or(FAILURE)?.recent(4)
    }
    pub(super) fn reset(&mut self) {
        self.active = None;
        self.private = None;
    }
}

impl Desktop {
    pub(super) fn save_normal(&mut self) {
        if self.room.mature_chat
            || self.history.private.is_some()
            || !self.room.save_normal
            || self.turns.is_empty()
            || self.path.as_os_str().is_empty()
        {
            return;
        }
        let page = Thread {
            turns: self.turns.clone(),
            names: self.names.clone(),
            pins: self.pins.clone(),
        };
        if self.history.write(&self.path, page).is_err() {
            self.error = Some("Could not save this chat to disk.".into());
        }
    }

    pub(super) fn saved_chats(&mut self, ui: &mut egui::Ui, busy: bool) {
        if self.room.mature_chat || self.history.private.is_some() {
            return;
        }
        let mut open = None;
        let mut remove = None;
        ui.menu_button("Saved chats", |ui| {
            if self.history.read_error {
                ui.label("Some saved chats could not be read.");
            } else if self.history.saved.is_empty() {
                ui.label("No saved chats yet.");
            }
            egui::ScrollArea::vertical()
                .max_height(280.)
                .show(ui, |ui| {
                    for (i, thread) in self.history.saved.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(
                                    !busy,
                                    egui::Button::new(
                                        thread.title.chars().take(30).collect::<String>(),
                                    ),
                                )
                                .clicked()
                            {
                                open = Some(i);
                                ui.close_menu();
                            }
                            ui.menu_button("…", |ui| {
                                if ui.button("Delete saved chat").clicked() {
                                    remove = Some(i);
                                    ui.close_menu();
                                }
                            });
                        });
                    }
                });
        });
        if let Some(i) = open {
            match self.history.read(i) {
                Ok(thread) => {
                    self.end_scene();
                    self.history.active = Some(i);
                    self.turns = thread.turns;
                    self.names = thread.names;
                    self.pins = thread.pins;
                }
                Err(_) => self.error = Some("Could not open this saved chat.".into()),
            }
        }
        if let Some(i) = remove {
            if fs::remove_file(&self.history.saved[i].path).is_err() {
                self.error = Some("Could not delete saved chat.".into());
                return;
            }
            self.history.saved.remove(i);
            if self.history.active == Some(i) {
                self.end_scene();
            } else if let Some(active) = &mut self.history.active {
                if *active > i {
                    *active -= 1;
                }
            }
        }
    }
    pub(super) fn history_settings(&mut self, ui: &mut egui::Ui) {
        if ui
            .checkbox(
                &mut self.room.save_normal,
                "Save normal chat history on this device",
            )
            .changed()
        {
            // Do not retroactively save exchanges made while saving was off.
            self.end_scene();
            self.persist();
        }
        ui.weak("Local plaintext · Long chats continue in 64-exchange sections. Changing this starts a new chat.");
        ui.separator();
        ui.strong("Private chat · 18+");
        ui.label("Select Sable, Rook, Marina or Nila in Companions first. Private text uses a local model only. No voice, tools or history. Switching windows or two idle minutes ends it.");
        let available = !self.queued
            && self.pending.is_none()
            && self.approval.is_none()
            && (self.bundled || self.model.is_some());
        if ui
            .add_enabled(available, egui::Button::new("I’m 18+ · Start private chat"))
            .clicked()
        {
            if let Err(e) = self.begin_private() {
                self.error = Some(e.into());
            }
        }
        if !self.bundled && self.model.is_none() {
            ui.weak("Load a local model first.");
        }
    }

    pub(super) fn begin_private(&mut self) -> Result<(), &'static str> {
        let mut check = self.room.clone();
        check.mature_chat = true;
        if !check.adult_conversation() {
            return Err("Choose an adult companion in Companions first.");
        }
        let session = Session::new()?;
        self.end_scene();
        self.tab = Tab::Chat;
        self.error = None;
        self.room.mature_chat = true;
        self.history.private = Some(session);
        Ok(())
    }

    pub(super) fn seal_reply(&mut self, mut prompt: String, mut answer: String) {
        let result = self
            .history
            .private
            .as_mut()
            .ok_or(FAILURE)
            .and_then(|s| s.seal(&prompt, &answer));
        prompt.zeroize();
        answer.zeroize();
        if let Err(e) = result {
            self.error = Some(e.into());
        }
    }

    fn close_private(&mut self, ctx: &egui::Context) {
        self.draft.zeroize();
        ctx.data_mut(|d| {
            d.remove::<egui::text_edit::TextEditState>(egui::Id::new("private-editor"))
        });
        self.end_scene();
        self.model.take();
        self.readiness = None;
        self.model_ready = false;
        self.port = self.room.port.clone();
        self.error = None;
        self.room.mature_chat = false;
        self.notice = "Private chat ended and cleared.".into();
        ctx.request_repaint();
    }

    pub(super) fn check_private(&mut self, ctx: &egui::Context) {
        if !self.room.mature_chat {
            return;
        }
        let Some(session) = self.history.private.as_mut() else {
            self.close_private(ctx);
            return;
        };
        if !ctx.input(|i| i.focused) || session.last_input.elapsed() >= TIMEOUT {
            self.close_private(ctx);
            return;
        }
        ctx.input_mut(|input| {
            input
                .events
                .retain(|event| !matches!(event, egui::Event::Copy | egui::Event::Cut));
            if input.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Key { pressed: true, .. }
                        | egui::Event::PointerButton { pressed: true, .. }
                        | egui::Event::Text(_)
                        | egui::Event::Paste(_)
                )
            }) {
                session.last_input = Instant::now();
            }
        });
        ctx.request_repaint_after(TIMEOUT.saturating_sub(session.last_input.elapsed()));
    }

    pub(super) fn private_view(&mut self, ctx: &egui::Context) {
        let mut end = false;
        egui::TopBottomPanel::top("private-title").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading(format!("{} · Private", self.room.name()));
                if !self.queued && self.pending.is_none() {
                    ui.menu_button("Scene", |ui| {
                        ui.label("Starting a scene clears private messages.");
                        for role in scene::Role::ALL {
                            ui.menu_button(role.name(), |ui| {
                                for backdrop in scene::Backdrop::DATES {
                                    if ui.button(backdrop.name()).clicked() {
                                        match Session::new() {
                                            Ok(next) => {
                                                self.history.private = Some(next);
                                                self.scene = scene::Scene::start(
                                                    true,
                                                    scene::ScenePrefs { role, backdrop },
                                                    "",
                                                );
                                                self.draft.zeroize();
                                                self.error = None;
                                                ctx.data_mut(|d| {
                                                    d.remove::<egui::text_edit::TextEditState>(
                                                        egui::Id::new("private-editor"),
                                                    )
                                                });
                                            }
                                            Err(e) => self.error = Some(e.into()),
                                        }
                                        ui.close_menu();
                                    }
                                }
                            });
                        }
                    });
                    if let Some(scene) = &self.scene {
                        ui.label(format!(
                            "{} · {}",
                            scene.prefs.role.name(),
                            scene.prefs.backdrop.name()
                        ));
                    }
                }
                if ui.button("End & clear").clicked() {
                    end = true;
                }
            });
            ui.weak(
                "On device · History off · Leaving the window or two idle minutes clears chat.",
            );
        });
        if end {
            self.close_private(ctx);
            return;
        }
        egui::TopBottomPanel::bottom("private-compose").show(ctx, |ui| {
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            let busy = self.pending.is_some() || self.queued;
            let edit = ui.add_enabled(
                !busy,
                egui::TextEdit::multiline(&mut self.draft)
                    .id(egui::Id::new("private-editor"))
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .hint_text("Private message"),
            );
            if busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Working on this device…");
                });
            } else if ui.button("Send").clicked()
                || (edit.has_focus()
                    && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter)))
            {
                if let Err(e) = self.send(ctx) {
                    self.error = Some(e.to_string());
                }
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let Some(session) = self.history.private.as_mut() else {
                return;
            };
            if session.messages.len() > 1
                && !session.earlier
                && ui.button("Show earlier turns").clicked()
            {
                session.earlier = true;
            }
            let Ok(mut shown) = session.recent(if session.earlier { MAX_TRANSCRIPT } else { 1 })
            else {
                ui.label(FAILURE);
                return;
            };
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for (q, a) in &mut shown {
                        for (speaker, text) in [("You".to_owned(), q), (self.room.name(), a)] {
                            ui.strong(speaker);
                            ui.add(egui::Label::new(text.as_str()).wrap().selectable(false));
                            text.zeroize();
                        }
                    }
                });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sealed_turns_are_authenticated_and_ephemeral() {
        let mut s = Session::new().unwrap();
        for _ in 0..70 {
            s.seal("marker", "reply").unwrap();
        }
        assert_eq!(s.messages.len(), MAX_TRANSCRIPT);
        assert_ne!(s.messages[0].1, s.messages[1].1);
        assert!(!s.messages[0].1.windows(6).any(|w| w == b"marker"));
        assert_eq!(s.recent(4).unwrap().len(), 4);
        s.messages.back_mut().unwrap().1[0] ^= 1;
        assert!(s.recent(1).is_err());
        let mut h = History {
            private: Some(s),
            ..Default::default()
        };
        h.reset();
        assert!(h.private_context().is_err());
    }
    #[test]
    fn preferences_never_restore_private_mode() {
        let r: Room = serde_json::from_str(r#"{"mature_chat":true}"#).unwrap();
        assert!(r.save_normal && !r.mature_chat);
        let mut r = r;
        r.mature_chat = true;
        assert!(!serde_json::to_string(&r).unwrap().contains("mature_chat"));
    }
}
