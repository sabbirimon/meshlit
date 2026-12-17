// SPDX-License-Identifier: Apache-2.0
#[cfg(not(target_os = "android"))]
mod advisor;
#[cfg(not(target_os = "android"))]
mod artex;
#[cfg(not(target_os = "android"))]
mod artex_view;
#[cfg(not(target_os = "android"))]
mod fleet;
#[cfg(not(target_os = "android"))]
mod history;
#[cfg(not(target_os = "android"))]
mod live;
mod model;
mod room;
#[cfg(not(target_os = "android"))]
mod router;
mod scene;
#[cfg(not(target_os = "android"))]
mod sealed;
mod sound;
mod stage;
mod voice;
mod wardrobe;
mod workspace;
use room::{Action, Grant, Room, SPECIES};
use stage::Move;
use std::path::PathBuf;
#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Chat,
    Room,
    Settings,
    #[cfg(not(target_os = "android"))]
    Artex,
}

use eframe::egui::{self, Color32};
use meshlit_native::chat::Chat;
use std::{
    collections::VecDeque,
    error::Error,
    io::{Read, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

type Turn = (String, String);
const MAX_TRANSCRIPT: usize = 64;

struct Pending {
    since: std::time::Instant,
    process: Child,
    reply: Receiver<Result<String, String>>,
    prompt: String,
}

impl Drop for Pending {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

struct Desktop {
    room: Room,
    backdrops: Vec<egui::TextureHandle>,
    scene: Option<scene::Scene>,
    premise: String,
    path: PathBuf,
    tab: Tab,
    #[cfg(not(target_os = "android"))]
    artex: artex_view::Review,
    #[cfg(not(target_os = "android"))]
    fleet: fleet::Fleet,
    #[cfg(not(target_os = "android"))]
    provider: advisor::Provider,
    dressed: Option<(String, wardrobe::Look, egui::TextureHandle)>,
    portraits: Vec<egui::TextureHandle>,
    animation: Option<(Move, f64)>,
    approval: Option<(String, Vec<Action>)>,
    names: VecDeque<String>,
    notice: String,
    rename: String,
    prepare: Option<Receiver<Result<(), String>>>,
    model: Option<model::Model>,
    model_ready: bool,
    queued: bool,
    readiness: Option<Receiver<bool>>,
    bundled: bool,
    port: String,
    pins: Vec<usize>,
    jump: Option<usize>,
    #[cfg(not(target_os = "android"))]
    history: history::History,
    turns: VecDeque<Turn>,
    draft: String,
    error: Option<String>,
    pending: Option<Pending>,
}

impl Desktop {
    fn start_model(&mut self, ctx: &egui::Context) -> Result<(), Box<dyn Error>> {
        #[cfg(not(target_os = "android"))]
        if !self.fleet.parked.is_empty() {
            let file = model::files()
                .ok_or("Starter model unavailable")?
                .1
                .canonicalize()?;
            if let Some(i) = self.fleet.parked.iter().position(|m| m.file == file) {
                let model = self.fleet.parked.remove(i);
                self.track_model(ctx, model);
                return Ok(());
            }
            return self.load_file(ctx, &file);
        }
        self.track_model(ctx, model::Model::start()?);
        Ok(())
    }

    fn track_model(&mut self, ctx: &egui::Context, model: model::Model) {
        self.port = model.port.to_string();
        let port = model.port;
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        thread::spawn(move || {
            for _ in 0..480 {
                let up = minreq::get(format!("http://127.0.0.1:{port}/health"))
                    .with_timeout(1)
                    .with_max_redirects(0)
                    .send_lazy()
                    .is_ok_and(|r| r.status_code == 200);
                if up {
                    let _ = tx.send(true);
                    ctx.request_repaint();
                    return;
                }
                thread::sleep(std::time::Duration::from_millis(250));
            }
            let _ = tx.send(false);
            ctx.request_repaint();
        });
        self.model = Some(model);
        self.readiness = Some(rx);
        self.model_ready = false;
        self.error = None;
    }

    fn send(&mut self, ctx: &egui::Context) -> Result<(), Box<dyn Error>> {
        let prompt = self.draft.trim().to_owned();
        if prompt.is_empty() || prompt.len() > 8192 {
            return Err("Enter 1 to 8192 UTF-8 bytes.".into());
        }
        if !cfg!(target_os = "android") && self.room.mature_chat && !self.room.adult_conversation()
        {
            return Err("Choose an adult companion.".into());
        }
        if !self.room.mature_chat || cfg!(target_os = "android") {
            if let Some(actions) = Action::sequence(&prompt) {
                match self.room.policy(&actions) {
                    Grant::Off => return Err("This routine is disabled in Settings.".into()),
                    Grant::Ask => self.approval = Some((prompt, actions)),
                    Grant::Auto => self.finish_routine(ctx, &prompt, &actions),
                }
                return Ok(());
            }
        }
        if (self.room.auto_model || (self.room.mature_chat && !cfg!(target_os = "android")))
            && self.model.is_none()
            && self.bundled
        {
            self.start_model(ctx)?;
        }
        if self.readiness.is_some() || (self.room.auto_model && self.prepare.is_some()) {
            self.queued = true;
            return Ok(());
        }
        #[cfg(not(target_os = "android"))]
        let (port, key) = if self.room.mature_chat {
            let model = self
                .model
                .as_ref()
                .filter(|_| self.model_ready)
                .ok_or("A managed local model is required for private chat.")?;
            (model.port.to_string(), Some(model.key.clone()))
        } else {
            self.destination(&prompt)?
        };
        #[cfg(target_os = "android")]
        let (port, key) = (
            self.port.clone(),
            self.model.as_ref().map(|m| m.key.clone()),
        );
        Chat::new(&port).map_err(|_| "Enter a port between 1 and 65535.")?;
        let history: Vec<_> = self
            .turns
            .iter()
            .skip(self.turns.len().saturating_sub(4))
            .collect();
        #[cfg(not(target_os = "android"))]
        let private_context = if self.room.mature_chat {
            Some(self.history.private_context()?)
        } else {
            None
        };
        #[cfg(not(target_os = "android"))]
        let history = match &private_context {
            Some(turns) => turns.iter().collect(),
            None => history,
        };
        let mut voice = self.room.persona();
        if let Some(scene) = &self.scene {
            voice.push(' ');
            voice.push_str(&scene.instruction());
        }
        let data = serde_json::to_vec(&(history, &prompt, voice, key))?;
        #[cfg(target_os = "android")]
        let executable = model::android_bin("libmeshlit_worker.so")?;
        #[cfg(not(target_os = "android"))]
        let executable = std::env::current_exe()?;
        let mut command = Command::new(&executable);
        #[cfg(target_os = "android")]
        command.env(
            "LD_LIBRARY_PATH",
            executable
                .parent()
                .ok_or("Android library directory missing")?,
        );
        let mut process = command
            .args(["--chat-worker", &port])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut stdin = process.stdin.take().unwrap();
        let mut stdout = process.stdout.take().unwrap();
        let mut stderr = process.stderr.take().unwrap();
        let (tx, rx) = mpsc::channel();
        let context = ctx.clone();
        thread::spawn(move || {
            let reply = (|| -> Result<String, Box<dyn Error>> {
                stdin.write_all(&data)?;
                drop(stdin);
                let mut answer = String::new();
                stdout.read_to_string(&mut answer)?;
                if answer.is_empty() {
                    let mut message = String::new();
                    stderr.read_to_string(&mut message)?;
                    return Err(format!("Local model request failed. {}", message.trim()).into());
                }
                Ok(serde_json::from_str(&answer)?)
            })();
            let _ = tx.send(reply.map_err(|e| e.to_string()));
            context.request_repaint();
        });
        #[cfg(not(target_os = "android"))]
        if self.room.mature_chat {
            use zeroize::Zeroize;
            self.draft.zeroize();
            ctx.data_mut(|d| {
                d.remove::<egui::text_edit::TextEditState>(egui::Id::new("private-editor"))
            });
        }
        self.pending = Some(Pending {
            since: std::time::Instant::now(),
            process,
            reply: rx,
            prompt,
        });
        self.error = None;
        Ok(())
    }

    fn update_reply(&mut self) {
        let Some(job) = &self.pending else { return };
        let result = match job.reply.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("Local chat worker disconnected.".into()),
        };
        let job = self.pending.take().unwrap();
        match result {
            Ok(answer) => {
                self.record(job.prompt.clone(), answer);
                self.notice = self.room.species().greeting.into();
                self.draft.clear();
            }
            Err(error) => {
                self.error = Some(if self.room.mature_chat {
                    "Local reply failed.".into()
                } else {
                    error
                })
            }
        }
    }
}

impl eframe::App for Desktop {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        #[cfg(not(target_os = "android"))]
        self.check_private(ctx);
        self.update_reply();
        #[cfg(not(target_os = "android"))]
        self.fleet
            .parked
            .retain_mut(|m| matches!(m.process.try_wait(), Ok(None)));
        if let Some(result) = self.readiness.as_ref().and_then(|r| r.try_recv().ok()) {
            self.readiness = None;
            self.model_ready = result;
            if !result {
                self.model.take();
                self.queued = false;
                self.port = self.room.port.clone();
                self.error = Some("The selected model could not start.".into());
            }
        }
        if let Some(model) = &mut self.model {
            if let Ok(Some(_)) = model.process.try_wait() {
                self.model.take();
                self.model_ready = false;
                self.readiness = None;
                self.queued = false;
                self.port = self.room.port.clone();
                self.error = Some("The selected model stopped.".into());
            }
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
        if let Some(result) = self.prepare.as_ref().and_then(|r| r.try_recv().ok()) {
            self.prepare = None;
            match result {
                Ok(()) => self.bundled = true,
                Err(message) => {
                    self.queued = false;
                    self.error = Some(message)
                }
            }
        }
        if self.queued && self.prepare.is_none() && self.readiness.is_none() {
            self.queued = false;
            if let Err(e) = self.send(ctx) {
                self.error = Some(e.to_string())
            }
        }
        self.workspace(ctx);
    }
}

fn run(
    options: eframe::NativeOptions,
    path: PathBuf,
    #[cfg(target_os = "android")] app: android_activity::AndroidApp,
) -> eframe::Result<()> {
    eframe::run_native(
        "MeshLit",
        options,
        Box::new(move |cc| {
            let (room, error) = match Room::load(&path) {
                Ok(r) => (r, None),
                Err(e) => (
                    Room::default(),
                    Some(format!("Preferences could not be loaded: {e}")),
                ),
            };
            #[cfg(target_os = "android")]
            let prepare = {
                let ctx = cc.egui_ctx.clone();
                let (tx, rx) = mpsc::channel();
                thread::spawn(move || {
                    let result = model::prepare_android(&app).map_err(|e| e.to_string());
                    let _ = tx.send(result);
                    ctx.request_repaint();
                });
                Some(rx)
            };
            #[cfg(not(target_os = "android"))]
            let prepare = None;
            let desktop = Desktop {
                port: room.port.clone(),
                notice: room.species().greeting.into(),
                room,
                #[cfg(not(target_os = "android"))]
                history: history::History::load(&path),
                path,
                tab: Tab::Chat,
                #[cfg(not(target_os = "android"))]
                artex: Default::default(),
                #[cfg(not(target_os = "android"))]
                fleet: Default::default(),
                #[cfg(not(target_os = "android"))]
                provider: Default::default(),
                dressed: None,
                portraits: stage::load(&cc.egui_ctx),
                backdrops: stage::backgrounds(&cc.egui_ctx),
                scene: None,
                premise: String::new(),
                animation: None,
                approval: None,
                names: VecDeque::new(),
                rename: String::new(),
                prepare,
                model: None,
                model_ready: false,
                queued: false,
                readiness: None,
                bundled: model::files().is_some(),
                pins: vec![],
                jump: None,
                turns: VecDeque::new(),
                draft: String::new(),
                error,
                pending: None,
            };
            desktop.theme(&cc.egui_ctx);
            Ok(Box::new(desktop))
        }),
    )
}

pub fn desktop_main() -> eframe::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    #[cfg(not(target_os = "android"))]
    if args == ["--local-check"] {
        let mut model = model::Model::start().expect("launch bundled server");
        let mut chat = Chat::new(&model.port.to_string()).unwrap();
        for _ in 0..240 {
            assert!(model.process.try_wait().unwrap().is_none(), "server exited");
            if minreq::get(format!("http://127.0.0.1:{}/health", model.port))
                .with_timeout(1)
                .with_max_redirects(0)
                .send_lazy()
                .is_ok_and(|r| r.status_code == 200)
            {
                let reply = chat
                    .ask_authenticated(
                        "What is two plus two? Answer briefly.",
                        &Room::default().persona(),
                        Some(&model.key),
                    )
                    .expect("inference failed");
                println!("Local avatar reply: {reply}");
                return Ok(());
            }
            thread::sleep(std::time::Duration::from_millis(250));
        }
        drop(model);
        panic!("server readiness timeout");
    }
    if let [mode, port] = args.as_slice() {
        if mode == "--chat-worker" {
            if let Err(e) = meshlit_native::chat::worker(port) {
                eprintln!("{e}");
                std::process::exit(1)
            }
            return Ok(());
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let path = if cfg!(target_os = "macos") {
            std::env::var_os("HOME").map(|s| PathBuf::from(s).join("Library/Application Support"))
        } else if cfg!(windows) {
            std::env::var_os("APPDATA").map(PathBuf::from)
        } else {
            std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|s| PathBuf::from(s).join(".config")))
        };
        let path = path
            .ok_or_else(|| {
                eframe::Error::AppCreation("User settings directory unavailable".into())
            })?
            .join("MeshLit/companions.json");
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([960., 710.])
                .with_min_inner_size([320., 420.]),
            ..Default::default()
        };
        run(options, path)
    }
    #[cfg(target_os = "android")]
    {
        Ok(())
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    let Some(path) = app.internal_data_path() else {
        return;
    };
    unsafe {
        voice::mesh_voice_init(app.vm_as_ptr(), app.activity_as_ptr());
    }
    let options = eframe::NativeOptions {
        android_app: Some(app.clone()),
        ..Default::default()
    };
    if let Err(e) = run(options, path.join("companions.json"), app) {
        eprintln!("MeshLit: {e}")
    }
    unsafe {
        voice::mesh_voice_stop(1);
    }
}
