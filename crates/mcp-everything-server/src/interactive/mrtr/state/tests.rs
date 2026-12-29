// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! Tests for the integrity-protected state: what verifies, what is refused,
//! and that a refusal says `-32602` and nothing about the key.

use rmcp::model::ErrorCode;

use super::*;

fn payload() -> Payload {
    let mut carried = Map::new();
    carried.insert(
        "step1".to_owned(),
        serde_json::json!({ "action": "accept" }),
    );
    Payload {
        tool: "test_multi_round".to_owned(),
        round: 2,
        carried,
    }
}

#[test]
fn an_issued_state_verifies_to_the_payload_it_was_issued_for() {
    let state = issue(&payload()).unwrap();
    assert_eq!(verify(&state).unwrap(), payload());
}

#[test]
fn the_wire_form_is_one_token_a_base64url_payload_and_a_sixty_four_digit_tag() {
    let state = issue(&payload()).unwrap();
    assert!(
        state
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte)),
        "nothing a JSON string would have to escape: {state}"
    );
    let (body, tag) = state.rsplit_once('.').unwrap();
    assert_eq!(tag.len(), 64, "{tag}");
    assert!(tag.bytes().all(|byte| byte.is_ascii_hexdigit()), "{tag}");
    let parsed: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(body).unwrap()).unwrap();
    assert_eq!(parsed["tool"], "test_multi_round", "{body}");
    assert_eq!(parsed["round"], 2, "{body}");
}

#[test]
fn the_suites_tampering_is_refused_with_invalid_params() {
    // `input-required-result-tampered-state` appends `-TAMPERED` to the
    // state it was given; the tag then is not hexadecimal.
    let state = format!("{}-TAMPERED", issue(&payload()).unwrap());
    let error = verify(&state).unwrap_err();
    assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
    assert!(error.message.contains("integrity"), "{}", error.message);
}

#[test]
fn a_payload_edited_under_a_valid_tag_is_refused() {
    // The attack MRTR-008 is about: keep the tag, change what it protects.
    let state = issue(&payload()).unwrap();
    let (body, tag) = state.rsplit_once('.').unwrap();
    let decoded = String::from_utf8(URL_SAFE_NO_PAD.decode(body).unwrap()).unwrap();
    let edited = format!(
        "{}.{tag}",
        URL_SAFE_NO_PAD.encode(decoded.replace("\"round\":2", "\"round\":7"))
    );
    let error = verify(&edited).unwrap_err();
    assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
    assert!(
        error.message.contains("does not match"),
        "{}",
        error.message
    );
}

#[test]
fn states_the_server_never_issued_are_refused() {
    for forged in ["", "test_elicitation:1", "{}.", ".", "{\"tool\":\"x\"}.00"] {
        let error = verify(forged).unwrap_err();
        assert_eq!(error.code, ErrorCode::INVALID_PARAMS, "{forged:?}");
    }
}

#[test]
fn a_refusal_names_the_parameter_but_not_the_key() {
    let error = verify("nonsense").unwrap_err();
    assert!(
        error.message.starts_with("requestState"),
        "{}",
        error.message
    );
    assert!(error.data.is_none());
}

#[test]
fn hex_round_trips() {
    let bytes: Vec<u8> = (0..=255).collect();
    assert_eq!(unhex(&hex(&bytes)).unwrap(), bytes);
    assert_eq!(unhex("0g"), None);
    assert_eq!(unhex("abc"), None);
    assert_eq!(unhex("ÿÿ"), None);
}
