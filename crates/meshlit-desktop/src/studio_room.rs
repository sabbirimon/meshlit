// SPDX-License-Identifier: Apache-2.0
//! Local standard-I/O bridge for the desktop Studio companion panel.
mod artex;
#[allow(dead_code)]
#[path = "model.rs"]
mod model;
#[path = "room.rs"]
mod room;
#[path = "scene.rs"]
mod scene;
mod sealed;
mod sound;
mod voice;
mod wardrobe;
use meshlit_native::chat::Chat;
use room::{Action, Grant, Room, SPECIES};
use scene::{Backdrop, Role, Scene};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    error::Error,
    io::{self, BufRead, Write},
    path::PathBuf,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Request {
    State,
    Speak {
        style: voice::Voice,
    },
    Spoken {
        enabled: bool,
    },
    Preview,
    Replay,
    StopVoice,
    Sound {
        enabled: bool,
    },
    Send {
        text: String,
    },
    Confirm,
    Cancel,
    End,
    Select {
        kind: String,
    },
    Backdrop {
        value: Backdrop,
    },
    Motion {
        enabled: bool,
    },
    Mature {
        enabled: bool,
    },
    Permission {
        appearance: bool,
        value: Grant,
    },
    Start {
        role: Role,
        backdrop: Backdrop,
        premise: String,
    },
}
struct Host {
    path: PathBuf,
    model: Option<model::Model>,
    chat: Option<Chat>,
    scene: Option<Scene>,
    pending: Option<Vec<Action>>,
    active: String,
    last: String,
    private: Option<sealed::Session>,
}
impl Host {
    fn reset(&mut self) {
        if self.private.take().is_some() {
            self.chat.take();
            self.model.take();
        }
        self.last.clear();
        voice::stop();
        self.scene = None;
        self.pending = None;
        if let Some(c) = self.chat.as_mut() {
            c.clear();
        }
    }
    fn reply(&mut self, room: &Room, prompt: &str) -> Result<String> {
        if self.model.is_none() {
            if !room.auto_model && self.private.is_none() {
                if self.chat.is_none() {
                    self.chat = Some(Chat::new(&room.port)?);
                }
            } else {
                let studio = PathBuf::from("/Applications/Meshlit Studio");
                let pair=[(PathBuf::from("/Applications/MeshLit.app/Contents/Resources/llama-server"),PathBuf::from("/Applications/MeshLit.app/Contents/Resources/qwen2.5-0.5b-instruct-q4_k_m.gguf")),(studio.join("inference/llama-server"), studio.join("models/qwen2.5-1.5b-instruct-q4_k_m.gguf")),
                    (PathBuf::from("/Applications/MeshLit Native.app/Contents/Resources/llama-server"), PathBuf::from("/Applications/MeshLit Native.app/Contents/Resources/qwen2.5-0.5b-instruct-q4_k_m.gguf"))]
                    .into_iter().find(|(s,m)|s.is_file() && m.is_file()).ok_or("Install MeshLit Studio or MeshLit Native in Applications to use local chat.")?;
                let mut m = model::Model::start_with_files(pair.0, pair.1)?;
                let until = Instant::now() + Duration::from_secs(90);
                loop {
                    if m.process.try_wait()?.is_some() {
                        return Err("The local model exited during startup.".into());
                    }
                    if minreq::get(format!("http://127.0.0.1:{}/health", m.port))
                        .with_timeout(2)
                        .send()
                        .is_ok_and(|r| r.status_code == 200)
                    {
                        break;
                    }
                    if Instant::now() > until {
                        return Err("The local model timed out during startup.".into());
                    }
                    std::thread::sleep(Duration::from_millis(200));
                }
                self.chat = Some(Chat::new(&m.port.to_string())?);
                self.model = Some(m);
            }
        }
        let mut voice = room.persona();
        if let Some(scene) = &self.scene {
            voice.push(' ');
            voice.push_str(&scene.instruction());
        }
        if let Some(session) = &mut self.private {
            let m = self
                .model
                .as_ref()
                .ok_or("Private chat requires a local model.")?;
            let mut chat = Chat::new(&m.port.to_string())?;
            chat.restore(session.recent(4)?)?;
            let reply = chat
                .ask_authenticated(prompt, &voice, Some(&m.key))
                .map_err(|_| "Local private reply failed.")?;
            session.seal(prompt, &reply)?;
            return Ok(reply);
        }
        self.chat
            .as_mut()
            .ok_or("Chat is unavailable")?
            .ask_authenticated(prompt, &voice, self.model.as_ref().map(|m| m.key.as_str()))
    }
    fn handle(&mut self, req: Request) -> Result<Value> {
        let mut room = Room::load(&self.path)?;
        if self.active != room.active {
            let was_private = self.private.is_some();
            self.reset();
            if was_private {
                return Err("Companion changed. Reopen the room.".into());
            }
        }
        if self
            .private
            .as_ref()
            .is_some_and(|s| s.last_input.elapsed() >= sealed::TIMEOUT)
        {
            self.reset();
            return Err("Private session expired. Reopen the room.".into());
        }
        room.mature_chat = self.private.is_some();
        if let Some(session) = &mut self.private {
            session.last_input = Instant::now();
            if !matches!(
                &req,
                Request::State
                    | Request::Mature { .. }
                    | Request::End
                    | Request::Start { .. }
                    | Request::Send { .. }
            ) {
                return Err("End private chat to use other controls.".into());
            }
        }
        let mut changed = true;
        let mut message = String::new();
        let is_send = matches!(&req, Request::Send { .. } | Request::Confirm);
        let req_sound = matches!(&req, Request::Sound { enabled: true });
        match req {
            Request::State => changed = false,
            Request::Speak { style } => {
                room.voice = style;
                voice::stop();
            }
            Request::Spoken { enabled } => {
                room.spoken = enabled;
                if !enabled {
                    voice::stop();
                }
            }
            Request::StopVoice => {
                changed = false;
                voice::stop();
            }
            Request::Preview => {
                changed = false;
                voice::speak(room.voice, room.voice.sample())?;
            }
            Request::Replay => {
                changed = false;
                if self.last.is_empty() {
                    return Err("Send a message first.".into());
                }
                voice::speak(room.voice, &self.last)?;
            }

            Request::Sound { enabled } => room.sound = enabled,
            Request::Select { kind } => {
                let idx = SPECIES
                    .iter()
                    .position(|s| s.kind == kind)
                    .ok_or("Unknown companion")?;
                self.reset();
                message = room.execute(&[Action::Switch(idx)]);
            }
            Request::Backdrop { value } => room.background = value,
            Request::Motion { enabled } => room.motion = enabled,
            Request::Mature { enabled } => {
                self.reset();
                room.mature_chat = enabled;
                changed = false;
                if enabled {
                    if !room.adult_conversation() {
                        return Err("Choose an adult companion first.".into());
                    }
                    self.private = Some(sealed::Session::new()?);
                }
            }
            Request::Permission { appearance, value } => {
                self.pending = None;
                if appearance {
                    room.appearance = value;
                } else {
                    room.care = value;
                }
            }
            Request::Start {
                role,
                backdrop,
                premise,
            } => {
                if !Backdrop::DATES.contains(&backdrop) || !room.adult_conversation() {
                    return Err("Choose an adult companion and enable mature chat first.".into());
                }
                self.reset();
                self.private = Some(sealed::Session::new()?);
                changed = false;
                room.scene_prefs = scene::ScenePrefs { role, backdrop };
                self.scene = Scene::start(true, room.scene_prefs, &premise);
                message = format!("{} at {}.", role.name(), backdrop.name());
            }
            Request::End => {
                self.reset();
                changed = false;
                room.mature_chat = false;
                message = "Scene ended. Chat cleared.".into();
            }
            Request::Cancel => {
                self.pending = None;
                changed = false;
            }
            Request::Confirm => {
                let actions = self.pending.take().ok_or("No pending routine")?;
                if room.policy(&actions) == Grant::Off {
                    return Err("This routine is turned off.".into());
                }
                message = room.execute(&actions);
            }
            Request::Send { text } => {
                if text.trim().is_empty() || text.len() > 8192 {
                    return Err("Enter up to 8192 bytes.".into());
                }
                self.pending = None;
                if self.private.is_some() {
                    changed = false;
                    message = self.reply(&room, &text)?;
                } else if let Some(actions) = Action::sequence(&text) {
                    match room.policy(&actions) {
                        Grant::Auto => message = room.execute(&actions),
                        Grant::Ask => {
                            self.pending = Some(actions);
                            changed = false;
                            message = "Allow this routine?".into();
                        }
                        Grant::Off => {
                            changed = false;
                            message = "This routine is off in Permissions.".into();
                        }
                    }
                } else {
                    changed = false;
                    message = self.reply(&room, &text)?;
                }
            }
        }
        if changed && room.sound && (!message.is_empty() || req_sound) {
            sound::cue(message.contains(room.species().played));
        }
        if changed {
            room.save(&self.path)?;
        }
        if !self.active.is_empty() && self.active != room.active {
            self.reset();
        }
        self.active = room.active.clone();
        if self.private.is_none() && is_send && !message.is_empty() && self.pending.is_none() {
            self.last = message.clone();
            if room.spoken {
                voice::speak(room.voice, &message)?;
            } else {
                voice::stop();
            }
        }
        Ok(
            json!({"private":self.private.is_some(),"room":room,"name":room.name(),"role":room.species().role,"message":message,"pending":self.pending.is_some(),
            "adult":room.adult_conversation(),"scene":self.scene.as_ref().map(|s|s.prefs),"catalog":SPECIES.iter().map(|s|json!([s.kind,s.name,s.role])).collect::<Vec<_>>(),
            "backgrounds":Backdrop::ALL.map(|b|json!([b,b.name()])), "roles":Role::ALL.map(|r|json!([r,r.name()]))}),
        )
    }
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let [mode, path] = args.as_slice() {
        if mode == "--artex-review" {
            let report = artex::load(std::path::Path::new(path))?;
            println!("{}", serde_json::to_string(&report)?);
            return Ok(());
        }
    }
    let base = std::env::var_os("HOME").ok_or("Home directory unavailable")?;
    let mut host = Host {
        path: PathBuf::from(base).join("Library/Application Support/MeshLit/companions.json"),
        model: None,
        chat: None,
        scene: None,
        pending: None,
        active: String::new(),
        last: String::new(),
        private: None,
    };
    for line in io::stdin().lock().lines() {
        let line = line?;
        let result = if line.len() > 65536 {
            Err("Request too large".into())
        } else {
            serde_json::from_str(&line)
                .map_err(Into::into)
                .and_then(|r| host.handle(r))
        };
        println!(
            "{}",
            result.unwrap_or_else(|err| json!({"error":err.to_string()}))
        );
        io::stdout().flush()?;
    }
    voice::stop();
    Ok(())
}
