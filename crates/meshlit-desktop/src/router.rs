// SPDX-License-Identifier: Apache-2.0
//! Only choose a local child. No network, prompt logs or extra inference.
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
    if lower.contains("কোড")
        || lower.contains("```")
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
            "gcc",
            "cargo",
            "bug",
            "build",
            "compile",
            "debugging",
            "lint",
            "docker",
            "kubernetes",
            "pytest",
            "golang",
            "cpp",
            "java",
            "kotlin",
            "swift",
        ])
    {
        Code
    } else if lower.contains("বিশ্লেষণ")
        || lower.contains("তুলনা")
        || has(&[
            "analysis",
            "diagnose",
            "explain",
            "benchmark",
            "evaluate",
            "diagnostics",
            "summarise",
            "investigate",
            "calculate",
            "research",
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
        ])
    {
        Analysis
    } else if mature
        && has(&[
            "adult", "romance", "romantic", "roleplay", "date", "nsfw", "intimate", "flirt",
        ])
    {
        Adult
    } else if lower.contains("গল্প")
        || has(&[
            "companion",
            "chat",
            "story",
            "roleplay",
            "romance",
            "romantic",
            "poem",
            "hello",
            "গল্প",
        ])
    {
        Companion
    } else {
        General
    }
}

// Reclassify the previous request only for short continuations. Never store prompts.
fn intent(text: &str, previous: Option<&str>, mature: bool) -> (Role, bool) {
    let task = classify(text, mature);
    if task == General
        && text.len() <= 96
        && matches!(
            text.trim()
                .trim_end_matches(['.', '!', '?'])
                .trim()
                .to_ascii_lowercase()
                .as_str(),
            "continue"
                | "go on"
                | "keep going"
                | "more"
                | "why"
                | "do it"
                | "try again"
                | "fix it"
                | "next"
                | "আরও"
                | "চালিয়ে যাও"
        )
    {
        if let Some(role @ (Code | Analysis | Companion)) = previous.map(|q| classify(q, false)) {
            return (role, true);
        }
    }
    (task, false)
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

impl Router {
    pub fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Decision engine");
            ui.selectable_value(&mut self.manual, false, "Auto");
            ui.selectable_value(&mut self.manual, true, "Selected only");
        });
        ui.weak("Auto checks running models, matches the task and keeps short follow-ups with the previous role. The last four turns follow the chat. Roles last until you quit.");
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
        let (task, continued) = if mature && self.scene.is_some() {
            (Adult, false)
        } else {
            intent(
                prompt,
                self.turns.back().map(|turn| turn.0.as_str()),
                mature,
            )
        };
        let mut models = Vec::new();
        for m in self.model.iter_mut().chain(self.fleet.parked.iter_mut()) {
            if matches!(m.process.try_wait(), Ok(None)) {
                models.push(m);
            } else if r.manual {
                return Err("The selected local model stopped. Reload it before continuing.");
            }
            if r.manual {
                break;
            }
        }
        if models.is_empty() {
            return Err("No local model is running. Reload a model in Settings.");
        }
        let roles: Vec<_> = models
            .iter()
            .map(|m| r.roles.get(&m.file).copied().unwrap_or_else(|| infer(m)))
            .collect();
        let i=choose(&roles,task,mature,r.manual).ok_or("Select a general model. Adult models require an adult human companion and mature chat. Use Selected only to keep one model for every prompt.")?;
        let chosen = &models[i];
        let reason = if r.manual {
            "Selected only".to_string()
        } else if task == roles[i] {
            format!("Auto · {task:?}")
        } else {
            format!("Auto · {task:?} → {:?} fallback", roles[i])
        };
        let context = if continued { " · follow-up" } else { "" };
        r.status = format!("{reason}{context} · {}", chosen.name());
        Ok((chosen.port.to_string(), Some(chosen.key.clone())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn followups_and_bengali() {
        assert_eq!(intent("continue!", Some("Debug Rust"), false), (Code, true));
        assert_eq!(intent("continue", None, false), (General, false));
        assert_eq!(intent("why?", Some("adult"), true), (General, false));
        assert_eq!(intent("কোড ঠিক কর", None, false), (Code, false));
        assert_eq!(intent("তুলনা কর", Some("code"), false), (Analysis, false));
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
