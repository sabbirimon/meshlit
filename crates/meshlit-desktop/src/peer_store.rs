// SPDX-License-Identifier: Apache-2.0
//! One opt-in peer per profile. No invitation, endpoint or passphrase on disk.
use ring::{aead, pbkdf2};
use std::{error::Error, io::Write, num::NonZeroU32, path::Path};
use zeroize::Zeroizing;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const VERSION: &[u8] = b"MeshLitPeer1";

fn derive(pass: &str, salt: &[u8]) -> Result<aead::LessSafeKey> {
    if pass.trim().chars().count() < 12 || pass.len() > 512 {
        return Err("Choose a local passphrase of at least 12 characters.".into());
    }
    let mut raw = Zeroizing::new([0u8; 32]);
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(600_000).unwrap(),
        salt,
        pass.as_bytes(),
        raw.as_mut(),
    );
    let key = aead::UnboundKey::new(&aead::CHACHA20_POLY1305, raw.as_ref())
        .map_err(|_| "Key unavailable")?;
    Ok(aead::LessSafeKey::new(key))
}

pub fn save(path: &Path, pass: &str, secret: &str, host: bool) -> Result<()> {
    if secret.len() != 32 || !secret.bytes().all(|x| x.is_ascii_hexdigit()) {
        return Err("Bad peer credential".into());
    }
    let mut salt = [0u8; 16];
    let mut nonce = [0u8; 12];
    getrandom::fill(&mut salt).map_err(|_| "Random generator unavailable")?;
    getrandom::fill(&mut nonce).map_err(|_| "Random generator unavailable")?;
    let mut payload = vec![u8::from(host)];
    payload.extend_from_slice(secret.as_bytes());
    derive(pass, &salt)?
        .seal_in_place_append_tag(
            aead::Nonce::assume_unique_for_key(nonce),
            aead::Aad::from(VERSION),
            &mut payload,
        )
        .map_err(|_| "Encryption failed")?;
    let parent = path.parent().ok_or("Settings path unavailable")?;
    std::fs::create_dir_all(parent)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    for part in [VERSION, &salt, &nonce, &payload] {
        temp.write_all(part)?;
    }
    temp.as_file().sync_all()?;
    temp.persist_noclobber(path)
        .map_err(|_| "Cannot save peer. Forget a previous pairing first.")?;
    Ok(())
}

pub fn unlock(path: &Path, pass: &str) -> Result<(bool, Zeroizing<String>)> {
    use std::io::Read;
    let mut data = Vec::new();
    std::fs::File::open(path)?
        .take(128)
        .read_to_end(&mut data)?;
    let raw = data
        .strip_prefix(VERSION)
        .filter(|v| v.len() == 16 + 12 + 33 + 16)
        .ok_or("Invalid peer record")?;
    let mut payload = Zeroizing::new(raw[28..].to_vec());
    let nonce =
        aead::Nonce::try_assume_unique_for_key(&raw[16..28]).map_err(|_| "Invalid nonce")?;
    let plain = derive(pass, &raw[..16])?
        .open_in_place(nonce, aead::Aad::from(VERSION), &mut payload)
        .map_err(|_| "Incorrect passphrase or changed peer record")?;
    Ok((
        plain[0] == 1,
        Zeroizing::new(std::str::from_utf8(&plain[1..])?.to_owned()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encrypted_peer_lifecycle() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("peer");
        let secret = meshlit_native::link::invite().unwrap();
        let pass = "test-only passphrase";
        save(&file, pass, &secret, true).unwrap();
        assert!(save(&file, pass, &secret, false).is_err());
        let mut bytes = std::fs::read(&file).unwrap();
        assert!(!bytes.windows(32).any(|b| b == secret.as_bytes()));
        assert!(unlock(&file, "wrong passphrase").is_err());
        let (host, recovered) = unlock(&file, pass).unwrap();
        assert!(host && recovered.as_str() == secret);
        bytes[50] ^= 1;
        std::fs::write(&file, bytes).unwrap();
        assert!(unlock(&file, pass).is_err());
        std::fs::remove_file(&file).unwrap();
        assert!(unlock(&file, pass).is_err());
    }
}
