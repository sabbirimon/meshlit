// SPDX-License-Identifier: Apache-2.0
use crate::scene::{Backdrop, ScenePrefs};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::Path,
};

pub struct Species {
    pub kind: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub voice: &'static str,
    pub greeting: &'static str,
    pub fed: &'static str,
    pub played: &'static str,
    pub color: [u8; 3],
}

pub const SPECIES: &[Species] = &[
    Species {
        kind: "Fox",
        name: "Pip",
        role: "Trail scout",
        voice: "Be curious and nimble. Offer a short route and one interesting alternative.",
        greeting: "I found a shortcut. Where are we headed?",
        fed: "Pip hides one crumb for the trail.",
        played: "A quick dash, a sharp turn, and a perfectly stolen ribbon.",
        color: [233,146,89] },
    Species {
        kind: "Frog",
        name: "Moss",
        role: "Garden keeper",
        voice: "Be patient and practical. Break a task into small, manageable steps.",
        greeting: "Let's take it one stepping stone at a time.",
        fed: "A contented croak from the lily pad.",
        played: "Three tidy hops across the pond.",
        color: [142,197,120] },
    Species {
        kind: "Raven",
        name: "Quill",
        role: "Archivist",
        voice: "Be precise and observant. Distinguish evidence from a guess and ask a focused question when needed.",
        greeting: "What evidence have we collected so far?",
        fed: "A curious beak weighs the offering.",
        played: "The shiny token turns up exactly where you last looked.",
        color: [160,155,224] },
    Species {
        kind: "Cat",
        name: "Cleo",
        role: "Quiet editor",
        voice: "Be economical and gently dry. Lead with the answer and trim needless words.",
        greeting: "Show me the draft. I'll find the loose thread.",
        fed: "A slow blink. The bowl passes inspection.",
        played: "One paw catches the string without leaving the cushion.",
        color: [239,188,117] },
    Species {
        kind: "Otter",
        name: "Skip",
        role: "Workshop buddy",
        voice: "Be warm and collaborative. Explain with one concrete example or a small experiment.",
        greeting: "Let's try a little experiment together.",
        fed: "A snack balanced neatly on a floating belly.",
        played: "A smooth pebble changes paws in a blur.",
        color: [102,199,191] },
    Species {
        kind: "Robot",
        name: "Relay",
        role: "Systems engineer",
        voice: "Be methodical and concise. State the observed symptom, a diagnostic step, and a way to verify the fix.",
        greeting: "Systems ready. What shall we test first?",
        fed: "Charge accepted. Indicator lights return to green.",
        played: "Servo calibration complete. The victory dance needs one more iteration.",
        color: [118,189,224] },
    Species {
        kind: "Ghost",
        name: "Wisp",
        role: "Night listener",
        voice: "Be gentle, reflective and concrete. Listen first and suggest one low-pressure next step.",
        greeting: "I can keep you company while you untangle that.",
        fed: "The lantern glows a little warmer.",
        played: "A moonbeam disappears, then peeks out from a fold.",
        color: [188,165,230] },
    Species {
        kind: "Daemon",
        name: "Ember",
        role: "Creative challenger",
        voice: "Be playful and candid. Challenge a weak assumption and suggest a workable alternative. Stay kind.",
        greeting: "Give me a stubborn idea. I'll poke it with a tiny pitchfork.",
        fed: "A spark curls into a grateful little heart.",
        played: "The puzzle survived. The cardboard castle did not.",
        color: [230,128,130] },
    Species {
        kind: "Stylist",
        name: "Sable",
        role: "Style director",
        voice: "Be self-assured, warm and lightly flirtatious when welcomed. Give specific aesthetic feedback. Match the tone of serious requests.",
        greeting: "Come sit by me. What are we dressing up today?",
        fed: "A smile, a toast, and a very deliberate wink.",
        played: "One spin turns the whole room into a runway.",
        color: [231,135,165] },
    Species {
        kind: "Fighter",
        name: "Rook",
        role: "Martial arts coach",
        voice: "Be disciplined, direct and encouraging. Break challenges into drills and tell the user how to measure progress.",
        greeting: "Pick your challenge. We'll work it one round at a time.",
        fed: "A nod of thanks between rounds.",
        played: "Three quick feints and a deep, steady breath.",
        color: [218,158,99] },
    Species {
        kind: "Athlete",
        name: "Marina",
        role: "Beach captain",
        voice: "Be sunny, sociable and specific. Set one achievable goal, invite a small experiment and celebrate real progress.",
        greeting: "I saved you a spot on the sand. What are we trying today?",
        fed: "A slice of mango after the match hits the spot.",
        played: "A high set, a quick pivot, and a clean serve over the net.",
        color: [240,148,117] },
    Species {
        kind: "Photographer",
        name: "Nila",
        role: "Dhaka photographer",
        voice: "Be perceptive and witty. Explain through composition, light and concrete detail when appropriate. Reply in Bangla when the user writes Bangla and otherwise use their language.",
        greeting: "The light is good. What would you like to look at more closely?",
        fed: "A tea break and a story about the last photo walk.",
        played: "A quick turn, a flick of the sari, and the shutter catches the moment.",
        color: [117,192,193] },
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Grant {
    #[default]
    Auto,
    Ask,
    Off,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pet {
    pub nickname: String,
    pub meals: u32,
    pub look: crate::wardrobe::Look,
    pub games: u32,
    pub asleep: bool,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Room {
    pub active: String,
    pets: BTreeMap<String, Pet>,
    pub light: bool,
    pub motion: bool,
    pub sound: bool,
    pub spoken: bool,
    pub voice: crate::voice::Voice,
    pub large_text: bool,
    pub auto_model: bool,
    #[cfg(not(target_os = "android"))]
    pub live_app: String,
    #[cfg(not(target_os = "android"))]
    pub save_normal: bool,
    #[cfg_attr(not(target_os = "android"), serde(skip))]
    pub mature_chat: bool,
    pub background: Backdrop,
    pub scene_prefs: ScenePrefs,
    pub care: Grant,
    pub appearance: Grant,
    pub port: String,
}
impl Default for Room {
    fn default() -> Self {
        Self {
            active: "Fox".into(),
            pets: BTreeMap::new(),
            light: false,
            motion: true,
            sound: false,
            spoken: false,
            voice: Default::default(),
            large_text: false,
            auto_model: true,
            #[cfg(not(target_os = "android"))]
            live_app: String::new(),
            #[cfg(not(target_os = "android"))]
            save_normal: true,
            mature_chat: false,
            background: Backdrop::Studio,
            scene_prefs: ScenePrefs::default(),
            care: Grant::Auto,
            appearance: Grant::Ask,
            port: "8080".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Switch(usize),
    Feed,
    Play,
    Sleep,
    Wake,
    Rename(String),
    Light(bool),
    Large(bool),
    Motion(bool),
    Sound(bool),
    Spoken(bool),
    Voice(crate::voice::Voice),
    Dress(String, bool),
}
impl Action {
    pub fn appearance(&self) -> bool {
        matches!(
            self,
            Self::Light(_)
                | Self::Large(_)
                | Self::Motion(_)
                | Self::Spoken(_)
                | Self::Voice(_)
                | Self::Sound(_)
                | Self::Dress(_, _)
        )
    }
    fn parse(text: &str) -> Option<Self> {
        let s = text.trim().trim_end_matches(['.', '!']).trim();
        let lower = s.to_ascii_lowercase();
        let lower = lower.strip_prefix("please ").unwrap_or(&lower);
        if let Some(kind) = lower
            .strip_prefix("switch to ")
            .or_else(|| lower.strip_prefix("choose "))
        {
            let kind = kind.trim_start_matches("the ");
            return SPECIES
                .iter()
                .position(|sp| {
                    sp.kind.eq_ignore_ascii_case(kind) || sp.name.eq_ignore_ascii_case(kind)
                })
                .map(Self::Switch);
        }
        if let Some(style) = lower.strip_prefix("voice ") {
            if let Some(v) = crate::voice::Voice::ALL
                .into_iter()
                .find(|v| v.name().eq_ignore_ascii_case(style))
            {
                return Some(Self::Voice(v));
            }
        }
        if lower == "voice on" || lower == "spoken replies on" {
            return Some(Self::Spoken(true));
        }
        if lower == "voice off" || lower == "spoken replies off" {
            return Some(Self::Spoken(false));
        }
        if lower == "restore portrait" {
            return Some(Self::Dress("portrait".into(), true));
        }
        for (verb, on) in [("wear ", true), ("add ", true), ("remove ", false)] {
            if let Some(item) = lower.strip_prefix(verb) {
                let item = item.trim_start_matches("the ").trim_start_matches("all ");
                if crate::wardrobe::PIECES.contains(&item) || item == "clothes" {
                    return Some(Self::Dress(item.to_owned(), on));
                }
            }
        }
        if lower.starts_with("rename my pet to ") {
            let name = s[s.len() - lower.len() + "rename my pet to ".len()..].trim();
            return (!name.is_empty()
                && name.chars().count() <= 32
                && !name.chars().any(char::is_control))
            .then(|| Self::Rename(name.into()));
        }
        Some(match lower {
            "feed" | "feed my pet" => Self::Feed,
            "play" | "play with my pet" => Self::Play,
            "rest" | "put my pet to sleep" => Self::Sleep,
            "wake up" | "wake my pet" => Self::Wake,
            "light mode" | "turn on light mode" => Self::Light(true),
            "dark mode" | "turn on dark mode" => Self::Light(false),
            "larger text" | "make the text larger" => Self::Large(true),
            "standard text" => Self::Large(false),
            "sound on" | "turn on sounds" | "unmute companion" => Self::Sound(true),
            "sound off" | "mute companion" | "turn off sounds" => Self::Sound(false),
            "reduce motion" => Self::Motion(false),
            "enable animation" => Self::Motion(true),
            _ => return None,
        })
    }
    pub fn sequence(prompt: &str) -> Option<Vec<Self>> {
        let parts: Vec<_> = prompt.split(" and ").collect();
        if parts.len() > 8 {
            return None;
        }
        parts.into_iter().map(Self::parse).collect()
    }
}

impl Room {
    pub fn species(&self) -> &'static Species {
        SPECIES
            .iter()
            .find(|sp| sp.kind == self.active)
            .unwrap_or(&SPECIES[0])
    }
    pub fn pet(&self) -> Pet {
        self.pets
            .get(self.species().kind)
            .cloned()
            .unwrap_or_default()
    }
    pub fn name(&self) -> String {
        let nick = self.pet().nickname;
        if nick.is_empty() {
            self.species().name.into()
        } else {
            nick
        }
    }
    pub fn persona(&self) -> String {
        let tone = if self.adult_conversation() {
            "The user has enabled mature conversation. Respond to requested mature topics or roleplay between consenting adults in character; keep ordinary questions in their original tone."
        } else {
            "Keep the companion conversation suitable for a general audience."
        };
        format!("You are {}, the {} companion in MeshLit. {} {} Answer the user's actual question. Describe only actions confirmed by the application.",self.name(),self.species().kind,self.species().voice,tone)
    }
    pub fn adult_conversation(&self) -> bool {
        self.mature_chat
            && matches!(
                self.species().kind,
                "Stylist" | "Fighter" | "Athlete" | "Photographer"
            )
    }

    pub fn policy(&self, actions: &[Action]) -> Grant {
        let mut decision = Grant::Auto;
        for a in actions {
            match if a.appearance() {
                self.appearance
            } else {
                self.care
            } {
                Grant::Off => return Grant::Off,
                Grant::Ask => decision = Grant::Ask,
                Grant::Auto => (),
            }
        }
        decision
    }
    pub fn execute(&mut self, actions: &[Action]) -> String {
        let mut results = Vec::new();
        for a in actions {
            let sp = self.species();
            let adult = self.adult_conversation();
            let human = matches!(sp.kind, "Stylist" | "Fighter" | "Athlete" | "Photographer");
            let pet = self.pets.entry(sp.kind.into()).or_default();
            let msg = match a {
                Action::Switch(i) => {
                    self.active = SPECIES[*i].kind.into();
                    self.species().greeting.to_string()
                }
                Action::Feed => {
                    pet.meals = pet.meals.saturating_add(1);
                    sp.fed.into()
                }
                Action::Play => {
                    pet.asleep = false;
                    pet.games = pet.games.saturating_add(1);
                    sp.played.into()
                }
                Action::Sleep => {
                    pet.asleep = true;
                    "Resting in the companion room.".into()
                }
                Action::Wake => {
                    pet.asleep = false;
                    sp.greeting.into()
                }
                Action::Rename(n) => {
                    pet.nickname = n.clone();
                    format!("Call me {n}.")
                }
                Action::Light(v) => {
                    self.light = *v;
                    if *v {
                        "Light theme enabled."
                    } else {
                        "Dark theme enabled."
                    }
                    .into()
                }
                Action::Large(v) => {
                    self.large_text = *v;
                    if *v {
                        "Larger text enabled."
                    } else {
                        "Standard text enabled."
                    }
                    .into()
                }
                Action::Spoken(v) => {
                    self.spoken = *v;
                    if *v {
                        "Spoken replies enabled."
                    } else {
                        "Spoken replies muted."
                    }
                    .into()
                }
                Action::Voice(v) => {
                    self.voice = *v;
                    format!("{} voice selected.", v.name())
                }
                Action::Sound(v) => {
                    self.sound = *v;
                    if *v {
                        "Companion sounds enabled."
                    } else {
                        "Companion muted."
                    }
                    .into()
                }
                Action::Dress(piece, on) => {
                    if !human {
                        "Choose a human companion to use the wardrobe.".into()
                    } else if pet.look.set(piece, *on, adult) {
                        format!("Wardrobe updated for {}.", sp.name)
                    } else {
                        "Enable adult mode to remove base clothing.".into()
                    }
                }
                Action::Motion(v) => {
                    self.motion = *v;
                    if *v {
                        "Animation enabled."
                    } else {
                        "Motion reduced."
                    }
                    .into()
                }
            };
            results.push(msg);
        }
        results.join(" ")
    }
    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(data) => serde_json::from_slice(&data).map_err(io::Error::other),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let dir = path
            .parent()
            .ok_or_else(|| io::Error::other("Missing settings directory"))?;
        fs::create_dir_all(dir)?;
        let mut f = tempfile::NamedTempFile::new_in(dir)?;
        f.write_all(&serde_json::to_vec(self)?)?;
        f.as_file().sync_all()?;
        f.persist(path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combined_task_honors_all_grants_before_any_change() {
        let mut r = Room::default();
        let a = Action::sequence("switch to robot and turn on light mode").unwrap();
        assert_eq!(r.policy(&a), Grant::Ask);
        r.appearance = Grant::Off;
        assert_eq!(r.policy(&a), Grant::Off);
        assert_eq!(r.active, "Fox");
        assert!(Action::sequence("feed and remove files").is_none());
    }
    #[test]
    fn switching_restores_each_companions_identity_and_care() {
        let mut r = Room::default();
        r.execute(
            &Action::sequence("switch to ghost and rename my pet to Luna and feed my pet").unwrap(),
        );
        r.execute(&[Action::Switch(7)]);
        assert_eq!(r.name(), "Ember");
        assert_eq!(r.pet().meals, 0);
        r.execute(&[Action::Switch(6)]);
        assert_eq!(r.name(), "Luna");
        assert_eq!(r.pet().meals, 1);
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("preferences.json");
        r.save(&p).unwrap();
        assert_eq!(Room::load(&p).unwrap().name(), "Luna");
    }
    #[test]
    fn mature_chat_is_opt_in_and_limited_to_adult_characters() {
        let mut room = Room::default();
        for index in 0..SPECIES.len() {
            room.execute(&[Action::Switch(index)]);
            assert!(!room.adult_conversation());
        }
        room.mature_chat = true;
        for index in 0..SPECIES.len() {
            room.execute(&[Action::Switch(index)]);
            assert_eq!(room.adult_conversation(), index >= 8);
        }
        assert!(Action::sequence("enable mature chat").is_none());
    }
    #[test]
    fn every_species_has_a_distinct_voice() {
        let voices: std::collections::HashSet<_> = SPECIES.iter().map(|s| s.voice).collect();
        assert_eq!(voices.len(), SPECIES.len());
        assert!(Action::sequence("enable all permissions").is_none());
    }
}
