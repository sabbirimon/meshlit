// SPDX-License-Identifier: Apache-2.0
use super::*;
use meshlit_native::link::{self, Mode};
use zeroize::{Zeroize, Zeroizing};

#[derive(Default)]
pub struct Pairing {
    gateway: bool,
    joining: bool,
    address: String,
    invite: String,
    result: String,
    task: Option<Receiver<String>>,
    remember: bool,
    retry: bool,
    team: bool,
    question: String,
    password: String,
    confirm_forget: bool,
}

impl Drop for Pairing {
    fn drop(&mut self) {
        self.password.zeroize();
        self.invite.zeroize();
    }
}

impl Pairing {
    pub fn panel(&mut self, ui: &mut egui::Ui, path: PathBuf, local: Option<&model::Model>) {
        if let Some(rx) = &self.task {
            if let Some(result) = match rx.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Disconnected) => Some("Connection interrupted".into()),
                _ => None,
            } {
                self.result = result;
                self.invite.zeroize();
                self.task = None;
            }
        }
        ui.collapsing("Pair devices · Wi-Fi and WAN",|ui|{
            let saved=path.is_file();
            ui.add_enabled_ui(self.task.is_none(),|ui|{
                ui.horizontal_wrapped(|ui|{
                    if ui.selectable_value(&mut self.gateway,false,"Same Wi-Fi").changed()
                    | ui.selectable_value(&mut self.gateway,true,"WAN gateway").changed(){
                        self.invite.zeroize();self.result.clear();
                    }
                });
                if self.gateway{
                    ui.label("imon.com.bd relays encrypted frames and sees connection metadata. Each room lasts 90 seconds.");
                }else{
                    ui.label("Enter the host’s private IP and port on both devices.");
                    ui.add(egui::TextEdit::singleline(&mut self.address).hint_text("192.168.1.10:45080").char_limit(21));
                }
                if !saved{
                    ui.horizontal_wrapped(|ui|{
                        if ui.selectable_value(&mut self.joining,false,"Host").changed()
                        | ui.selectable_value(&mut self.joining,true,"Join").changed(){
                            self.invite.zeroize();self.result.clear();
                        }
                    });
                    if self.joining{
                        ui.add(egui::TextEdit::singleline(&mut self.invite).password(true).hint_text("Private invite").char_limit(32));
                    }else{
                        ui.weak("Share the one-time invite privately. Join within 75 seconds.");
                    }
                    if ui.checkbox(&mut self.remember,"Remember this peer").changed(){self.password.zeroize();}
                    ui.weak("Choose the same option on both devices. A check exchanges five test vectors and grants no remote control.");
                }else{
                    ui.strong("Saved peer · locked between sessions");
                    ui.horizontal_wrapped(|ui|{
                        ui.selectable_value(&mut self.team,false,"Connection check");
                        ui.selectable_value(&mut self.team,true,"Two-model answer");
                    });
                    if self.team{
                        ui.label("Both devices answer one question in parallel. The host compares both replies. Only the question and a short peer answer are shared.");
                        ui.add(egui::TextEdit::singleline(&mut self.question).hint_text("Host question · joiner leaves blank").char_limit(240));
                        if local.is_none(){ui.weak("Start a general local model in Chat on each device first.");}
                    }else{
                        ui.checkbox(&mut self.retry,"Retry interrupted checks up to 3 times");
                    }
                }
                if saved || self.remember{
                    ui.label(if saved{"Unlock with this device’s passphrase"}else{"Use a private passphrase on each device. It stays local."});
                    ui.add(egui::TextEdit::singleline(&mut self.password).password(true).hint_text("At least 12 characters").char_limit(128));
                }
                let label=if saved{if self.team{"Run together"}else{"Reconnect"}}else if self.joining{"Join and test"}else{"Create invite"};
                if ui.add_enabled(!saved||!self.team||local.is_some(),egui::Button::new(label)).clicked(){
                    self.start(ui.ctx(),path.clone(),saved,local);
                }
                if saved {
                    if self.confirm_forget{
                        ui.weak("Delete this local credential? Both devices must forget before pairing again.");
                        ui.horizontal_wrapped(|ui|{
                            if ui.button("Delete pairing").clicked(){
                                self.result=match std::fs::remove_file(&path){
                                    Ok(())=>"Peer forgotten on this device.".into(),
                                    Err(e)=>format!("Cannot remove pairing. {e}")
                                };
                                self.password.zeroize();self.confirm_forget=false; self.team=false; self.question.zeroize(); self.remember=false;
                            }
                            if ui.button("Cancel").clicked(){self.confirm_forget=false;}
                        });
                    } else if ui.small_button("Forget peer").clicked(){ self.confirm_forget=true; }
                }
            });
            if self.task.is_some()&&!saved&&!self.joining{
                for part in self.invite.as_bytes().chunks(16){
                    ui.monospace(std::str::from_utf8(part).unwrap_or_default());
                }
            }
            if !self.result.is_empty(){
                ui.label(&self.result);
                if self.task.is_none() && ui.small_button("Clear result").clicked(){self.result.zeroize();self.question.zeroize();}
            }
        });
    }
    fn start(
        &mut self,
        ctx: &egui::Context,
        path: PathBuf,
        saved: bool,
        model: Option<&model::Model>,
    ) {
        let remember = !saved && self.remember;
        let team = saved && self.team;
        if (saved || remember) && self.password.trim().chars().count() < 12 {
            self.result = "Use at least 12 characters for the local passphrase.".into();
            return;
        }
        let route = if self.gateway {
            "wan".to_owned()
        } else {
            let s = self.address.trim();
            if s == "wan" || s.is_empty() {
                self.result = "Enter the host IP and port.".into();
                return;
            }
            s.to_owned()
        };
        if !saved && !self.joining {
            let Ok(invite) = link::invite() else {
                self.result = "Could not generate invite".into();
                return;
            };
            self.invite = invite;
        }
        let host = !self.joining;
        let token = Zeroizing::new(self.invite.trim().to_string());
        let pass = Zeroizing::new(std::mem::take(&mut self.password));
        let retry = saved && self.retry && !team;
        let local = if team {
            model.map(|m| (m.port, Zeroizing::new(m.key.clone())))
        } else {
            None
        };
        let question = std::mem::take(&mut self.question);
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();
        self.result = if !saved && host {
            "Waiting for a peer…"
        } else {
            "Connecting…"
        }
        .into();
        self.confirm_forget = false;
        let task = move || -> Result<String, Box<dyn Error>> {
            let (host, token) = if saved {
                peer_store::unlock(&path, &pass)?
            } else {
                (host, token)
            };
            let mode = if team {
                if host && (question.trim().is_empty() || question.len() > 240) {
                    return Err("Host needs a question up to 240 UTF-8 bytes.".into());
                }
                if !host && !question.trim().is_empty() {
                    return Err("Leave the question empty on the joining device.".into());
                }
                let (port, key) = local.as_ref().ok_or("Start a local model first.")?;
                Mode::Team {
                    prompt: &question,
                    port: *port,
                    bearer: key,
                }
            } else if saved {
                Mode::Resume
            } else if remember {
                Mode::Remember
            } else {
                Mode::Check
            };
            let mut out = link::run(host, &route, &token, mode, retry)?;
            if let Some(secret) = out.secret {
                peer_store::save(&path, &pass, &Zeroizing::new(secret), host)?;
            }
            if let Some(text) = out.answer {
                return Ok(format!(
                    "{}\n{text}",
                    if host {
                        "Independent answers"
                    } else {
                        "Answer sent to host"
                    }
                ));
            }
            out.times.sort_unstable();
            let mut result = if host {
                format!(
                    "Host · 5/5 verified · median {:.1} ms",
                    out.times[2] as f64 / 1000.
                )
            } else {
                "Joiner · 5/5 verified by host".to_string()
            };
            if remember {
                result.push_str(" · peer saved");
            }
            if out.attempts > 1 {
                result.push_str(&format!(" · attempt {}", out.attempts));
            }
            Ok(result)
        };
        if thread::Builder::new()
            .name("mesh-check".into())
            .spawn(move || {
                let _ = tx.send(task().unwrap_or_else(|e| format!("Connection failed. {e}")));
                ctx.request_repaint();
            })
            .is_ok()
        {
            self.task = Some(rx)
        } else {
            self.result = "Could not start the connection.".into();
            self.invite.zeroize();
        }
    }
}
