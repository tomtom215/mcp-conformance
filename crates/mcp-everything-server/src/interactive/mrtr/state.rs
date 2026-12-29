// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! Integrity-protected `requestState` (MRTR-007, MRTR-008).
//!
//! MRTR-007 says a server MUST treat `requestState` as attacker-controlled;
//! MRTR-008 says state that influences what the server does MUST be
//! integrity-protected. The state issued here now *does* influence behaviour
//! — [`Payload::carried`] is the server's memory of answers already given,
//! so a later round can build on them without asking again — so it carries a
//! tag, and a state whose tag does not verify is refused with `-32602` rather
//! than read.
//!
//! The primitive is HMAC-SHA-256 (FIPS 198-1 over FIPS 180-4) under a 32-byte
//! key drawn once per process from the OS CSPRNG. The key is per process by
//! design: this server has no persistent store, so a state only has to survive
//! as long as the server that issued it, and a restart invalidating every
//! outstanding round is the honest outcome — the client sees `-32602` and
//! starts over. The wire form is `<base64url(payload JSON)>.<64 hex digits>`
//! (RFC 4648 §5, unpadded, so the whole state is one token with nothing to
//! escape inside a JSON string); the payload is verified byte-for-byte before
//! it is decoded, so nothing in it is read until it is known to be this
//! server's own.

use std::sync::OnceLock;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, Mac as _};
use rmcp::model::ErrorData;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::Sha256;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;

type HmacSha256 = Hmac<Sha256>;

/// What a state remembers between rounds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Payload {
    /// The tool or prompt the state was issued for; a state is only valid
    /// for the request that issued it.
    pub(super) tool: String,
    /// How many `InputRequiredResult`s this exchange has produced so far.
    pub(super) round: u32,
    /// Answers already received and validated, by `inputRequests` key.
    pub(super) carried: Map<String, Value>,
}

impl Payload {
    /// The state of an exchange nothing has been asked in yet.
    pub(super) fn fresh(tool: &str) -> Self {
        Self {
            tool: tool.to_owned(),
            round: 0,
            carried: Map::new(),
        }
    }
}

/// The process-wide key, or `None` when the OS gave no randomness.
static SECRET: OnceLock<Option<[u8; 32]>> = OnceLock::new();

fn secret() -> Result<&'static [u8; 32], ErrorData> {
    SECRET
        .get_or_init(|| {
            let mut key = [0_u8; 32];
            getrandom::fill(&mut key).ok().map(|()| key)
        })
        .as_ref()
        .ok_or_else(|| {
            ErrorData::internal_error(
                "the OS provided no randomness to protect requestState with",
                None,
            )
        })
}

fn keyed() -> Result<HmacSha256, ErrorData> {
    // HMAC accepts a key of any length, so this cannot fail for a 32-byte
    // key; mapped rather than unwrapped so a future key-size change cannot
    // turn into a panic.
    HmacSha256::new_from_slice(secret()?)
        .map_err(|_| ErrorData::internal_error("requestState key has an invalid length", None))
}

/// `payload` as a `requestState` string this server will later accept.
pub(super) fn issue(payload: &Payload) -> Result<String, ErrorData> {
    let body = serde_json::to_string(payload).map_err(|error| {
        ErrorData::internal_error(
            "requestState payload is not representable",
            Some(serde_json::json!({ "error": error.to_string() })),
        )
    })?;
    let body = URL_SAFE_NO_PAD.encode(body);
    let mut mac = keyed()?;
    mac.update(body.as_bytes());
    let tag = mac.finalize().into_bytes();
    Ok(format!("{body}.{}", hex(&tag)))
}

/// The payload `state` carries, if and only if this server issued it.
///
/// Every failure is `-32602`: the client sent a parameter this server cannot
/// accept, and the message says which part of it was wrong without saying
/// anything about the key.
pub(super) fn verify(state: &str) -> Result<Payload, ErrorData> {
    let (body, tag) = state
        .rsplit_once('.')
        .ok_or_else(|| rejected("it carries no integrity tag"))?;
    let tag = unhex(tag).ok_or_else(|| rejected("its integrity tag is not hexadecimal"))?;
    let mut mac = keyed()?;
    mac.update(body.as_bytes());
    // Constant-time comparison, via the `Mac` trait.
    mac.verify_slice(&tag)
        .map_err(|_| rejected("its integrity tag does not match"))?;
    let body = URL_SAFE_NO_PAD
        .decode(body)
        .map_err(|_| rejected("its payload is not base64url"))?;
    serde_json::from_slice(&body).map_err(|_| rejected("its payload is not one this server issues"))
}

fn rejected(why: &str) -> ErrorData {
    ErrorData::invalid_params(
        format!("requestState failed integrity verification: {why}"),
        None,
    )
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            // Writing to a `String` cannot fail.
            let _ = write!(out, "{byte:02x}");
            out
        })
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.is_ascii() || text.len() % 2 != 0 {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).ok())
        .collect()
}
