// SPDX-License-Identifier: Apache-2.0
use super::*;
use scene::{Backdrop, Role, Scene};

impl Desktop {
    pub(super) fn persist(&mut self) {
        if let Err(e) = self.room.save(&self.path) {
            self.error = Some(format!("Could not save preferences: {e}"));
        }
    }
    pub(super) fn theme(&self, ctx: &egui::Context) {
        let mut v = if self.room.light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        if !self.room.light {
            v.panel_fill = Color32::from_rgb(20, 21, 24);
            v.extreme_bg_color = Color32::from_rgb(12, 13, 16);
            v.widgets.inactive.weak_bg_fill = Color32::from_rgb(38, 40, 46);
            v.selection.bg_fill = Color32::from_rgb(70, 80, 172);
            v.override_text_color = Some(Color32::from_rgb(247, 248, 248));
        }
        ctx.set_visuals(v);
        ctx.style_mut(|s| {
            let size = if self.room.large_text { 19. } else { 16. };
            s.text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(size));
            s.text_styles
                .insert(egui::TextStyle::Button, egui::FontId::proportional(size));
            s.text_styles.insert(
                egui::TextStyle::Heading,
                egui::FontId::proportional(size + 7.),
            );
            s.spacing.item_spacing = egui::vec2(8., 10.);
            for state in [
                &mut s.visuals.widgets.inactive,
                &mut s.visuals.widgets.hovered,
                &mut s.visuals.widgets.active,
            ] {
                state.corner_radius = egui::CornerRadius::same(8);
            }
            s.spacing.button_padding = egui::vec2(12., 7.);
            s.spacing.interact_size.y = if cfg!(target_os = "android") {
                44.
            } else {
                36.
            };
        });
    }

    pub(super) fn record(&mut self, prompt: String, answer: String) {
        #[cfg(not(target_os = "android"))]
        if self.room.mature_chat {
            self.seal_reply(prompt, answer);
            return;
        }
        #[cfg(not(target_os = "android"))]
        if self.turns.len() == MAX_TRANSCRIPT
            && self.room.save_normal
            && self.history.active.is_some()
        {
            // Keep the previous file intact. Carry only the model’s four context turns.
            self.history.active = None;
            let drop_count = MAX_TRANSCRIPT - 4;
            self.turns.drain(..drop_count);
            self.names.drain(..drop_count);
            self.pins = self
                .pins
                .iter()
                .filter_map(|i| i.checked_sub(drop_count))
                .collect();
            self.jump = None;
        }
        if self.turns.len() == MAX_TRANSCRIPT {
            self.pins = self.pins.iter().filter_map(|x| x.checked_sub(1)).collect();
            self.jump = self.jump.and_then(|x| x.checked_sub(1));
            self.turns.pop_front();
            self.names.pop_front();
        }
        if self.room.spoken {
            if let Err(e) = voice::speak(self.room.voice, &answer) {
                self.error = Some(e);
            }
        }
        self.turns.push_back((prompt, answer));
        self.names.push_back(self.room.name());
        #[cfg(not(target_os = "android"))]
        self.save_normal();
    }

    fn apply(&mut self, ctx: &egui::Context, actions: &[Action]) -> String {
        let previous = self.room.active.clone();
        let was_adult = self.room.adult_conversation();
        let msg = self.room.execute(actions);
        if self.room.sound {
            sound::cue(actions.iter().any(|a| matches!(a, Action::Play)));
        }
        if previous != self.room.active && (was_adult || self.room.adult_conversation()) {
            self.scene = None;
            self.premise.clear();
            self.turns.clear();
            self.pins.clear();
            self.jump = None;
            self.names.clear();
        }
        if actions.iter().any(|a| matches!(a, Action::Spoken(false))) {
            voice::stop();
        }
        self.error = None;
        self.persist();
        if actions.iter().any(Action::appearance) {
            self.theme(ctx)
        }
        let movement = actions.iter().rev().find_map(|a| {
            Some(match a {
                Action::Switch(_) | Action::Wake => Move::Arrive,
                Action::Play => Move::Play,
                Action::Feed => Move::Eat,
                Action::Sleep => Move::Rest,
                _ => return None,
            })
        });
        if let Some(m) = movement {
            self.animate(ctx, m)
        }
        self.notice = msg.clone();
        msg
    }
    pub(super) fn finish_routine(&mut self, ctx: &egui::Context, prompt: &str, actions: &[Action]) {
        let msg = self.apply(ctx, actions);
        self.record(prompt.into(), msg);
        self.draft.clear();
    }
    fn animate(&mut self, ctx: &egui::Context, m: Move) {
        self.animation = Some((m, ctx.input(|i| i.time)));
        ctx.request_repaint();
    }
    fn activity(&self, ctx: &egui::Context) -> (Move, f32) {
        let now = ctx.input(|i| i.time);
        if self.pending.is_some() {
            return (Move::Think, now as f32);
        }
        if let Some((m, start)) = self.animation {
            if now - start < 3.6 {
                return (m, (now - start) as f32);
            }
        }
        (
            if self.room.pet().asleep {
                Move::Rest
            } else {
                Move::Idle
            },
            now as f32,
        )
    }
    fn stage(&mut self, ui: &mut egui::Ui, h: f32) {
        let sp = self.room.species();
        let ix = SPECIES.iter().position(|s| s.kind == sp.kind).unwrap_or(0);
        let (m, t) = self.activity(ui.ctx());
        let bg = self
            .scene
            .as_ref()
            .map_or(self.room.background, |s| s.prefs.backdrop);
        let look = self.room.pet().look.visible(self.room.adult_conversation());
        let portrait = if look.enabled && ix >= 8 {
            if !self
                .dressed
                .as_ref()
                .is_some_and(|(kind, old, _)| kind == sp.kind && *old == look)
            {
                self.dressed = Some((sp.kind.into(), look, stage::outfit(ui.ctx(), ix - 8, look)));
            }
            &self.dressed.as_ref().unwrap().2
        } else {
            &self.portraits[ix]
        };
        if stage::paint(
            ui,
            portrait,
            &self.backdrops[bg as usize],
            sp,
            m,
            self.room.motion,
            h,
            t,
        )
        .clicked()
        {
            self.animate(ui.ctx(), Move::Walk)
        }
    }
    fn nav(&mut self, ui: &mut egui::Ui) {
        for (tab, label) in [
            (Tab::Chat, "Chat"),
            (Tab::Room, "Companions"),
            (Tab::Settings, "Settings"),
            #[cfg(not(target_os = "android"))]
            (Tab::Artex, "ARTEX findings"),
        ] {
            if ui.selectable_label(self.tab == tab, label).clicked() {
                self.tab = tab
            }
        }
    }
    pub(super) fn workspace(&mut self, ctx: &egui::Context) {
        #[cfg(not(target_os = "android"))]
        if self.room.mature_chat {
            self.private_view(ctx);
            return;
        }
        let compact = ctx.screen_rect().width() < 660.;
        if compact {
            egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| self.nav(ui));
            });
        } else {
            egui::SidePanel::left("nav")
                .exact_width(170.)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.add_space(12.);
                    ui.heading("MeshLit");
                    ui.add_space(16.);
                    self.nav(ui);
                    ui.add_space(18.);
                    if self.tab == Tab::Chat && !self.turns.is_empty() {
                        self.stage(ui, 138.);
                    }
                    ui.strong(self.room.name());
                    ui.label(self.room.species().role);
                    ui.weak(self.activity(ctx).0.label());
                });
        }
        #[cfg(not(target_os = "android"))]
        if self.tab == Tab::Chat && !compact && !self.turns.is_empty() {
            egui::SidePanel::left("anchors")
                .exact_width(24.)
                .resizable(false)
                .show(ctx, |ui| {
                    let count = self.turns.len();
                    let step = (ui.available_height() / count as f32).min(15.);
                    ui.add_space((ui.available_height() - step * count as f32) / 2.);
                    ui.spacing_mut().item_spacing.y = 0.;
                    for (i, (text, _)) in self.turns.iter().enumerate() {
                        let (r, response) =
                            ui.allocate_exact_size(egui::vec2(22., step), egui::Sense::click());
                        let active = response.hovered() || self.pins.contains(&i);
                        let color = if active {
                            ui.visuals().hyperlink_color
                        } else {
                            ui.visuals().weak_text_color()
                        };
                        let w = if active { 16. } else { 9. };
                        ui.painter().hline(
                            r.center().x - w / 2. ..=r.center().x + w / 2.,
                            r.center().y,
                            egui::Stroke::new(2_f32, color),
                        );
                        if response
                            .on_hover_text(text.chars().take(100).collect::<String>())
                            .clicked()
                        {
                            self.jump = Some(i);
                        }
                    }
                });
        }
        if self.tab == Tab::Chat {
            egui::TopBottomPanel::bottom("compose").show(ctx, |ui| {
                let name = self.room.name();
                ui.horizontal_wrapped(|ui| {
                    if ui.button(format!("{name} · Change")).clicked() {
                        self.tab = Tab::Room
                    }
                    if self.model_ready {
                        if let Some(model) = &self.model {
                            #[cfg(not(target_os = "android"))]
                            if !self.fleet.router.status.is_empty() {
                                ui.weak(&self.fleet.router.status);
                                return;
                            }
                            ui.label(format!("{} · on device", model.name()));
                        }
                    } else if self.readiness.is_some() || self.prepare.is_some() {
                        ui.spinner();
                        ui.label("Preparing local model");
                    } else if self.bundled
                        && self.model.is_none()
                        && ui.button("Start local Qwen").clicked()
                    {
                        if let Err(e) = self.start_model(ctx) {
                            self.error = Some(e.to_string())
                        }
                    }
                });
                if self.scene.is_some() {
                    ui.horizontal_wrapped(|ui| {
                        let scene = self.scene.as_ref().unwrap();
                        ui.label(format!(
                            "{} · {}",
                            scene.prefs.role.name(),
                            scene.prefs.backdrop.name()
                        ));
                        if ui.button("End scene").clicked() {
                            self.end_scene();
                        }
                    });
                }
                let busy = self.queued || self.pending.is_some() || self.approval.is_some();
                egui::Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                    .corner_radius(16)
                    .inner_margin(10)
                    .show(ui, |ui| {
                        let edit = ui.add_enabled(
                            !busy,
                            egui::TextEdit::multiline(&mut self.draft)
                                .frame(false)
                                .desired_width(f32::INFINITY)
                                .desired_rows(2)
                                .hint_text(format!("Message {name} or type a routine…")),
                        );
                        ui.horizontal_wrapped(|ui| {
                            if self.pending.is_some() || self.queued {
                                ui.spinner();
                                if ui.button("Stop reply").clicked() {
                                    self.pending.take();
                                    self.queued = false;
                                    self.notice = "Reply stopped.".into();
                                }
                            } else if self.approval.is_none() {
                                let send = ui
                                    .add_enabled(
                                        !self.draft.trim().is_empty(),
                                        egui::Button::new(
                                            egui::RichText::new("Send").color(Color32::WHITE),
                                        )
                                        .fill(Color32::from_rgb(79, 91, 194)),
                                    )
                                    .clicked();
                                let key = edit.has_focus()
                                    && ui.input(|i| {
                                        i.modifiers.command && i.key_pressed(egui::Key::Enter)
                                    });
                                if send || key {
                                    if let Err(e) = self.send(ctx) {
                                        self.error = Some(e.to_string())
                                    }
                                }
                            }
                            #[cfg(not(target_os = "android"))]
                            self.live_controls(ui, busy);
                            if ui.button("New chat").clicked() {
                                self.end_scene();
                                self.error = None;
                            }
                        });
                    });
                ui.add_space(if cfg!(target_os = "android") { 18. } else { 4. });
            });
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(msg) = self.error.clone() {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(ui.visuals().error_fg_color, msg);
                    if ui.small_button("Dismiss").clicked() {
                        self.error = None
                    }
                });
                ui.separator();
            }
            egui::ScrollArea::vertical()
                .id_salt(("view", self.tab as u8))
                .stick_to_bottom(self.tab == Tab::Chat)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    match self.tab {
                        Tab::Chat => self.chat_view(ui, compact),
                        Tab::Room => self.pet_room(ui),
                        Tab::Settings => self.settings(ui),
                        #[cfg(not(target_os = "android"))]
                        Tab::Artex => {
                            let agent = self.room.species();
                            ui.horizontal_wrapped(|ui| {
                                self.stage(ui, 86.);
                                ui.vertical(|ui| {
                                    ui.strong(self.room.name());
                                    ui.label(agent.role);
                                    if ui.button("Change reviewer").clicked() {
                                        self.tab = Tab::Room;
                                    }
                                });
                            });
                            if let Some(prompt) = self.artex.show(
                                ui,
                                &self.provider,
                                agent,
                                self.pending.is_none() && !self.queued && self.draft.is_empty(),
                            ) {
                                self.end_scene();
                                self.draft = prompt;
                                self.tab = Tab::Chat;
                            }
                        }
                    }
                });
        });
        if let Some((prompt, actions)) = self.approval.clone() {
            egui::Modal::new("confirm_routine".into()).show(ctx, |ui| {
                ui.set_max_width(350.);
                ui.heading("Allow this routine?");
                ui.label(&prompt);
                ui.label("Remembering applies to the requested categories in Settings.");
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Allow once").clicked() {
                        self.approval = None;
                        self.finish_routine(ctx, &prompt, &actions);
                    }
                    if ui.button("Always allow").clicked() {
                        for a in &actions {
                            if a.appearance() {
                                self.room.appearance = Grant::Auto
                            } else {
                                self.room.care = Grant::Auto
                            }
                        }
                        self.approval = None;
                        self.finish_routine(ctx, &prompt, &actions);
                    }
                    if ui.button("Cancel").clicked() {
                        self.approval = None;
                    }
                });
            });
        }
    }
    fn chat_view(&mut self, ui: &mut egui::Ui, compact: bool) {
        if self.turns.is_empty() {
            ui.heading(format!("Chat with {}", self.room.name()));
            if compact {
                self.stage(ui, 128.);
            } else {
                self.stage(ui, 184.);
            }
            ui.label(&self.notice);
            ui.horizontal_wrapped(|ui| {
                for (label, command) in [
                    ("Play together", "play with my pet"),
                    ("Switch companion", "switch to robot"),
                    ("Try a routine", "switch to ghost and reduce motion"),
                ] {
                    if ui
                        .add_enabled(
                            self.pending.is_none() && !self.queued,
                            egui::Button::new(label),
                        )
                        .clicked()
                    {
                        self.draft = command.into();
                    }
                }
            });
        }
        if !self.pins.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.strong("Pinned");
                for &i in &self.pins {
                    if let Some((q, _)) = self.turns.get(i) {
                        if ui
                            .small_button(q.chars().take(26).collect::<String>())
                            .clicked()
                        {
                            self.jump = Some(i)
                        }
                    }
                }
            });
        }
        #[cfg(not(target_os = "android"))]
        let old_pins = self.pins.clone();
        for (i, ((q, a), name)) in self.turns.iter().zip(&self.names).enumerate() {
            for (own, label, text) in [(true, "You", q), (false, name.as_str(), a)] {
                let color = match (own, self.room.light) {
                    (true, true) => Color32::from_rgb(226, 239, 255),
                    (true, false) => Color32::from_rgb(32, 63, 110),
                    (false, true) => Color32::from_rgb(238, 239, 243),
                    _ => Color32::from_rgb(40, 43, 51),
                };
                let layout = if own {
                    egui::Layout::right_to_left(egui::Align::TOP)
                } else {
                    egui::Layout::left_to_right(egui::Align::TOP)
                };
                let bubble = ui.with_layout(layout, |ui| {
                    let width = (ui.available_width() * 0.86 - 28.).max(92.);
                    egui::Frame::new()
                        .fill(color)
                        .corner_radius(16)
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_max_width(width);
                                ui.strong(label);
                                ui.add(egui::Label::new(text).wrap().selectable(true));
                                ui.horizontal_wrapped(|ui| {
                                    if ui.small_button("Copy").clicked() {
                                        ui.ctx().copy_text(text.clone())
                                    }
                                    if ui
                                        .add_enabled(
                                            self.pending.is_none()
                                                && !self.queued
                                                && self.approval.is_none(),
                                            egui::Button::new("Reply").small(),
                                        )
                                        .clicked()
                                    {
                                        self.draft = format!(
                                            "> {} · {}\n{}",
                                            label,
                                            text.chars()
                                                .take(600)
                                                .collect::<String>()
                                                .replace('\n', " "),
                                            self.draft
                                        )
                                    }
                                    if own {
                                        let pinned = self.pins.contains(&i);
                                        if ui
                                            .small_button(if pinned { "Unpin" } else { "Pin" })
                                            .clicked()
                                        {
                                            if pinned {
                                                self.pins.retain(|&n| n != i)
                                            } else {
                                                self.pins.push(i)
                                            }
                                        }
                                    }
                                });
                            });
                        });
                });
                if own && self.jump == Some(i) {
                    bubble.response.scroll_to_me(Some(egui::Align::Center));
                    self.jump = None
                }
                ui.add_space(8.);
            }
        }
        #[cfg(not(target_os = "android"))]
        if self.pins != old_pins && self.history.active.is_some() {
            self.save_normal();
        }
        if let Some(pending) = &self.pending {
            ui.strong("You");
            ui.label(&pending.prompt);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!(
                    "Local model · waiting for reply · {}s",
                    pending.since.elapsed().as_secs()
                ));
            });
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(500));
        }
    }
    fn pet_room(&mut self, ui: &mut egui::Ui) {
        ui.heading("Companion room");
        ui.horizontal_wrapped(|ui| {
            for (i, sp) in SPECIES.iter().enumerate() {
                if ui
                    .add_enabled(
                        self.pending.is_none() && !self.queued,
                        egui::Button::image_and_text(
                            (self.portraits[i].id(), stage::fit(&self.portraits[i], 36.)),
                            sp.name,
                        )
                        .selected(self.room.active == sp.kind),
                    )
                    .on_hover_text(sp.role)
                    .clicked()
                {
                    self.apply(ui.ctx(), &[Action::Switch(i)]);
                    self.rename.clear();
                }
            }
        });
        self.stage(ui, 190.);
        self.background_picker(ui);
        if self.room.adult_conversation() {
            self.scene_controls(ui);
        }

        let p = self.room.pet();
        ui.heading(self.room.name());
        ui.label(format!(
            "{}  ·  {}",
            self.room.species().role,
            self.activity(ui.ctx()).0.label()
        ));
        ui.label(&self.notice);
        ui.horizontal_wrapped(|ui| {
            for (label, a) in [
                ("Feed", Action::Feed),
                ("Play", Action::Play),
                (
                    if p.asleep { "Wake" } else { "Rest" },
                    if p.asleep {
                        Action::Wake
                    } else {
                        Action::Sleep
                    },
                ),
            ] {
                if ui.button(label).clicked() {
                    self.apply(ui.ctx(), &[a]);
                }
            }
            if ui.button("Walk").clicked() {
                self.animate(ui.ctx(), Move::Walk)
            }
        });
        if matches!(
            self.room.species().kind,
            "Stylist" | "Fighter" | "Athlete" | "Photographer"
        ) {
            ui.collapsing("Wardrobe", |ui| {
                let adult = self.room.adult_conversation();
                let look = self.room.pet().look.visible(adult);
                for piece in wardrobe::PIECES {
                    let mut checked = look.get(piece);
                    let enabled = adult || !matches!(piece, "top" | "bottom");
                    if ui
                        .add_enabled(enabled, egui::Checkbox::new(&mut checked, piece))
                        .changed()
                    {
                        self.apply(ui.ctx(), &[Action::Dress(piece.into(), checked)]);
                    }
                }
                if ui.button("Restore original portrait").clicked() {
                    self.apply(ui.ctx(), &[Action::Dress("portrait".into(), true)]);
                }
            });
        }
        ui.weak(format!("{} meals  ·  {} games", p.meals, p.games));
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.rename)
                    .desired_width(150.)
                    .char_limit(32)
                    .hint_text("Nickname"),
            );
            if ui
                .add_enabled(
                    !self.rename.trim().is_empty() && (self.pending.is_none() && !self.queued),
                    egui::Button::new("Rename"),
                )
                .clicked()
            {
                let name = self.rename.trim().to_owned();
                self.apply(ui.ctx(), &[Action::Rename(name)]);
                self.rename.clear();
            }
        });
    }
    pub(super) fn end_scene(&mut self) {
        #[cfg(not(target_os = "android"))]
        {
            self.fleet.router.status.clear();
            self.history.reset();
        }
        voice::stop();
        self.pending.take();
        self.queued = false;
        self.approval = None;
        self.scene = None;
        self.premise.clear();
        self.turns.clear();
        self.pins.clear();
        self.jump = None;
        self.names.clear();
        self.draft.clear();
        self.notice = self.room.species().greeting.into();
    }
    fn background_picker(&mut self, ui: &mut egui::Ui) {
        let before = self.room.background;
        egui::ComboBox::from_label("Room background")
            .selected_text(before.name())
            .show_ui(ui, |ui| {
                for bg in Backdrop::ALL {
                    ui.selectable_value(&mut self.room.background, bg, bg.name());
                }
            });
        if before != self.room.background {
            self.persist()
        }
    }
    fn scene_controls(&mut self, ui: &mut egui::Ui) {
        ui.group(|ui| {
            ui.strong("Romantic scene");
            let old = self.room.scene_prefs;
            ui.horizontal_wrapped(|ui| {
                for role in Role::ALL {
                    ui.selectable_value(&mut self.room.scene_prefs.role, role, role.name());
                }
            });
            egui::ComboBox::from_label("Date setting")
                .selected_text(self.room.scene_prefs.backdrop.name())
                .show_ui(ui, |ui| {
                    for bg in Backdrop::DATES {
                        ui.selectable_value(&mut self.room.scene_prefs.backdrop, bg, bg.name());
                    }
                });
            if old.role != self.room.scene_prefs.role
                || old.backdrop != self.room.scene_prefs.backdrop
            {
                self.persist();
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.premise)
                    .char_limit(240)
                    .desired_width(f32::INFINITY)
                    .hint_text("Optional scene idea"),
            );
            if ui.button("Start a fresh scene").clicked() {
                let scene = Scene::start(
                    self.room.adult_conversation(),
                    self.room.scene_prefs,
                    &self.premise,
                );
                self.end_scene();
                self.scene = scene;
                self.tab = Tab::Chat;
                self.notice = format!(
                    "Meet {} at {}.",
                    self.room.name(),
                    self.room.scene_prefs.backdrop.name()
                );
            }
        });
    }
    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.collapsing("Built-in HyperL", |ui| {
            let revision = meshlit_native::hyperl::REVISION.trim();
            ui.monospace(format!("Native engine · {}", &revision[..12]));
            ui.weak("Desktop builds include tested source updates. Install a newer build to change this version.");
            if ui.button("Check memory budget").clicked() {
                let status = meshlit_native::hyperl::memory::snapshot().map(|s|
                    format!("{} MiB available for new work · {}% system ceiling · {} MiB reserved",
                        s.headroom() / 1048576, s.limit(), s.margin() / 1048576)
                ).unwrap_or_else(|e| e.to_string());
                ui.data_mut(|d| d.insert_temp(egui::Id::new("hyperl-budget"), status));
            }
            if let Some(status) = ui.data(|d| d.get_temp::<String>(egui::Id::new("hyperl-budget"))) {
                ui.label(status);
            }
        });
        #[cfg(not(target_os = "android"))]
        self.live_settings(ui);
        ui.add_space(6.);
        ui.strong("Appearance and sound");
        let changed = ui.checkbox(&mut self.room.light, "Light theme").changed()
            | ui.checkbox(&mut self.room.large_text, "Larger text")
                .changed()
            | ui.checkbox(&mut self.room.motion, "Animate companions")
                .changed();
        let sound_changed = ui
            .checkbox(&mut self.room.sound, "Companion sounds")
            .changed();
        if sound_changed && self.room.sound {
            sound::cue(false);
        }
        if changed || sound_changed {
            self.theme(ui.ctx());
            self.persist()
        }
        ui.separator();
        ui.collapsing("Spoken replies", |ui| {
            let mut changed = ui
                .checkbox(&mut self.room.spoken, "Read companion replies aloud")
                .changed();
            ui.horizontal_wrapped(|ui| {
                for v in voice::Voice::ALL {
                    changed |= ui
                        .selectable_value(&mut self.room.voice, v, v.name())
                        .changed();
                }
            });
            if changed {
                voice::stop();
                self.persist();
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button("Preview voice").clicked() {
                    if let Err(e) = voice::speak(self.room.voice, self.room.voice.sample()) {
                        self.error = Some(e);
                    }
                }
                if ui
                    .add_enabled(
                        !self.turns.is_empty(),
                        egui::Button::new("Replay last reply"),
                    )
                    .clicked()
                {
                    if let Some((_, last)) = self.turns.back() {
                        if let Err(e) = voice::speak(self.room.voice, last) {
                            self.error = Some(e);
                        }
                    }
                }
                if ui.button("Stop voice").clicked() {
                    voice::stop();
                }
            });
        });
        #[cfg(not(target_os = "android"))]
        self.history_settings(ui);
        #[cfg(target_os = "android")]
        {
            ui.strong("Conversation tone");
            if ui
                .checkbox(&mut self.room.mature_chat, "I am 18+ and want mature chat")
                .changed()
            {
                self.end_scene();
                self.persist();
            }
            ui.label("Available with Sable, Rook, Marina and Nila. Your local model determines its replies. Changing this setting starts a fresh chat.");
        }
        ui.separator();
        ui.strong("Composer permissions");
        ui.label("Choose how your companion handles routines you type.");
        for (i, title) in ["Companion care and selection", "App appearance"]
            .iter()
            .enumerate()
        {
            ui.label(*title);
            let grant = if i == 0 {
                &mut self.room.care
            } else {
                &mut self.room.appearance
            };
            let prev = *grant;
            ui.horizontal_wrapped(|ui| {
                for (value, name) in [
                    (Grant::Auto, "Automatic"),
                    (Grant::Ask, "Ask once per task"),
                    (Grant::Off, "Off"),
                ] {
                    ui.selectable_value(grant, value, name);
                }
            });
            if prev != *grant {
                self.persist()
            }
        }
        ui.separator();
        #[cfg(not(target_os = "android"))]
        self.model_panel(ui);
        ui.strong("Local server");
        if ui
            .checkbox(
                &mut self.room.auto_model,
                "Start bundled Qwen on the first chat message",
            )
            .changed()
        {
            self.persist()
        }
        ui.label("llama.cpp server port on this device");
        ui.horizontal_wrapped(|ui| {
            let enabled = (self.pending.is_none() && !self.queued) && self.model.is_none();
            ui.add_enabled(
                enabled,
                egui::TextEdit::singleline(&mut self.port)
                    .char_limit(5)
                    .desired_width(85.),
            );
            if ui
                .add_enabled(enabled, egui::Button::new("Save port"))
                .clicked()
            {
                if Chat::new(&self.port).is_ok() {
                    self.room.port = self.port.clone();
                    self.persist()
                } else {
                    self.error = Some("Enter a port from 1 to 65535.".into())
                }
            }
            if self.model.is_some()
                && (self.pending.is_none() && !self.queued)
                && ui.button("Unload selected model").clicked()
            {
                self.end_scene();
                self.model.take();
                self.readiness = None;
                self.model_ready = false;
                self.port = self.room.port.clone();
            }
        });
        ui.separator();
        #[cfg(not(target_os = "android"))]
        self.provider.settings(ui);
        ui.collapsing("Available composer routines",|ui|{
            ui.label("Switch to a companion by species or name, feed my pet, play with my pet, put my pet to sleep, wake my pet, rename my pet to …, light mode, dark mode, larger text, standard text, reduce motion, enable animation.");
            ui.label("Combine steps with “ and ”. Example: switch to robot and play with my pet.");});
    }
}
