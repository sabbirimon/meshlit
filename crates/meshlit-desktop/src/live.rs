// SPDX-License-Identifier: Apache-2.0
//! Desktop shortcuts use only known view names. Never pass a prompt on the command line.
use super::*;
use std::path::Path;

const VIEWS: &[(&str, &str)] = &[
    ("Chat", "chat"),
    ("Browser", "browserToggle"),
    ("Team", "openSwarm"),
    ("Tasks", "tasks"),
    ("Decide", "routePick"),
    ("Library", "openKnowledge"),
    ("Calls & apps", "connectOpen"),
    ("Mail", "openMail"),
    ("Record", "recOpen"),
    ("Transcript", "transcriptBtn"),
    ("Sandbox", "labOpen"),
    ("Skills", "skills"),
    ("Companions", "botPick"),
    ("Files & excerpts", "rangeOpen"),
    ("History", "history"),
    ("Plugins & MCP", "plugins"),
    ("Tools", "openTools"),
    ("Outputs", "outputs"),
    ("API keys", "keyManager"),
    ("Safe folder", "safeFolder"),
    ("Account", "accountTop"),
    ("Live settings", "prefs"),
];

const MODES: &[(&str, &str)] = &[
    ("Chat", "Chat"),
    ("Plan", "Plan"),
    ("Autopilot", "Autopilot"),
    ("Research", "Research"),
    ("Image", "Image"),
    ("Desktop", "Desktop"),
    ("Game", "Game"),
    ("Voice", "voiceDesk"),
    ("Activity", "showactivity"),
    ("Notifications", "bell"),
    ("Floating pet", "float"),
    ("Permissions", "accessPick"),
];

fn bundled() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    #[cfg(target_os = "macos")]
    let path = dir
        .parent()?
        .join("Helpers/MeshLit Live.app/Contents/MacOS/Puku Live");
    #[cfg(not(target_os = "macos"))]
    let path = dir
        .join("Live")
        .join(format!("Puku Live{}", std::env::consts::EXE_SUFFIX));
    path.is_file().then_some(path)
}

