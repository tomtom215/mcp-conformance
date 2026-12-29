// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! Tests for the MRTR exchange.
//!
//! [`ask`] itself needs a live peer on its legacy branch, so what is pinned
//! here is the exchange bookkeeping — which answers a retry carries, what is
//! re-asked, and what the state it issues remembers. The stateless branch end
//! to end, including the shape of the `InputRequiredResult` on the wire, is
//! pinned by `tests/stateless_stdio.rs` and `tests/stateless_http.rs`.

use rmcp::model::ErrorCode;

use super::*;

const TOOL: &str = "test_elicitation";

fn elicit(message: &str) -> Ask {
    Ask::Elicit(ElicitRequestParams::FormElicitationParams {
        meta: None,
        message: message.to_owned(),
        requested_schema: rmcp::model::ElicitationSchema::builder()
            .required_property(
                "answer",
                rmcp::model::PrimitiveSchemaDefinition::String(rmcp::model::StringSchema::new()),
            )
            .build()
            .expect("a one-property schema"),
    })
}

fn round(state: Option<String>, responses: Option<Value>) -> Round {
    Round {
        tool: TOOL,
        state,
        responses: responses
            .map(|value| serde_json::from_value(value).expect("input responses are a map of JSON")),
    }
}

/// The state a first call's deferral issued.
fn first_state(asks: Vec<(&'static str, Ask)>) -> String {
    let mut session = Session::open(round(None, None)).unwrap();
    match session.gather(asks).unwrap() {
        Gathered::Deferred(deferred) => deferred.request_state.expect("a state is issued"),
        Gathered::Complete(_) => panic!("a first call cannot be complete"),
    }
}

#[test]
fn a_first_call_asks_for_everything_and_issues_a_state() {
    let mut session = Session::open(round(None, None)).unwrap();
    let Gathered::Deferred(deferred) = session.gather(vec![(KEY, elicit("hello"))]).unwrap() else {
        panic!("nothing was answered yet");
    };
    let requests = deferred.input_requests.expect("inputRequests");
    assert_eq!(requests.keys().collect::<Vec<_>>(), [KEY]);
    assert!(deferred.request_state.is_some());
}

#[test]
fn a_retry_carrying_the_requested_key_answers_it() {
    let state = first_state(vec![(KEY, elicit("hello"))]);
    let mut session = Session::open(round(
        Some(state),
        Some(serde_json::json!({ KEY: { "action": "accept" } })),
    ))
    .unwrap();
    let Gathered::Complete(answers) = session.gather(vec![(KEY, elicit("hello"))]).unwrap() else {
        panic!("the answer was there");
    };
    assert_eq!(answers[KEY], serde_json::json!({ "action": "accept" }));
}

#[test]
fn a_retry_carrying_someone_elses_key_is_asked_again() {
    // MRTR-024: the client sent responses, but not the one asked for. The
    // server must ask again rather than read whatever is there — a tool that
    // took the first value in the map would happily consume an answer meant
    // for a different input request.
    let state = first_state(vec![(KEY, elicit("hello"))]);
    let mut session = Session::open(round(
        Some(state.clone()),
        Some(serde_json::json!({ "other": { "action": "accept" } })),
    ))
    .unwrap();
    let Gathered::Deferred(deferred) = session.gather(vec![(KEY, elicit("hello"))]).unwrap() else {
        panic!("nothing asked for was answered");
    };
    assert!(deferred.input_requests.unwrap().contains_key(KEY));
    assert_ne!(
        deferred.request_state.unwrap(),
        state,
        "the round advances, so a trace shows two asks rather than one"
    );
}

#[test]
fn an_answer_of_the_wrong_shape_is_refused() {
    // `input-required-result-validate-input`: `12345` is not an
    // `ElicitResult`, and completing on it would mean the tool never saw a
    // form at all.
    let state = first_state(vec![(KEY, elicit("hello"))]);
    let mut session =
        Session::open(round(Some(state), Some(serde_json::json!({ KEY: 12345 })))).unwrap();
    let error = session.gather(vec![(KEY, elicit("hello"))]).unwrap_err();
    assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
    assert!(error.message.contains(KEY), "{}", error.message);
    assert!(
        error.message.contains("elicitation/create"),
        "{}",
        error.message
    );
}

#[test]
fn only_the_missing_keys_are_re_asked_and_the_answered_ones_are_carried() {
    let asks = || vec![("name", elicit("name?")), ("roots", Ask::ListRoots)];
    let state = first_state(asks());
    let mut partial = Session::open(round(
        Some(state),
        Some(serde_json::json!({ "name": { "action": "accept", "content": { "name": "Ada" } } })),
    ))
    .unwrap();
    let Gathered::Deferred(deferred) = partial.gather(asks()).unwrap() else {
        panic!("roots were not answered");
    };
    let requests = deferred.input_requests.unwrap();
    assert_eq!(requests.keys().collect::<Vec<_>>(), ["roots"]);
    // The next round answers only what was asked; the name comes from the
    // state, not from a resend.
    let mut rest = Session::open(round(
        deferred.request_state,
        Some(serde_json::json!({ "roots": { "roots": [{ "uri": "file:///r" }] } })),
    ))
    .unwrap();
    let Gathered::Complete(answers) = rest.gather(asks()).unwrap() else {
        panic!("everything is now answered");
    };
    assert_eq!(
        answers["name"],
        serde_json::json!({ "action": "accept", "content": { "name": "Ada" } }),
        "the name came from the state, not from a resend"
    );
    assert_eq!(answers.len(), 2);
}

#[test]
fn a_tampered_state_is_refused_before_anything_in_it_is_read() {
    let state = first_state(vec![(KEY, elicit("hello"))]);
    let error = Session::open(round(
        Some(format!("{state}-TAMPERED")),
        Some(serde_json::json!({ KEY: { "action": "accept" } })),
    ))
    .unwrap_err();
    assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
}

#[test]
fn a_state_issued_for_another_request_is_refused() {
    let state = first_state(vec![(KEY, elicit("hello"))]);
    let error = Session::open(Round {
        tool: "test_sampling",
        state: Some(state),
        responses: None,
    })
    .unwrap_err();
    assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
    assert!(error.message.contains(TOOL), "{}", error.message);
}

#[test]
fn responses_without_a_state_still_answer_a_first_round_ask() {
    // `input-required-result-ignore-extra-params` answers in one request,
    // echoing no state. The state carries only memory of earlier rounds, so
    // with none there is nothing to verify and the validated answer stands.
    let mut session = Session::open(round(
        None,
        Some(serde_json::json!({ KEY: { "action": "accept" }, "unexpected": 1 })),
    ))
    .unwrap();
    assert!(matches!(
        session.gather(vec![(KEY, elicit("hello"))]).unwrap(),
        Gathered::Complete(_)
    ));
}

#[test]
fn an_elicitation_ask_becomes_an_elicitation_input_request() {
    // MRTR-006: `inputRequests` values must be one of three request types, and
    // the wire form is what a client matches on.
    let wire = serde_json::to_value(elicit("hello").into_input_request()).expect("serializes");
    assert_eq!(wire["method"], "elicitation/create", "{wire}");
}

#[test]
// SEP-2577 deprecates Sampling; both revisions still define it.
#[allow(deprecated)]
fn a_sampling_ask_becomes_a_create_message_input_request() {
    let ask = Ask::Sample(CreateMessageRequestParams::new(
        vec![rmcp::model::SamplingMessage::user_text("hi")],
        100,
    ));
    let wire = serde_json::to_value(ask.into_input_request()).expect("serializes");
    assert_eq!(wire["method"], "sampling/createMessage", "{wire}");
}

#[test]
fn a_roots_ask_becomes_a_list_roots_input_request() {
    let wire = serde_json::to_value(Ask::ListRoots.into_input_request()).expect("serializes");
    assert_eq!(wire["method"], "roots/list", "{wire}");
}

#[test]
fn each_ask_accepts_exactly_its_own_result_type() {
    let elicited = serde_json::json!({ "action": "accept", "content": { "answer": "x" } });
    let sampled = serde_json::json!({
        "role": "assistant", "content": { "type": "text", "text": "Paris" },
        "model": "test-model", "stopReason": "endTurn"
    });
    let roots =
        serde_json::json!({ "roots": [{ "uri": "file:///test/root", "name": "Test Root" }] });
    assert!(elicit("q").accepts(&elicited).is_ok());
    assert!(elicit("q").accepts(&sampled).is_err());
    assert!(Ask::ListRoots.accepts(&roots).is_ok());
    assert!(Ask::ListRoots.accepts(&elicited).is_err());
    // SEP-2577 deprecates Sampling; both revisions still define it.
    #[allow(deprecated)]
    let sample = Ask::Sample(CreateMessageRequestParams::new(
        vec![rmcp::model::SamplingMessage::user_text("hi")],
        100,
    ));
    assert!(sample.accepts(&sampled).is_ok());
    assert!(sample.accepts(&roots).is_err());
}
