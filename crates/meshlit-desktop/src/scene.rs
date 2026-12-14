// SPDX-License-Identifier: Apache-2.0
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Backdrop {
    #[default]
    Studio,
    Garden,
    Observatory,
    Rooftop,
    Jazz,
    Beach,
}
impl Backdrop {
    pub const ALL: [Self; 6] = [
        Self::Studio,
        Self::Garden,
        Self::Observatory,
        Self::Rooftop,
        Self::Jazz,
        Self::Beach,
    ];
    pub const DATES: [Self; 3] = [Self::Rooftop, Self::Jazz, Self::Beach];
    pub fn name(self) -> &'static str {
        match self {
            Self::Studio => "Clay workshop",
            Self::Garden => "Moss garden",
            Self::Observatory => "Starlight observatory",
            Self::Rooftop => "Dhaka at dusk",
            Self::Jazz => "Candlelit jazz lounge",
            Self::Beach => "Moonlit cabana",
        }
    }
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    #[default]
    Date,
    Girlfriend,
    Boyfriend,
    Custom,
}
impl Role {
    pub const ALL: [Self; 4] = [Self::Date, Self::Girlfriend, Self::Boyfriend, Self::Custom];
    pub fn name(self) -> &'static str {
        match self {
            Self::Date => "First date",
            Self::Girlfriend => "Girlfriend",
            Self::Boyfriend => "Boyfriend",
            Self::Custom => "Custom roleplay",
        }
    }
}
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct ScenePrefs {
    pub role: Role,
    pub backdrop: Backdrop,
}
impl Default for ScenePrefs {
    fn default() -> Self {
        Self {
            role: Role::Date,
            backdrop: Backdrop::Rooftop,
        }
    }
}

pub struct Scene {
    pub prefs: ScenePrefs,
    pub premise: String,
}
impl Scene {
    pub fn start(adult: bool, prefs: ScenePrefs, premise: &str) -> Option<Self> {
        if !adult {
            return None;
        }
        Some(Self {
            prefs,
            premise: premise.trim().chars().take(240).collect(),
        })
    }
    pub fn instruction(&self) -> String {
        format!("In this fictional romantic scene between adults, play the {} role. The setting is {}. The user's scene idea is {:?}. Stay in character and follow their lead.",self.prefs.role.name(),self.prefs.backdrop.name(),self.premise)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scene_requires_an_adult_profile_and_limits_context() {
        let p = ScenePrefs::default();
        assert!(Scene::start(false, p, "coffee").is_none());
        let s = Scene::start(true, p, &"x".repeat(500)).unwrap();
        assert_eq!(s.premise.len(), 240);
        assert!(s.instruction().contains("Dhaka at dusk"));
    }
}
