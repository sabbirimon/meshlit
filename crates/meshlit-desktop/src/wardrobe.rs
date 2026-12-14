// SPDX-License-Identifier: Apache-2.0
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub enabled: bool,
    pub top: bool,
    pub bottom: bool,
    pub jacket: bool,
    pub necklace: bool,
    pub tattoo: bool,
}
impl Default for Look {
    fn default() -> Self {
        Self {
            enabled: false,
            top: true,
            bottom: true,
            jacket: false,
            necklace: false,
            tattoo: false,
        }
    }
}
pub const PIECES: [&str; 5] = ["top", "bottom", "jacket", "necklace", "tattoo"];
impl Look {
    pub fn get(&self, piece: &str) -> bool {
        match piece {
            "top" => self.top,
            "bottom" => self.bottom,
            "jacket" => self.jacket,
            "necklace" => self.necklace,
            "tattoo" => self.tattoo,
            _ => false,
        }
    }
    pub fn set(&mut self, piece: &str, value: bool, adult: bool) -> bool {
        if !value && !adult && matches!(piece, "top" | "bottom" | "clothes") {
            return false;
        }
        match piece {
            "portrait" => {
                self.enabled = false;
                return true;
            }
            "top" => self.top = value,
            "bottom" => self.bottom = value,
            "jacket" => self.jacket = value,
            "necklace" => self.necklace = value,
            "tattoo" => self.tattoo = value,
            "clothes" => {
                self.top = value;
                self.bottom = value;
                self.jacket = value;
            }
            _ => return false,
        }
        self.enabled = true;
        true
    }
    pub fn visible(mut self, adult: bool) -> Self {
        if !adult {
            self.top = true;
            self.bottom = true;
        }
        self
    }
}
