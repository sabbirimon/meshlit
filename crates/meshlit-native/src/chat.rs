// SPDX-License-Identifier: Apache-2.0
use serde_json::json;
use std::{collections::VecDeque, error::Error, num::NonZeroU16};

const MAX_PROMPT_BYTES: usize = 8192;
const MAX_REPLY_BYTES: usize = 64 * 1024;
const MAX_TURNS: usize = 4;

pub struct Chat {
    port: NonZeroU16,
    turns: VecDeque<(String, String)>,
}

impl Chat {
    pub fn new(port: &str) -> Result<Self, Box<dyn Error>> {
        let port = port.parse::<NonZeroU16>()?;
        Ok(Self {
            port,
            turns: VecDeque::new(),
        })
    }

    /// Restore recent completed turns when a desktop request starts in a fresh process.
    pub fn restore(&mut self, turns: Vec<(String, String)>) -> Result<(), Box<dyn Error>> {
        if turns.len() > MAX_TURNS
            || turns
                .iter()
                .any(|(q, a)| q.len() > MAX_PROMPT_BYTES || a.len() > MAX_REPLY_BYTES)
        {
            return Err("conversation exceeds the local context limit".into());
        }
        self.turns = turns.into();
        Ok(())
    }

    pub fn clear(&mut self) {
        self.turns.clear();
    }

    pub fn ask(&mut self, prompt: &str) -> Result<String, Box<dyn Error>> {
        self.ask_with_voice(prompt, "")
    }

    pub fn ask_with_voice(&mut self, prompt: &str, voice: &str) -> Result<String, Box<dyn Error>> {
        self.ask_authenticated(prompt, voice, None)
    }

    pub fn ask_authenticated(
        &mut self,
        prompt: &str,
        voice: &str,
        key: Option<&str>,
    ) -> Result<String, Box<dyn Error>> {
        if voice.len() > 4096 {
            return Err("companion instructions too long".into());
        }
        if prompt.trim().is_empty() || prompt.len() > MAX_PROMPT_BYTES {
            return Err("enter 1 to 8192 UTF-8 bytes".into());
        }
        let mut messages = Vec::new();
        if !voice.is_empty() {
            messages.push(json!({"role":"system","content":voice}));
        }
        for (user, assistant) in &self.turns {
            messages.push(json!({"role": "user", "content": user}));
            messages.push(json!({"role": "assistant", "content": assistant}));
        }
        messages.push(json!({"role": "user", "content": prompt}));
        let body = json!({"messages": messages, "max_tokens": 256, "chat_template_kwargs":{"enable_thinking":false}, "stream": false});
        let reply = super::companion::post(
            self.port,
            "/v1/chat/completions",
            body,
            key,
            MAX_REPLY_BYTES,
        )?;
        let text = reply["choices"][0]["message"]["content"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or("empty model reply")?;
        if self.turns.len() == MAX_TURNS {
            self.turns.pop_front();
        }
        self.turns.push_back((prompt.to_owned(), text.to_owned()));
        Ok(text.to_owned())
    }
}

/// The isolated UI worker reads one bounded request from standard input.
pub fn worker(port: &str) -> Result<(), Box<dyn Error>> {
    use std::io::Read;
    let mut data = Vec::new();
    std::io::stdin().take(2_097_153).read_to_end(&mut data)?;
    if data.len() > 2_097_152 {
        return Err("conversation too large".into());
    }
    let payload: serde_json::Value = serde_json::from_slice(&data)?;
    type Request = (Vec<(String, String)>, String, String, Option<String>);
    let (turns, prompt, voice, key): Request = match payload.as_array().map(Vec::len) {
        Some(2) => {
            let (t, p) = serde_json::from_value(payload)?;
            (t, p, String::new(), None)
        }
        Some(3) => {
            let (t, p, v) = serde_json::from_value(payload)?;
            (t, p, v, None)
        }
        Some(4) => serde_json::from_value(payload)?,
        _ => return Err("invalid chat request".into()),
    };
    if key
        .as_ref()
        .is_some_and(|k| k.len() != 64 || !k.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err("invalid local session credential".into());
    }
    let mut chat = Chat::new(port)?;
    chat.restore(turns)?;
    println!(
        "{}",
        serde_json::to_string(&chat.ask_authenticated(&prompt, &voice, key.as_deref())?)?
    );
    Ok(())
}
