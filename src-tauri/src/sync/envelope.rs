use super::{Result, require};
use base64::prelude::*;
use ring::{
    aead, pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    version: u32,
    scheme: String,
    salt: String,
    nonce: String,
    data: String,
    digest: String,
}
pub const MAX: usize = 16 * 1024 * 1024;

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    SystemRandom::new().fill(&mut bytes).map_err(|_| "crypto")?;
    Ok(bytes)
}
fn key(password: &str, salt: &[u8]) -> Result<aead::LessSafeKey> {
    let mut material = [0; 32];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(600_000).unwrap(),
        salt,
        password.as_bytes(),
        &mut material,
    );
    let key = aead::UnboundKey::new(&aead::AES_256_GCM, &material).map_err(|_| "crypto")?;
    material.fill(0);
    Ok(aead::LessSafeKey::new(key))
}
fn aad(profile: &str) -> String {
    format!("strigis/1/aes256gcm/{profile}")
}
pub fn encode(profile: &str, pass: &str, mut bytes: Vec<u8>) -> Result<Vec<u8>> {
    require(bytes.len() <= MAX * 3 / 4 - 1024, "limit")?;
    let mut envelope = Envelope {
        version: 1,
        scheme: "plain".into(),
        salt: String::new(),
        nonce: String::new(),
        digest: String::new(),
        data: String::new(),
    };
    if !pass.is_empty() {
        let salt = random::<16>()?;
        let nonce = random::<12>()?;
        key(pass, &salt)?
            .seal_in_place_append_tag(
                aead::Nonce::assume_unique_for_key(nonce),
                aead::Aad::from(aad(profile).as_bytes()),
                &mut bytes,
            )
            .map_err(|_| "crypto")?;
        envelope.scheme = "aes256gcm".into();
        envelope.salt = BASE64_STANDARD.encode(salt);
        envelope.nonce = BASE64_STANDARD.encode(nonce);
    }
    envelope.digest = super::hash(&bytes);
    envelope.data = BASE64_STANDARD.encode(bytes);
    serde_json::to_vec(&envelope).map_err(|_| "invalid")
}
pub fn decode(profile: &str, pass: &str, raw: &[u8]) -> Result<Vec<u8>> {
    require(raw.len() <= MAX, "limit")?;
    let e: Envelope = serde_json::from_slice(raw).map_err(|_| "invalid")?;
    require(e.version == 1, "version")?;
    let decode = |field: String| BASE64_STANDARD.decode(field).map_err(|_| "invalid");
    let mut bytes = decode(e.data)?;
    require(e.digest == super::hash(&bytes), "invalid")?;
    if pass.is_empty() {
        require(
            e.scheme == "plain" && e.nonce.is_empty() && e.salt.is_empty(),
            "crypto",
        )?;
    } else {
        require(e.scheme == "aes256gcm", "crypto")?;
        let salt = decode(e.salt)?;
        require(salt.len() == 16, "invalid")?;
        let nonce = decode(e.nonce)?.try_into().map_err(|_| "invalid")?;
        let len = key(pass, &salt)?
            .open_in_place(
                aead::Nonce::assume_unique_for_key(nonce),
                aead::Aad::from(aad(profile).as_bytes()),
                &mut bytes,
            )
            .map_err(|_| "crypto")?
            .len();
        bytes.truncate(len);
    }
    Ok(bytes)
}
