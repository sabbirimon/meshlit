// SPDX-License-Identifier: Apache-2.0
//! Only normalized totals and a built-in avatar style cross the report boundary.
use super::*;
use serde_json::json;
use std::time::Duration;

#[derive(Default)]
pub struct Provider {
    endpoint: String,
    model: String,
    key: String,
}

pub fn question(counts: &str) -> String {
    format!("Prepare a short defensive triage brief from these reported counts. Prioritize owner review and remediation. Distinguish unverified observations from confirmed facts. Do not infer affected systems. {counts}")
}

fn endpoint(input: &str) -> Result<url::Url, String> {
    let url =
        url::Url::parse(input.trim()).map_err(|_| "Enter a full HTTPS chat completions URL.")?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("Use HTTPS without embedded credentials, query or fragment.".into());
    }
    Ok(url)
}

fn cloud_request(
    url: url::Url,
    model: String,
    key: String,
    style: &'static str,
    counts: String,
) -> Result<String, String> {
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(90))
        .build();
    let response = agent
        .post(url.as_str())
        .set("Authorization", &format!("Bearer {key}"))
        .send_json(
            json!({"model":model,"max_tokens":384,"stream":false,"messages":[
                {"role":"system","content":style},
                {"role":"user","content":question(&counts)}
            ]}),
        )
        .map_err(|e| match e {
            ureq::Error::Status(code, _) => {
                format!("Provider returned HTTP {code}. Check the model and credentials.")
            }
            _ => "Could not reach the configured provider over HTTPS.".to_owned(),
        })?;
    if response.status() != 200 {
        return Err("Expected a direct response from the provider.".into());
    }
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(65537)
        .read_to_end(&mut bytes)
        .map_err(|_| "Response interrupted.")?;
    if bytes.len() > 65536 {
        return Err("Provider response too large.".into());
    }
    let data: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| "Invalid provider response.")?;
    data["choices"][0]["message"]["content"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::to_owned)
        .ok_or_else(|| "No assistant text returned.".into())
}

impl Provider {
    pub fn settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("ARTEX cloud reviewer");
        ui.label("Optional OpenAI-compatible provider. Credentials stay in memory until cleared or the app exits.");
        ui.label("HTTPS chat completions URL");
        if ui
            .add(
                egui::TextEdit::singleline(&mut self.endpoint)
                    .hint_text("https://…/v1/chat/completions")
                    .desired_width(f32::INFINITY),
            )
            .changed()
        {
            self.key.clear();
        }
        ui.label("Model ID");
        ui.text_edit_singleline(&mut self.model);
        ui.label("API key");
        ui.add(egui::TextEdit::singleline(&mut self.key).password(true));
        if ui.button("Clear provider").clicked() {
            *self = Self::default();
        }
    }
    pub fn destination(&self) -> Option<String> {
        let url = endpoint(&self.endpoint).ok()?;
        if self.model.trim().is_empty()
            || self.key.is_empty()
            || !self.key.bytes().all(|b| b.is_ascii_graphic())
        {
            return None;
        }
        Some(format!(
            "{} · {}",
            url.origin().ascii_serialization(),
            self.model.trim()
        ))
    }
    pub fn submit(
        &self,
        ctx: egui::Context,
        counts: String,
        style: &'static str,
    ) -> Result<Receiver<Result<String, String>>, String> {
        let url = endpoint(&self.endpoint)?;
        let key = self.key.clone();
        let model = self.model.trim().to_owned();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(cloud_request(url, model, key, style, counts));
            ctx.request_repaint();
        });
        Ok(rx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_requires_explicit_tls_destination() {
        for value in [
            "http://example.org",
            "https://name:key@example.org",
            "https://example.org?key=123",
            "file:///tmp/abc",
        ] {
            assert!(endpoint(value).is_err());
        }
        assert!(endpoint("https://example.org/v1/chat/completions").is_ok());
    }
}
