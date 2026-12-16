// SPDX-License-Identifier: Apache-2.0
//! Route only to authenticated local model processes. Never consult a cloud provider.
use super::*;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    General,
    Code,
    Analysis,
    Companion,
    Adult,
}
use Role::*;

fn classify(text: &str, mature: bool) -> Role {
    let lower = text.to_ascii_lowercase();
    let has = |words: &[&str]| {
        lower
            .split(|c: char| !c.is_alphanumeric())
            .any(|s| words.contains(&s))
    };
    if lower.contains("```")
        || has(&[
            "code",
            "coder",
            "coding",
            "debug",
            "function",
            "compiler",
            "python",
            "typescript",
            "sql",
            "javascript",
            "rust",
            "refactor",
            "traceback",
            "stacktrace",
            "কোড",
        ])
    {
        Code
    } else if has(&[
        "analysis",
        "analyze",
        "analyse",
        "summarize",
        "artex",
        "triage",
        "severity",
        "review",
        "reasoning",
        "reasoner",
        "math",
        "compare",
        "solve",
        "বিশ্লেষণ",
    ]) {
        Analysis
    } else if mature
        && has(&[
            "adult", "romance", "romantic", "roleplay", "nsfw", "intimate", "flirt",
        ])
    {
        Adult
    } else if has(&[
        "companion",
        "chat",
        "story",
        "roleplay",
        "romance",
        "romantic",
        "poem",
        "hello",
        "গল্প",
    ]) {
        Companion
    } else {
        General
    }
}

fn infer(m: &model::Model) -> Role {
    let name = m.name().to_ascii_lowercase();
    if name.contains("adult") || name.contains("uncensored") {
        Adult
    } else {
        classify(&name, false)
    }
}

#[derive(Default)]
pub struct Router {
    manual: bool,
    pub(super) semantic: bool,
    pending: Option<Receiver<Option<Role>>>,
    decision: Option<Option<Role>>,
    previous: Option<Role>,
    inflight: Option<Role>,
    pub(super) roles: HashMap<PathBuf, Role>,
    pub status: String,
}

fn choose(roles: &[Role], task: Role, mature: bool, manual: bool) -> Option<usize> {
    if manual {
        return roles.first().filter(|&&r| r != Adult || mature).map(|_| 0);
    }
    let find = |role| {
        roles
            .iter()
            .position(|&r| r == role && (r != Adult || mature))
    };
    find(task)
        .or_else(|| if task == Adult { find(Companion) } else { None })
        .or_else(|| find(General))
        .or_else(|| roles.iter().position(|r| *r != Adult))
        .or_else(|| {
            if mature && task == Companion {
                find(Adult)
            } else {
                None
            }
        })
}

// The classifier can only nominate ordinary chat roles. No tool, remote URL,
// process argument, permission or mature-chat decision comes from its output.
fn infer_intent(port: u16, key: &str, prompt: &str) -> Option<Role> {
    let body = serde_json::json!({
        "messages":[
            {"role":"system","content":"Classify the request. Output only one category: Code for programming or debugging, Analysis for reasoning or comparing evidence, Companion for storytelling or emotional support, General for other questions. Do not answer it."},
            {"role":"user","content":prompt.chars().take(640).collect::<String>()}
        ],
        "temperature":0,"max_tokens":6,"stream":false,
        "grammar":"root ::= \"Code\" | \"Analysis\" | \"Companion\" | \"General\"",
        "chat_template_kwargs":{"enable_thinking":false}
    });
    let client = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(std::time::Duration::from_secs(8))
        .build();
    let response = client
        .post(&format!("http://127.0.0.1:{port}/v1/chat/completions"))
        .set("Authorization", &format!("Bearer {key}"))
        .send_json(body)
        .ok()?;
    if response.status() != 200 {
        return None;
    }
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(8193)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > 8192 {
        return None;
    }
    let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    parse_intent(value["choices"][0]["message"]["content"].as_str()?)
}

