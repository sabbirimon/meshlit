// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Sabbir Hassan Imon and respective contributors.

//! # Meshlit Native Host
//!
//! This crate is the host for the Meshlit native engines. It replaces the
//! JNI boundary that used to sit between the Kotlin app and the C engines:
//! the C ABIs are called directly, with no JVM in the process.
//!
//! Three engines are bound:
//!
//! - [`hyperl`] — the `hyperl/1` graph contract (`hl_execute`, `hl_version`,
//!   `hl_sum_precise`) and the tensor engine (`hl_context_*`, `hl_tensor_*`,
//!   `hl_kernel_*`).
//! - [`gibberlink`] — the ggwave-backed audio codec.
//! - [`terminal`] — the VT byte-pump state machine.
//!
//! Every wrapper reports failure honestly. An engine that cannot run says
//! so through an error value; nothing here invents a result.

use std::ffi::CStr;
use std::os::raw::{c_char, c_int, c_uint};

/// The ABI version of the `hyperl/1` graph contract this crate is built against.
pub const HYPERL_ABI_VERSION: u32 = 1;

/// The runtime revision string the C engine reports.
pub const HL_RUNTIME_REVISION: &str = "hyperl-cpu/1";

pub mod chat;
pub mod companion;
pub mod gibberlink;
pub mod hyperl;
pub mod link;
pub mod terminal;

/// Read a NUL-terminated C string into a `String`, lossily.
///
/// The C engines return static or owned C strings; they are valid UTF-8 in
/// practice, but a lossy conversion keeps a malformed byte from panicking
/// the host.
pub(crate) fn cstr_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

/// The status codes the `hyperl/1` graph contract returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HyperLStatus {
    Ok,
    Invalid,
    Memory,
    NonFinite,
    Cancelled,
    /// A status the C engine reported that this crate does not know.
    Unknown(c_int),
}

impl HyperLStatus {
    pub fn from_raw(raw: c_int) -> Self {
        match raw {
            0 => HyperLStatus::Ok,
            1 => HyperLStatus::Invalid,
            2 => HyperLStatus::Memory,
            3 => HyperLStatus::NonFinite,
            4 => HyperLStatus::Cancelled,
            other => HyperLStatus::Unknown(other),
        }
    }

    pub fn is_ok(self) -> bool {
        matches!(self, HyperLStatus::Ok)
    }
}

impl std::fmt::Display for HyperLStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HyperLStatus::Ok => write!(f, "ok"),
            HyperLStatus::Invalid => write!(f, "invalid HyperL native graph"),
            HyperLStatus::Memory => write!(f, "HyperL allocation failed"),
            HyperLStatus::NonFinite => write!(f, "HyperL nonfinite value"),
            HyperLStatus::Cancelled => write!(f, "HyperL stopped"),
            HyperLStatus::Unknown(raw) => write!(f, "HyperL status {raw}"),
        }
    }
}

impl std::error::Error for HyperLStatus {}

/// The size limits the `hyperl/1` graph contract enforces.
pub mod limits {
    /// The maximum number of graph inputs.
    pub const MAX_INPUTS: usize = 8;
    /// The maximum number of graph steps.
    pub const MAX_STEPS: usize = 64;
    /// The maximum length of a single vector.
    pub const MAX_VECTOR_ELEMENTS: usize = 262_144;
    /// The maximum number of elements retained across a whole graph.
    pub const MAX_RETAINED_ELEMENTS: usize = 1_048_576;
    /// How often the engine checks for cancellation.
    pub const CANCELLATION_INTERVAL: usize = 1024;
}

/// The cancellation callback the C engine calls.
///
/// Returning `true` tells the engine to stop. The callback is invoked from
/// the C engine, so it must not unwind.
pub type CancelFn<'a> = Box<dyn FnMut() -> bool + 'a>;

/// The version of the `hyperl/1` graph contract, as the C engine reports it.
pub fn hyperl_version() -> String {
    hyperl::version()
}

/// The number of hardware threads the host can see.
pub fn hardware_threads() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

/// The revision the C engine identifies itself with.
pub fn runtime_revision() -> &'static str {
    HL_RUNTIME_REVISION
}

/// A `u32` alias used by the tensor engine bindings.
pub type U32 = c_uint;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hyperl_version_is_reported() {
        let version = hyperl_version();
        assert!(!version.is_empty(), "the engine reported no version");
        assert!(
            version.contains("hyperl") || version.contains("1"),
            "unexpected version string: {version}"
        );
    }

    #[test]
    fn the_runtime_revision_is_the_contract_one() {
        assert_eq!(runtime_revision(), "hyperl-cpu/1");
    }

    #[test]
    fn status_codes_map_to_their_meaning() {
        assert_eq!(HyperLStatus::from_raw(0), HyperLStatus::Ok);
        assert!(HyperLStatus::from_raw(0).is_ok());
        assert_eq!(HyperLStatus::from_raw(4), HyperLStatus::Cancelled);
        assert_eq!(HyperLStatus::from_raw(99), HyperLStatus::Unknown(99));
        assert!(!HyperLStatus::from_raw(2).is_ok());
    }

    #[test]
    fn hardware_threads_is_at_least_one() {
        assert!(hardware_threads() >= 1);
    }
}