fn program(config: &str) -> Result<PathBuf, String> {
    if config.trim().is_empty() {
        if let Some(path) = bundled() {
            return Ok(path);
        }
    }
    let mut p = PathBuf::from(config.trim());
    #[cfg(target_os = "macos")]
    {
        if p.as_os_str().is_empty() {
            p = "/Applications/Puku Live.app".into()
        }
        if p.ends_with("Puku Live.app") {
            p = p.join("Contents/MacOS/Puku Live")
        }
    }
    #[cfg(target_os = "windows")]
    if p.as_os_str().is_empty() {
        p = std::env::current_exe()
            .unwrap_or_default()
            .with_file_name("Puku Live.exe")
    }
    let expected = if cfg!(windows) {
        "Puku Live.exe"
    } else {
        "Puku Live"
    };
    if !p.is_absolute() || p.file_name() != Some(std::ffi::OsStr::new(expected)) || !p.is_file() {
        return Err(
            "Choose the full path to the trusted Puku Live application in Settings.".into(),
        );
    }
    Ok(p)
}
fn launch(path: &Path, view: &str) -> Result<(), String> {
    if !VIEWS.iter().chain(MODES).any(|(_, v)| *v == view) {
        return Err("Unknown Live panel".into());
    }
    let mut child = Command::new(path)
        .arg(format!("--meshlit-view={view}"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

impl Desktop {
    fn open_live(&mut self, view: &str) {
        if self.room.mature_chat {
            return;
        }
        if let Err(e) = program(&self.room.live_app).and_then(|p| launch(&p, view)) {
            self.error = Some(e)
        }
    }
    pub(super) fn live_settings(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("Puku Live · desktop integration",|ui|{
            ui.label("Leave the path blank for built-in Live. If absent, MeshLit looks for the standalone app. Live uses its own permissions and Puku data. Opening a panel sends no chat.");
            ui.label("Trusted application path");
            ui.add(egui::TextEdit::singleline(&mut self.room.live_app).desired_width(f32::INFINITY)
                .hint_text(if cfg!(target_os="macos"){"/Applications/Puku Live.app"}else{"Full path to Puku Live.exe"}));
            match program(&self.room.live_app){
                Ok(p)=>{ui.weak(p.display().to_string());}
                Err(e)=>{ui.weak(e);}
            }
            if ui.button("Save path").clicked(){
                if self.room.live_app.trim().is_empty()||program(&self.room.live_app).is_ok(){self.persist()}
                else{self.error=Some("Check the Puku Live path before saving.".into())}
            }
            self.live_links(ui);
        });
    }
    fn live_links(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            let embedded = self.room.live_app.trim().is_empty() && bundled().is_some();
            if embedded {
                for &(label, view) in MODES {
                    if ui.button(label).clicked() {
                        self.open_live(view);
                    }
                }
                ui.end_row();
            }
            for &(label, view) in VIEWS {
                if embedded && view == "chat" {
                    continue;
                }
                if ui.button(label).clicked() {
                    self.open_live(view)
                }
            }
        });
    }
    pub(super) fn live_controls(&mut self, ui: &mut egui::Ui, busy: bool) {
        if self.room.mature_chat {
            return;
        }
        self.saved_chats(ui, busy);
        if ui
            .small_button("Previews")
            .on_hover_text("Open browser and app previews in Puku Live")
            .clicked()
        {
            self.open_live("browserToggle");
        }
        ui.menu_button("Puku Live", |ui| {
            ui.set_max_width(320.);
            ui.strong(
                if self.room.live_app.trim().is_empty() && bundled().is_some() {
                    "Built-in Live"
                } else {
                    "Open in Puku Live"
                },
            );
            ui.weak("Uses a separate window and its own permissions.");
            if ui
                .add_enabled(
                    !busy && !self.draft.is_empty(),
                    egui::Button::new("Copy draft and open chat"),
                )
                .clicked()
            {
                ui.ctx().copy_text(self.draft.clone());
                self.open_live("chat");
                ui.close_menu();
            }
            self.live_links(ui);
        });
        if !self.turns.is_empty() {
            ui.menu_button("History", |ui| {
                egui::ScrollArea::vertical()
                    .max_height(280.)
                    .show(ui, |ui| {
                        for (i, (q, _)) in self.turns.iter().enumerate().rev() {
                            if ui
                                .selectable_label(
                                    self.pins.contains(&i),
                                    format!(
                                        "{}   {}",
                                        i + 1,
                                        q.chars().take(42).collect::<String>()
                                    ),
                                )
                                .clicked()
                            {
                                self.jump = Some(i);
                                ui.close_menu();
                            }
                        }
                    });
            });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_relative_app_and_unknown_panel() {
        assert!(program("Puku Live").is_err());
        assert_eq!(
            launch(Path::new("invalid"), "--run").unwrap_err(),
            "Unknown Live panel"
        );
    }
    #[test]
    fn panel_names_are_unique() {
        let mut seen = std::collections::HashSet::new();
        assert!(VIEWS
            .iter()
            .chain(MODES)
            .all(|(_, v)| v.bytes().all(|x| x.is_ascii_alphabetic()) && seen.insert(v)));
    }

    #[test]
    fn desktop_chat_buttons_and_pins() {
        let ctx = egui::Context::default();
        let room = Room::default();
        let mut app = Desktop {
            port: room.port.clone(),
            room,
            path: Default::default(),
            tab: Tab::Chat,
            artex: Default::default(),
            fleet: Default::default(),
            provider: Default::default(),
            dressed: None,
            portraits: stage::load(&ctx),
            backdrops: stage::backgrounds(&ctx),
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

        let dir = tempfile::tempdir().unwrap();
        app.path = dir.path().join("companions.json");
        app.theme(&ctx);
        app.record("A short question".into(), "A short answer".into());
        let frame = |app: &mut Desktop, events, width| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 720.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| app.workspace(ctx),
            )
        };
        let find = |out: &egui::FullOutput, label: &str| {
            out.shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::epaint::Shape::Text(t) if t.galley.text() == label => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {label}"))
        };
        for width in [1050., 480.] {
            frame(&mut app, vec![], width);
            let ui = frame(&mut app, vec![], width);
            for label in [
                "You",
                "Copy",
                "Reply",
                "Pin",
                "Puku Live",
                "History",
                "Send",
            ] {
                let pos = find(&ui, label);
                assert!(
                    pos.x > 0. && pos.x < width && pos.y > 0. && pos.y < 720.,
                    "{label} off screen at {pos:?}"
                );
            }
        }
        let click = |app: &mut Desktop, label: &str| {
            let pos = find(&frame(app, vec![], 480.), label);
            for pressed in [true, false] {
                frame(
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                    480.,
                );
            }
        };
        click(&mut app, "Pin");
        assert_eq!(app.pins, vec![0]);
        click(&mut app, "Reply");
        assert!(app.draft.contains("A short question"));
        click(&mut app, "New chat");
        assert!(app.turns.is_empty() && app.pins.is_empty() && app.draft.is_empty());
        let history_dir = dir.path().join("chat-history");
        let history_path = std::fs::read_dir(&history_dir)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let normal = std::fs::read_to_string(&history_path).unwrap();
        assert!(normal.contains("A short question") && normal.contains("\"pins\":[0]"));
        app.history = history::History::load(&app.path);
        assert!(app.begin_private().is_err());
        app.room.execute(&[Action::Switch(8)]);
        app.begin_private().unwrap();
        app.record("PRIVATE-MARKER".into(), "PRIVATE-ANSWER".into());
        assert!(app.turns.is_empty());
        assert_eq!(
            app.history.private_context().unwrap()[0].0,
            "PRIVATE-MARKER"
        );
        app.draft = "secret draft".into();
        frame(&mut app, vec![], 480.);
        click(&mut app, "End & clear");
        assert!(
            !app.room.mature_chat && app.draft.is_empty() && app.history.private_context().is_err()
        );
        assert_eq!(normal, std::fs::read_to_string(&history_path).unwrap());
        app.begin_private().unwrap();
        app.record("CHECK".into(), "ok".into());
        app.draft = "switch to robot".into();
        assert!(app.send(&ctx).is_err());
        assert!(app.room.adult_conversation());
        let _ = ctx.run(
            egui::RawInput {
                focused: false,
                ..Default::default()
            },
            |c| app.check_private(c),
        );
        assert!(
            !app.room.mature_chat && app.draft.is_empty() && app.history.private_context().is_err()
        );
        assert_eq!(normal, std::fs::read_to_string(&history_path).unwrap());
        assert_eq!(std::fs::read_dir(&history_dir).unwrap().count(), 1);
        app.room.save_normal = false;
        app.record("unsaved".into(), "unsaved".into());
        assert_eq!(normal, std::fs::read_to_string(&history_path).unwrap());
        app.end_scene();
        app.room.save_normal = true;
        for i in 0..66 {
            app.record(format!("normal {i}"), "answer".into());
        }
        assert_eq!(std::fs::read_dir(&history_dir).unwrap().count(), 3);
        let all: Vec<_> = std::fs::read_dir(&history_dir)
            .unwrap()
            .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
            .collect();
        for i in 0..66 {
            assert!(all.iter().any(|s| s.contains(&format!("\"normal {i}\""))));
        }
        assert!(all
            .iter()
            .all(|s| !s.contains("PRIVATE-") && !s.contains("unsaved")));
    }
}