fn parse_intent(label: &str) -> Option<Role> {
    match label.trim() {
        "Code" => Some(Code),
        "Analysis" => Some(Analysis),
        "Companion" => Some(Companion),
        "General" => Some(General),
        _ => None,
    }
}
fn followup(prompt: &str, previous: Option<Role>) -> Option<Role> {
    let lower = prompt.trim().to_ascii_lowercase();
    let linked = [
        "make it",
        "fix it",
        "try again",
        "explain that",
        "do that",
        "continue",
        "why",
        "what about",
        "and then",
        "show me",
        "go on",
        "can you also",
        "same for",
        "এবার",
        "আরও",
    ];
    previous.filter(|role| {
        *role != Adult
            && lower.len() < 200
            && linked.iter().any(|word| {
                lower
                    .strip_prefix(word)
                    .is_some_and(|suffix| !suffix.starts_with(char::is_alphanumeric))
            })
    })
}

impl Router {
    pub(super) fn role(&self, m: &model::Model) -> Role {
        self.roles.get(&m.file).copied().unwrap_or_else(|| infer(m))
    }
    pub(super) fn cancel(&mut self) {
        self.pending = None;
        self.decision = None;
        self.inflight = None;
        self.status.clear();
    }
    pub(super) fn reset(&mut self) {
        self.cancel();
        self.previous = None;
    }
    pub(super) fn complete(&mut self) {
        self.previous = self.inflight.take();
    }
    pub(super) fn waiting(&mut self) -> bool {
        if let Some(rx) = &self.pending {
            self.decision = Some(match rx.try_recv() {
                Ok(role) => role,
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => None,
            });
            self.pending = None;
        }
        false
    }

