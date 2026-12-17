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

fn program(config: &str) -> Result<PathBuf, String> {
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
        return Err("Choose the full path to the trusted Puku Live application in Settings.".into());
    }
    Ok(p)
}
fn launch(path: &Path, view: &str) -> Result<(), String> {
    if !VIEWS.iter().any(|(_, v)| *v == view) {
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
        if let Err(e) = program(&self.room.live_app).and_then(|p| launch(&p, view)) {
            self.error = Some(e)
        }
    }
    pub(super) fn live_settings(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("Puku Live · desktop integration",|ui|{
            ui.label("Use your installed Puku Live app for voice, browser windows, CLI tools and connected accounts. It has separate data and permissions. No chat is sent when you open a panel.");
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
            for &(label, view) in VIEWS {
                if ui.button(label).clicked() {
                    self.open_live(view)
                }
            }
        });
    }
    pub(super) fn live_controls(&mut self, ui: &mut egui::Ui, busy: bool) {
        ui.menu_button("Puku Live", |ui| {
            ui.set_max_width(320.);
            ui.strong("Open in Puku Live");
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
            .all(|(_, v)| v.bytes().all(|x| x.is_ascii_alphabetic()) && seen.insert(v)));
    }
}
