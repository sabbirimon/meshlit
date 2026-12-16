// SPDX-License-Identifier: Apache-2.0
use super::*;
use meshlit_native::link;
#[derive(Default)]
pub struct Pairing {
    gateway: bool,
    joining: bool,
    address: String,
    invite: String,
    result: String,
    task: Option<Receiver<String>>,
}

impl Pairing {
    pub fn panel(&mut self, ui: &mut egui::Ui) {
        if let Some(rx) = &self.task {
            if let Some(result) = match rx.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Disconnected) => Some("Connection interrupted".into()),
                _ => None,
            } {
                self.result = result;
                self.invite.clear();
                self.task = None;
            }
        }
        ui.collapsing("Pair devices · Wi-Fi and WAN",|ui|{
            ui.label("Verify a private connection with five small HyperL calculations. This test shares no chat, files or control permissions.");
            ui.add_enabled_ui(self.task.is_none(),|ui|{
                ui.horizontal_wrapped(|ui|{
                    if ui.selectable_value(&mut self.gateway,false,"Same Wi-Fi").changed()
                    | ui.selectable_value(&mut self.gateway,true,"WAN gateway").changed(){
                        self.invite.clear();self.result.clear();
                    }
                });
                if self.gateway{
                    ui.label("Both devices connect to imon.com.bd. The gateway sees network metadata and relays encrypted test frames for up to 90 seconds.");
                }else{
                    ui.label("Enter the host’s private IPv4 address and port on both devices.");
                    ui.add(egui::TextEdit::singleline(&mut self.address).hint_text("192.168.1.10:45080").char_limit(21));
                }
                ui.horizontal_wrapped(|ui|{
                    if ui.selectable_value(&mut self.joining,false,"Host").changed()
                    | ui.selectable_value(&mut self.joining,true,"Join").changed(){
                        self.invite.clear();self.result.clear();
                    }
                });
                if self.joining{
                    ui.add(egui::TextEdit::singleline(&mut self.invite).password(true).hint_text("Private invite").char_limit(32));
                } else {
                    ui.weak("Share the one-time invite privately. Join within 75 seconds.");
                }
                if ui.button(if self.joining{"Join and test"}else{"Create invite"}).clicked(){
                    self.start(ui.ctx());
                }
            });
            if self.task.is_some()&&!self.joining{
                for part in self.invite.as_bytes().chunks(16){
                    ui.monospace(std::str::from_utf8(part).unwrap_or_default());
                }
            }
            if !self.result.is_empty(){ui.label(&self.result);}
        });
    }
    fn start(&mut self, ctx: &egui::Context) {
        let host = !self.joining;
        if host {
            let Ok(token) = link::invite() else {
                self.result = "Could not generate invite".into();
                return;
            };
            self.invite = token;
        }
        let token = self.invite.trim().to_string();
        let route = if self.gateway {
            "wan".to_owned()
        } else {
            let s = self.address.trim();
            if s == "wan" || s.is_empty() {
                self.result = "Enter the host IP and port.".into();
                self.invite.clear();
                return;
            }
            s.to_owned()
        };
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();
        self.result = if host {
            "Waiting for a peer…"
        } else {
            "Connecting…"
        }
        .into();
        if thread::Builder::new()
            .name("mesh-check".into())
            .spawn(move || {
                let summary = match link::check(host, &route, &token) {
                    Ok(mut times) if times.len() == 5 => {
                        times.sort_unstable();
                        format!(
                            "5/5 verified · median round trip {:.1} ms · session closed",
                            times[2] as f64 / 1000.
                        )
                    }
                    Ok(_) => "5/5 verified by host · session closed".to_owned(),
                    Err(e) => format!("Could not verify the connection. {e}"),
                };
                let _ = tx.send(summary);
                ctx.request_repaint();
            })
            .is_ok()
        {
            self.task = Some(rx)
        } else {
            self.result = "Could not start the connection test.".into();
            self.invite.clear();
        }
    }
}