    fn resolved(&self, task: Role, prompt: &str) -> (Role, &'static str) {
        if task != General {
            return (task, "Auto");
        }
        if let Some(previous) = followup(prompt, self.previous) {
            return (previous, "Follow-up");
        }
        match self.decision {
            Some(Some(role)) => (role, "Local model"),
            Some(None) => (General, "Classifier unavailable"),
            None => (task, "Auto"),
        }
    }
    pub fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Decision engine");
            ui.selectable_value(&mut self.manual, false, "Auto");
            ui.selectable_value(&mut self.manual, true, "Selected only");
        });
        ui.add_enabled_ui(!self.manual, |ui| {
            ui.checkbox(&mut self.semantic, "Use a local model for unclear requests");
        });
        ui.weak("Auto follows the current topic. Optional classification sends up to 640 characters to a loaded General model on this device. It may add up to 8 seconds. Your last four turns follow the chat. Roles last until you quit.");
    }
    pub fn picker(&mut self, ui: &mut egui::Ui, m: &model::Model) {
        if infer(m) == Adult {
            ui.label("Adult · 18+");
            return;
        }
        let value = self.roles.entry(m.file.clone()).or_insert_with(|| infer(m));
        egui::ComboBox::from_id_salt(("role", m.process.id()))
            .selected_text(format!("{value:?}"))
            .show_ui(ui, |ui| {
                for r in [General, Code, Analysis, Companion, Adult] {
                    ui.selectable_value(value, r, format!("{r:?}"));
                }
            });
    }
}
impl Desktop {
    pub(super) fn plan_route(
        &mut self,
        ctx: &egui::Context,
        prompt: &str,
    ) -> Result<bool, Box<dyn Error>> {
        let has_sleeping = self.fleet.has_sleeping();
        let r = &mut self.fleet.router;
        if self.model.is_none() || r.manual {
            return Ok(false);
        }
        let mature = self.room.adult_conversation();
        let task = if mature && self.scene.is_some() {
            Adult
        } else {
            classify(prompt, mature)
        };
        let continuation = followup(prompt, r.previous);
        if r.semantic
            && !mature
            && r.decision.is_none()
            && task == General
            && continuation.is_none()
        {
            let models = self.model.iter().chain(&self.fleet.parked);
            let specialist = models
                .clone()
                .any(|m| matches!(r.role(m), Code | Analysis | Companion))
                || has_sleeping;
            if let Some(m) = models.filter(|m| specialist && r.role(m) == General).next() {
                let (port, key, prompt, ctx) =
                    (m.port, m.key.clone(), prompt.to_string(), ctx.clone());
                let (tx, rx) = mpsc::channel();
                thread::Builder::new()
                    .name("local-intent".into())
                    .spawn(move || {
                        let _ = tx.send(infer_intent(port, &key, &prompt));
                        ctx.request_repaint();
                    })?;
                r.pending = Some(rx);
                r.status = "Choosing a model locally…".into();
                return Ok(true);
            }
        }
        let (role, _) = r.resolved(task, prompt);
        if self
            .model
            .iter()
            .chain(&self.fleet.parked)
            .any(|m| r.role(m) == role)
        {
            return Ok(false);
        }
        self.wake_role(ctx, role)
    }
    pub(super) fn destination(
        &mut self,
        prompt: &str,
    ) -> Result<(String, Option<String>), &'static str> {
        let r = &mut self.fleet.router;
        if self.model.is_none() {
            r.status.clear();
            return Ok((self.port.clone(), None));
        }
        let mature = self.room.adult_conversation();
        let task = if mature && self.scene.is_some() {
            Adult
        } else {
            classify(prompt, mature)
        };
        let (task, method) = r.resolved(task, prompt);
        r.decision = None;
        let models: Vec<_> = self.model.iter().chain(&self.fleet.parked).collect();
        let roles: Vec<_> = models.iter().map(|m| r.role(m)).collect();
        let i=choose(&roles,task,mature,r.manual).ok_or("Select a general model. Adult models require an adult human companion and mature chat. Use Selected only to keep one model for every prompt.")?;
        let chosen = models[i];
        r.inflight = Some(roles[i]);
        self.fleet
            .used
            .insert(chosen.file.clone(), std::time::Instant::now());
        let reason = if r.manual {
            "Selected only".to_string()
        } else if task == roles[i] {
            format!("{method} · {task:?}")
        } else {
            format!("{method} · {task:?} → {:?} fallback", roles[i])
        };
        r.status = format!("{reason} · {}", chosen.name());
        Ok((chosen.port.to_string(), Some(chosen.key.clone())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn context_and_classifier_limits() {
        assert_eq!(followup("Make it faster", Some(Code)), Some(Code));
        assert_eq!(followup("why?", Some(Analysis)), Some(Analysis));
        assert_eq!(followup("whysoever", Some(Code)), None);
        assert_eq!(followup("Continue", Some(Adult)), None);
        assert_eq!(classify("What is the current date?", true), General);
        for invalid in ["Adult", "Code and run", "Auto", ""] {
            assert_eq!(parse_intent(invalid), None);
        }
        assert_eq!(parse_intent(" Code "), Some(Code));
        let mut router = Router::default();
        let (tx, rx) = mpsc::channel();
        router.pending = Some(rx);
        assert!(router.waiting());
        router.reset();
        assert!(tx.send(Some(Code)).is_err());
        assert!(!router.waiting());
    }
    #[test]
    fn specialist_and_manual_routes() {
        let roles = [Analysis, General, Code, Companion, Adult];
        for (prompt, i) in [
            ("Debug this Rust function", 2),
            ("ARTEX severity", 0),
            ("Tell a story", 3),
            ("Hi", 1),
            ("Romantic roleplay", 4),
        ] {
            assert_eq!(choose(&roles, classify(prompt, true), true, false), Some(i));
        }
        assert_eq!(choose(&roles, Code, true, true), Some(0));
        assert_eq!(choose(&[Companion, General], Code, false, false), Some(1));
        assert_eq!(choose(&[Code, Code], Code, false, false), Some(0));
    }
    #[test]
    fn no_accidental_mature_route() {
        for manual in [false, true] {
            assert_eq!(choose(&[Adult], Adult, false, manual), None);
        }
        assert_eq!(choose(&[Adult, General], Adult, false, false), Some(1));
        assert_eq!(choose(&[Adult], Code, true, false), None);
        assert_eq!(choose(&[Adult, General], Code, true, false), Some(1));
    }
}
