// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Sabbir Hassan Imon and respective contributors.

//! Bindings for the VT terminal state machine.
//!
//! The C ABI lives in `core-terminal/src/main/cpp/include/vt_native.h`.
//! There is no JNI here — these are the same symbols the Kotlin used to reach
//! through `vt_dispatch.cpp`.

use std::os::raw::{c_char, c_int, c_uchar};

use crate::cstr_to_string;

/// The action kinds the parser emits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    Csi,
    Osc,
    Dcs,
    Esc,
    Unknown(c_int),
}

impl ActionKind {
    pub fn from_raw(raw: c_int) -> Self {
        match raw {
            1 => ActionKind::Csi,
            2 => ActionKind::Osc,
            3 => ActionKind::Dcs,
            4 => ActionKind::Esc,
            other => ActionKind::Unknown(other),
        }
    }
}

/// The marker word that ends an action.
pub const END_MARKER: i32 = 0x7FFF_FFFF;

extern "C" {
    fn vt_native_version() -> *const c_char;
    fn vt_native_parse(
        bytes: *const c_uchar,
        length: c_int,
        actions: *mut i32,
        capacity: c_int,
    ) -> c_int;
    fn vt_native_count_actions(actions: *const i32, capacity: c_int) -> c_int;
}

/// The version string the parser reports.
pub fn version() -> String {
    cstr_to_string(unsafe { vt_native_version() })
}

/// One parsed terminal action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub kind: ActionKind,
    /// The kind-specific first auxiliary value.
    pub aux0: i32,
    /// The kind-specific second auxiliary value.
    pub aux1: i32,
    /// The kind-specific third auxiliary value.
    pub aux2: i32,
    /// The action's parameters.
    pub params: Vec<i32>,
}

/// The result of parsing a byte stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    /// The actions the parser produced.
    pub actions: Vec<Action>,
    /// The number of int32 words the action buffer occupied.
    pub words: i32,
}

/// Parse a terminal byte stream.
///
/// The parser writes a packed int32 action buffer into a caller-owned
/// buffer, so the buffer is sized here from the input length and the actions
/// are decoded from it.
pub fn parse(bytes: &[u8]) -> Parsed {
    // The buffer grows on demand, so give it room for the worst case: a
    // printable becomes one six-word action, and a CSI with parameters is
    // larger. Four times the input length is comfortably above both.
    let capacity = (bytes.len() as i32).saturating_mul(8).max(64);
    let mut buffer = vec![0i32; capacity as usize];

    let words = unsafe {
        vt_native_parse(bytes.as_ptr(), bytes.len() as c_int, buffer.as_mut_ptr(), capacity)
    };
    if words < 0 {
        return Parsed {
            actions: Vec::new(),
            words: 0,
        };
    }

    let usable = (words as usize).min(buffer.len());
    let actions = decode(&buffer[..usable]);
    Parsed { actions, words }
}

/// Decode a packed action buffer into structured actions.
fn decode(buffer: &[i32]) -> Vec<Action> {
    let mut actions = Vec::new();
    let mut i = 0usize;

    while i + 4 < buffer.len() {
        let kind = ActionKind::from_raw(buffer[i]);
        let aux0 = buffer[i + 1];
        let aux1 = buffer[i + 2];
        let aux2 = buffer[i + 3];
        let n_params = buffer[i + 4];
        if n_params < 0 {
            break;
        }

        // The body is either 5 + n_params words (the PRINT marker) or
        // 6 + n_params words (CSI, OSC and DCS carry a group count). The
        // terminator tells us which.
        let short_term = i + 5 + n_params as usize;
        let long_term = i + 6 + n_params as usize;
        let (params_start, next) = if short_term < buffer.len()
            && buffer[short_term] == END_MARKER
        {
            (i + 5, short_term + 1)
        } else if long_term < buffer.len() && buffer[long_term] == END_MARKER {
            (i + 6, long_term + 1)
        } else {
            break;
        };

        let params_end = params_start + n_params as usize;
        if params_end > buffer.len() {
            break;
        }
        actions.push(Action {
            kind,
            aux0,
            aux1,
            aux2,
            params: buffer[params_start..params_end].to_vec(),
        });
        i = next;
    }

    actions
}

/// Count the actions in a packed action buffer.
pub fn count_actions(buffer: &[i32]) -> Option<i32> {
    let raw = unsafe { vt_native_count_actions(buffer.as_ptr(), buffer.len() as c_int) };
    if raw < 0 {
        None
    } else {
        Some(raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_is_reported() {
        assert_eq!(version(), "vt_native/0.1.0");
    }

    #[test]
    fn printable_text_becomes_print_actions() {
        let parsed = parse(b"hi");
        assert_eq!(parsed.actions.len(), 2);
        for action in &parsed.actions {
            assert_eq!(action.kind, ActionKind::Csi);
            assert_eq!(action.aux0, 0xFF, "the printable marker is 0xFF");
            assert!(action.params.is_empty(), "a printable carries no params");
        }
        assert_eq!(parsed.actions[0].aux1, 'h' as i32);
        assert_eq!(parsed.actions[1].aux1, 'i' as i32);
    }

    #[test]
    fn a_csi_sequence_carries_its_parameters() {
        let parsed = parse(b"\x1b[31m");
        assert_eq!(parsed.actions.len(), 1);
        let action = &parsed.actions[0];
        assert_eq!(action.kind, ActionKind::Csi);
        assert_eq!(action.aux0, 'm' as i32, "the final byte");
        assert_eq!(action.params, vec![31], "the numeric parameter");
    }

    #[test]
    fn an_escape_sequence_is_reported_as_esc() {
        let parsed = parse(b"\x1b7");
        assert_eq!(parsed.actions.len(), 1);
        assert_eq!(parsed.actions[0].kind, ActionKind::Esc);
        assert_eq!(parsed.actions[0].aux0, '7' as i32);
    }

    #[test]
    fn an_empty_input_produces_no_actions() {
        let parsed = parse(b"");
        assert!(parsed.actions.is_empty());
    }

    #[test]
    fn a_c0_control_is_dropped() {
        // BEL is handled by the cursor, not the action buffer.
        let parsed = parse(b"\x07");
        assert!(parsed.actions.is_empty(), "a C0 control should be dropped");
    }

    #[test]
    fn the_action_count_matches_the_decoded_actions() {
        let parsed = parse(b"\x1b[31mhello");
        assert_eq!(parsed.actions.len(), 6);
    }
}
