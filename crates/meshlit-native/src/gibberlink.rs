// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Sabbir Hassan Imon and respective contributors.

//! Bindings for the ggwave-backed audio codec.
//!
//! The C ABI lives in `core-gibberlink/src/main/cpp/include/meshlit_gibberlink.h`.
//! There is no JNI here — these are the same symbols the Kotlin used to reach
//! through `bridge.cpp`.

use std::os::raw::{c_char, c_int, c_uchar};

use crate::cstr_to_string;

/// The status codes the codec returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    InvalidHandle,
    Capacity,
    Init,
    InvalidPacket,
    TooLarge,
    EncodeFailed,
    /// The frame decoded to no usable payload. This is silence, not a fault.
    NoPayload,
    Unknown(c_int),
}

impl Status {
    pub fn from_raw(raw: c_int) -> Self {
        match raw {
            0 => Status::Ok,
            1 => Status::InvalidHandle,
            2 => Status::Capacity,
            3 => Status::Init,
            4 => Status::InvalidPacket,
            5 => Status::TooLarge,
            6 => Status::EncodeFailed,
            7 => Status::NoPayload,
            other => Status::Unknown(other),
        }
    }

    pub fn is_ok(self) -> bool {
        matches!(self, Status::Ok)
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Status::Ok => write!(f, "ok"),
            Status::InvalidHandle => write!(f, "invalid audio codec handle"),
            Status::Capacity => write!(f, "audio codec capacity reached"),
            Status::Init => write!(f, "cannot initialize audio codec"),
            Status::InvalidPacket => write!(f, "invalid audio packet"),
            Status::TooLarge => write!(f, "audio waveform limit exceeded"),
            Status::EncodeFailed => write!(f, "audio encoding failed"),
            Status::NoPayload => write!(f, "no payload in frame"),
            Status::Unknown(raw) => write!(f, "audio codec status {raw}"),
        }
    }
}

impl std::error::Error for Status {}

/// The largest payload the codec accepts, in bytes.
pub const MAX_PAYLOAD: usize = 96;
/// The largest PCM frame the codec accepts, in int16 samples.
pub const MAX_FRAME: usize = 4096;
/// The largest number of codecs that may be live at once.
pub const MAX_CODECS: usize = 4;
/// The number of samples in one codec frame.
///
/// The codec demodulates one frame at a time, so a captured waveform is
/// walked in blocks of this size.
pub const SAMPLES_PER_FRAME: usize = 1024;

extern "C" {
    fn mlgl_status_message(status: c_int) -> *const c_char;
    fn mlgl_open(status: *mut c_int) -> c_int;
    fn mlgl_close(handle: c_int);
    fn mlgl_encode(
        handle: c_int,
        payload: *const c_uchar,
        length: usize,
        pcm: *mut i16,
        capacity: usize,
        sample_count: *mut usize,
    ) -> c_int;
    fn mlgl_decode(
        handle: c_int,
        pcm: *const i16,
        sample_count: usize,
        payload: *mut c_uchar,
        capacity: usize,
        length: *mut usize,
    ) -> c_int;
}

/// The human-readable reason for a status.
pub fn status_message(status: Status) -> String {
    let raw = match status {
        Status::Ok => 0,
        Status::InvalidHandle => 1,
        Status::Capacity => 2,
        Status::Init => 3,
        Status::InvalidPacket => 4,
        Status::TooLarge => 5,
        Status::EncodeFailed => 6,
        Status::NoPayload => 7,
        Status::Unknown(raw) => raw,
    };
    cstr_to_string(unsafe { mlgl_status_message(raw) })
}

/// An open audio codec.
///
/// The codec is closed when this value is dropped, so a caller cannot leak a
/// handle by forgetting to close it.
#[derive(Debug)]
pub struct Codec {
    handle: c_int,
}

impl Codec {
    /// Open a codec.
    pub fn open() -> Result<Self, Status> {
        let mut status = 0;
        let handle = unsafe { mlgl_open(&mut status) };
        let status = Status::from_raw(status);
        if handle < 0 {
            return Err(status);
        }
        Ok(Codec { handle })
    }

    /// The codec's handle.
    pub fn handle(&self) -> c_int {
        self.handle
    }

    /// Encode a printable-ASCII payload into PCM samples.
    pub fn encode(&self, payload: &[u8]) -> Result<Vec<i16>, Status> {
        if payload.is_empty() || payload.len() > MAX_PAYLOAD {
            return Err(Status::InvalidPacket);
        }
        // 25 seconds of 48 kHz int16 audio is the codec's hard limit.
        let mut pcm = vec![0i16; 48_000 * 25];
        let mut sample_count = 0usize;
        let raw = unsafe {
            mlgl_encode(
                self.handle,
                payload.as_ptr(),
                payload.len(),
                pcm.as_mut_ptr(),
                pcm.len(),
                &mut sample_count,
            )
        };
        let status = Status::from_raw(raw);
        if !status.is_ok() {
            return Err(status);
        }
        pcm.truncate(sample_count);
        Ok(pcm)
    }

