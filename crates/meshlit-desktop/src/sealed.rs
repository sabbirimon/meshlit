// SPDX-License-Identifier: Apache-2.0
//! A session has no file format. A unique counter supplies one nonce per key per exchange.
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;
pub(super) struct Session {
    key: LessSafeKey,
    counter: u64,
    pub(super) messages: VecDeque<(u64, Vec<u8>)>,
    pub(super) last_input: Instant,
    pub(super) earlier: bool,
}

pub(super) const FAILURE: &str =
    "Private conversation unavailable. End this session and try again.";
pub(super) const TIMEOUT: Duration = Duration::from_secs(120);
fn nonce(id: u64) -> Nonce {
    let mut bytes = [0; 12];
    bytes[4..].copy_from_slice(&id.to_be_bytes());
    Nonce::assume_unique_for_key(bytes)
}

impl Session {
    pub(super) fn new() -> Result<Self, &'static str> {
        let mut key = Zeroizing::new([0; 32]);
        getrandom::fill(&mut *key).map_err(|_| FAILURE)?;
        let key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &*key).map_err(|_| FAILURE)?);
        Ok(Self {
            key,
            counter: 0,
            messages: VecDeque::new(),
            last_input: Instant::now(),
            earlier: false,
        })
    }

    pub(super) fn seal(&mut self, prompt: &str, answer: &str) -> Result<(), &'static str> {
        let mut data = serde_json::to_vec(&(prompt, answer)).map_err(|_| FAILURE)?;
        self.counter = self.counter.checked_add(1).ok_or(FAILURE)?;
        self.key
            .seal_in_place_append_tag(nonce(self.counter), Aad::empty(), &mut data)
            .map_err(|_| FAILURE)?;
        if self.messages.len() == 64 {
            self.messages.pop_front();
        }
        self.messages.push_back((self.counter, data));
        self.earlier = false;
        Ok(())
    }

    pub(super) fn recent(&self, limit: usize) -> Result<Vec<(String, String)>, &'static str> {
        self.messages
            .iter()
            .skip(self.messages.len().saturating_sub(limit))
            .map(|(id, data)| {
                let mut copy = Zeroizing::new(data.clone());
                let plain = self
                    .key
                    .open_in_place(nonce(*id), Aad::empty(), &mut copy)
                    .map_err(|_| FAILURE)?;
                serde_json::from_slice(plain).map_err(|_| FAILURE)
            })
            .collect()
    }
}
