// SPDX-License-Identifier: Apache-2.0
//! Hardware qualification host. Request secrets travel through stdin only.
//! See docs/MAC_R7_LINK.md for the procedure and session boundaries.
#[path = "../src/peer_store.rs"]
mod peer_store;
use meshlit_native::link::{self, Mode};
use std::{
    error::Error,
    io::{stdin, Read},
    path::PathBuf,
};
use zeroize::Zeroizing;

fn main() -> Result<(), Box<dyn Error>> {
    let mut s = Zeroizing::new(String::new());
    stdin().take(4097).read_to_string(&mut s)?;
    if s.len() > 4096 {
        return Err("Oversized request".into());
    }
    let (route, operation, path, pass, invite, port, bearer): (
        String,
        String,
        PathBuf,
        String,
        String,
        u16,
        String,
    ) = serde_json::from_str(&s)?;
    let pass = Zeroizing::new(pass);
    let bearer = Zeroizing::new(bearer);
    let token = if operation == "remember" {
        Zeroizing::new(invite)
    } else {
        let (host, secret) = peer_store::unlock(&path, &pass)?;
        if !host {
            return Err("Host record expected".into());
        }
        secret
    };
    let prompt = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "What is 9 plus 6? Reply only with the number.".to_owned());
    let mode = match operation.as_str() {
        "remember" => Mode::Remember,
        "resume" => Mode::Resume,
        "team" if port != 0 && bearer.len() == 64 => Mode::Team {
            prompt: &prompt,
            port,
            bearer: &bearer,
        },
        _ => return Err("Invalid operation".into()),
    };
    let out = link::run(true, &route, &token, mode, true)?;
    if let Some(secret) = out.secret {
        peer_store::save(&path, &pass, &Zeroizing::new(secret), true)?;
    }
    println!(
        "{}",
        serde_json::json!({"rtt_us":out.times,"answer":out.answer,"attempts":out.attempts})
    );
    Ok(())
}