    /// Decode a single PCM frame into a payload.
    ///
    /// A frame that carries nothing usable returns `Status::NoPayload`, which
    /// is silence rather than a fault.
    ///
    /// This is the *frame* decoder: the codec demodulates one
    /// `SAMPLES_PER_FRAME` block at a time, the way a microphone capture
    /// loop feeds it. Use [`Codec::decode_stream`] to walk a whole waveform.
    pub fn decode(&self, pcm: &[i16]) -> Result<Vec<u8>, Status> {
        if pcm.is_empty() || pcm.len() > MAX_FRAME {
            return Err(Status::InvalidPacket);
        }
        let mut payload = vec![0u8; MAX_PAYLOAD];
        let mut length = 0usize;
        let raw = unsafe {
            mlgl_decode(
                self.handle,
                pcm.as_ptr(),
                pcm.len(),
                payload.as_mut_ptr(),
                payload.len(),
                &mut length,
            )
        };
        let status = Status::from_raw(raw);
        if !status.is_ok() {
            return Err(status);
        }
        payload.truncate(length);
        Ok(payload)
    }

    /// Walk a whole waveform and return the first payload it carries.
    ///
    /// The waveform is cut into [`SAMPLES_PER_FRAME`] blocks and each block
    /// is decoded in turn. Frames that carry nothing usable are skipped;
    /// the first frame that decodes cleanly wins. `Ok(None)` means the
    /// waveform was decoded end to end and held no payload at all — silence,
    /// not a fault.
    pub fn decode_stream(&self, pcm: &[i16]) -> Result<Option<Vec<u8>>, Status> {
        if pcm.is_empty() {
            return Err(Status::InvalidPacket);
        }
        for chunk in pcm.chunks(SAMPLES_PER_FRAME) {
            match self.decode(chunk) {
                Ok(payload) => return Ok(Some(payload)),
                Err(Status::NoPayload) => continue,
                Err(status) => return Err(status),
            }
        }
        Ok(None)
    }
}

impl Drop for Codec {
    fn drop(&mut self) {
        unsafe { mlgl_close(self.handle) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The codec allows only [`MAX_CODECS`] live handles, and the tests run
    /// in parallel. Every test that needs a codec takes this lock first, so
    /// the tests cannot exhaust the limit between them.
    static CODEC_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Open the one codec the tests share.
    fn shared_codec() -> (std::sync::MutexGuard<'static, ()>, Codec) {
        let guard = CODEC_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let codec = Codec::open().expect("the codec should open");
        (guard, codec)
    }

    #[test]
    fn a_codec_opens_and_closes() {
        let codec = Codec::open().expect("the codec should open");
        assert!(codec.handle() >= 0);
        drop(codec);
    }

    #[test]
    fn a_payload_encodes_to_samples() {
        let (_guard, codec) = shared_codec();
        let pcm = codec.encode(b"hello").expect("the payload should encode");
        assert!(!pcm.is_empty(), "encoding produced no samples");
    }

    #[test]
    fn a_control_character_is_refused() {
        let (_guard, codec) = shared_codec();
        assert_eq!(
            codec.encode(b"h\x01i").unwrap_err(),
            Status::InvalidPacket
        );
    }

    #[test]
    fn an_empty_payload_is_refused() {
        let (_guard, codec) = shared_codec();
        assert_eq!(codec.encode(b"").unwrap_err(), Status::InvalidPacket);
    }

    #[test]
    fn silence_decodes_to_no_payload() {
        let (_guard, codec) = shared_codec();
        let silence = vec![0i16; 512];
        assert_eq!(codec.decode(&silence).unwrap_err(), Status::NoPayload);
    }

    #[test]
    fn a_payload_survives_a_round_trip() {
        let (_guard, codec) = shared_codec();
        let pcm = codec.encode(b"hello mesh").expect("the payload should encode");
        let decoded = codec
            .decode_stream(&pcm)
            .expect("the waveform should decode")
            .expect("the waveform should carry a payload");
        assert_eq!(decoded, b"hello mesh");
    }

    #[test]
    fn a_waveform_without_a_payload_decodes_to_nothing() {
        let (_guard, codec) = shared_codec();
        let silence = vec![0i16; 8192];
        assert_eq!(codec.decode_stream(&silence).unwrap(), None);
    }

    #[test]
    fn the_codec_capacity_is_enforced() {
        let _guard = CODEC_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let _first = Codec::open();
        let _second = Codec::open();
        let _third = Codec::open();
        let _fourth = Codec::open();
        assert_eq!(Codec::open().unwrap_err(), Status::Capacity);
    }

    #[test]
    fn status_messages_are_present() {
        assert!(!status_message(Status::Capacity).is_empty());
        assert!(!status_message(Status::NoPayload).is_empty());
    }
}
