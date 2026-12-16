// SPDX-License-Identifier: Apache-2.0
use serde_json::{json, Value};
use std::{error::Error, io::Read, num::NonZeroU16};

// Both clients talk to an operator-selected port on this computer.
pub(crate) fn post(
    port: NonZeroU16,
    path: &str,
    body: Value,
    bearer: Option<&str>,
    limit: usize,
) -> Result<Value, Box<dyn Error>> {
    // Cold prompt evaluation can take several minutes on CPU-only Android devices.
    // The UI can still cancel the isolated chat worker immediately.
    let timeout = if cfg!(target_os = "android") && path == "/v1/chat/completions" {
        600
    } else {
        120
    };
    post_timed(port, path, body, bearer, limit, timeout)
}

pub(crate) fn post_timed(
    port: NonZeroU16,
    path: &str,
    body: Value,
    bearer: Option<&str>,
    limit: usize,
    timeout: u64,
) -> Result<Value, Box<dyn Error>> {
    let mut request = minreq::post(format!("http://127.0.0.1:{port}{path}"))
        .with_timeout(timeout)
        .with_max_redirects(0)
        .with_max_headers_size(16 * 1024)
        .with_max_status_line_length(1024)
        .with_header("Content-Type", "application/json")
        .with_body(body.to_string());
    if let Some(token) = bearer {
        request = request.with_header("Authorization", format!("Bearer {token}"));
    }
    let response = request.send_lazy()?;
    if response.status_code != 200 {
        return Err(format!("local service returned HTTP {}", response.status_code).into());
    }
    let mut bytes = Vec::new();
    Read::take(response, limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err("local response exceeds byte limit".into());
    }
    Ok(serde_json::from_slice(&bytes)?)
}

pub fn crawl(port: &str, url: &str) -> Result<(), Box<dyn Error>> {
    let port: NonZeroU16 = port.parse()?;
    if url.len() > 4096 || !url.starts_with("https://") {
        return Err("choose a public HTTPS URL on a configured domain".into());
    }
    let token = std::env::var("MESHLIT_CRAWL_TOKEN").unwrap_or_default();
    if token.len() < 32 || !token.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("set MESHLIT_CRAWL_TOKEN to the companion credential".into());
    }
    let result = post(
        port,
        "/crawl",
        json!({"url": url, "max_chars": 32000}),
        Some(&token),
        256 * 1024,
    )?;
    if result["untrusted_content"] != true {
        return Err("crawler response is missing its untrusted-content marker".into());
    }
    let state = result["state"]
        .as_str()
        .ok_or("crawler response missing state")?;
    println!("{}", serde_json::to_string(&result)?);
    if state != "ok" {
        return Err(format!("crawler reported {state}").into());
    }
    Ok(())
}
