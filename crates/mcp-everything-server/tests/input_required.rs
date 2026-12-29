// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! The SEP-2322 and SEP-2575 diagnostic tools, driven round by round over
//! the in-process `2026-07-28` HTTP router.
//!
//! Each test is one official scenario's exchange, written from the
//! `0.2.0` source: the same tool, keys, mock answers and judgement. The unit
//! tests under `interactive/mrtr` pin the bookkeeping; what is pinned here is
//! that a retry's `inputResponses` and `requestState` reach the handler
//! through rmcp's extractors (and, for the prompt, through the request's
//! extensions), and that the refusals come back as the HTTP statuses the
//! suite checks.
#![cfg(feature = "http")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::Body;
use axum::http::{Request, StatusCode};
use mcp_everything_server::policy::HttpSecurityPolicy;
use mcp_everything_server::server::ServedRevision;
use serde_json::{Value, json};
use tower::ServiceExt as _;

/// The suite's default envelope: all three capabilities, as
/// `DEFAULT_CLIENT_CAPABILITIES` declares them.
const ALL: &str = r#"{"sampling":{},"elicitation":{},"roots":{"listChanged":true}}"#;

/// One `/mcp` POST of a `method` request with `params` beside the envelope,
/// declaring `capabilities`; returns the status and every JSON-RPC message
/// in the body (one for JSON, one per `data:` line for SSE).
async fn post(
    method: &str,
    name: &str,
    params: &str,
    capabilities: &str,
    log_level: Option<&str>,
) -> (StatusCode, Vec<Value>) {
    let app = mcp_everything_server::http::router(
        HttpSecurityPolicy::default(),
        ServedRevision::V2026_07_28,
    );
    let level = log_level.map_or(String::new(), |level| {
        format!(r#","io.modelcontextprotocol/logLevel":"{level}""#)
    });
    let body = format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"{method}","params":{{"_meta":{{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{capabilities},"io.modelcontextprotocol/clientInfo":{{"name":"input-required-test","version":"0.0.0"}}{level}}},"name":"{name}"{params}}}}}"#
    );
    let request = Request::builder()
        .method("POST")
        .uri("/mcp")
        .header("host", "localhost")
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", "2026-07-28")
        .header("mcp-method", method)
        .header("mcp-name", name)
        .body(Body::from(body))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let frames: Vec<Value> = if text.contains("data: ") {
        text.lines()
            .filter_map(|line| line.strip_prefix("data: "))
            .map(|line| serde_json::from_str(line).expect("one JSON frame"))
            .collect()
    } else {
        vec![
            serde_json::from_str(&text)
                .unwrap_or_else(|error| panic!("not JSON ({error}): {text}")),
        ]
    };
    (status, frames)
}

/// `tools/call` of `tool` with the suite's full capability set; the one
/// response message.
async fn call(tool: &str, params: &str) -> Value {
    let (_, mut frames) = post("tools/call", tool, params, ALL, None).await;
    assert_eq!(
        frames.len(),
        1,
        "one message, no independent requests: {frames:?}"
    );
    frames.remove(0)
}

/// The retry parameters: `inputResponses` and the echoed `requestState`.
fn retry(responses: &Value, state: &Value) -> String {
    format!(r#","arguments":{{}},"inputResponses":{responses},"requestState":{state}"#)
}

fn accepted(content: &Value) -> Value {
    json!({ "action": "accept", "content": content })
}

fn text_of(result: &Value) -> &str {
    result["content"][0]["text"].as_str().expect("text content")
}

/// Round 1 of `tool`: its `InputRequiredResult`, asserted to be one.
async fn ask(tool: &str) -> Value {
    let first = call(tool, r#","arguments":{}"#).await;
    let result = first["result"].clone();
    assert_eq!(result["resultType"], "input_required", "{first}");
    assert!(result["requestState"].is_string(), "{first}");
    result
}

#[tokio::test]
async fn elicitation_asks_for_the_name_and_greets_it() {
    let result = ask("test_input_required_result_elicitation").await;
    let request = &result["inputRequests"]["user_name"];
    assert_eq!(request["method"], "elicitation/create", "{result}");
    assert_eq!(request["params"]["message"], "What is your name?");
    assert_eq!(
        request["params"]["requestedSchema"]["required"],
        json!(["name"])
    );
    let second = call(
        "test_input_required_result_elicitation",
        &retry(
            &json!({ "user_name": accepted(&json!({ "name": "Test User" })) }),
            &result["requestState"],
        ),
    )
    .await;
    assert_eq!(second["result"]["resultType"], "complete", "{second}");
    assert_eq!(text_of(&second["result"]), "Hello, Test User!");
}

#[tokio::test]
async fn a_tampered_state_is_a_json_rpc_error_not_a_result() {
    let result = ask("test_input_required_result_tampered_state").await;
    let tampered = Value::from(format!(
        "{}-TAMPERED",
        result["requestState"].as_str().unwrap()
    ));
    let second = call(
        "test_input_required_result_tampered_state",
        &retry(
            &json!({ "confirm": accepted(&json!({ "ok": true })) }),
            &tampered,
        ),
    )
    .await;
    assert_eq!(second["error"]["code"], -32602, "{second}");
    assert!(second.get("result").is_none(), "{second}");
}

#[tokio::test]
async fn an_answer_of_the_wrong_type_is_refused() {
    let result = ask("test_input_required_result_elicitation").await;
    let second = call(
        "test_input_required_result_elicitation",
        &retry(&json!({ "user_name": 12345 }), &result["requestState"]),
    )
    .await;
    assert_eq!(second["error"]["code"], -32602, "{second}");
}

#[tokio::test]
async fn unknown_keys_are_ignored_and_a_missing_key_is_re_asked() {
    let result = ask("test_input_required_result_elicitation").await;
    let wrong_key = call(
        "test_input_required_result_elicitation",
        &retry(
            &json!({ "wrong_key": accepted(&json!({ "name": "x" })) }),
            &result["requestState"],
        ),
    )
    .await;
    assert_eq!(
        wrong_key["result"]["resultType"], "input_required",
        "{wrong_key}"
    );
    assert!(wrong_key["result"]["inputRequests"]["user_name"].is_object());
    let extra = call(
        "test_input_required_result_elicitation",
        &retry(
            &json!({ "user_name": accepted(&json!({ "name": "Ada" })), "unexpected": 1 }),
            &wrong_key["result"]["requestState"],
        ),
    )
    .await;
    assert_eq!(extra["result"]["resultType"], "complete", "{extra}");
}

#[tokio::test]
async fn multi_round_asks_twice_under_different_states_then_completes() {
    let first = ask("test_input_required_result_multi_round").await;
    assert!(first["inputRequests"]["step1"].is_object(), "{first}");
    let second = call(
        "test_input_required_result_multi_round",
        &retry(
            &json!({ "step1": accepted(&json!({ "name": "Alice" })) }),
            &first["requestState"],
        ),
    )
    .await;
    let second = &second["result"];
    assert_eq!(second["resultType"], "input_required", "{second}");
    assert!(second["inputRequests"]["step2"].is_object(), "{second}");
    assert_ne!(second["requestState"], first["requestState"]);
    let third = call(
        "test_input_required_result_multi_round",
        &retry(
            &json!({ "step2": accepted(&json!({ "color": "blue" })) }),
            &second["requestState"],
        ),
    )
    .await;
    assert_eq!(third["result"]["resultType"], "complete", "{third}");
    assert_eq!(
        text_of(&third["result"]),
        "Hello, Alice! Your favorite color is blue."
    );
}

#[tokio::test]
async fn multiple_inputs_re_asks_only_what_is_missing() {
    let first = ask("test_input_required_result_multiple_inputs").await;
    let requests = first["inputRequests"].as_object().unwrap();
    assert_eq!(
        requests.keys().collect::<Vec<_>>(),
        ["client_roots", "greeting", "user_name"]
    );
    assert_eq!(requests["greeting"]["method"], "sampling/createMessage");
    assert_eq!(requests["client_roots"]["method"], "roots/list");
    let partial = call(
        "test_input_required_result_multiple_inputs",
        &retry(
            &json!({ "user_name": accepted(&json!({ "name": "Ada" })) }),
            &first["requestState"],
        ),
    )
    .await;
    let partial = &partial["result"];
    assert_eq!(partial["resultType"], "input_required", "{partial}");
    assert_eq!(
        partial["inputRequests"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        ["client_roots", "greeting"],
        "MRTR-024: only the missing keys: {partial}"
    );
    let complete = call(
        "test_input_required_result_multiple_inputs",
        &retry(
            &json!({
                "greeting": { "role": "assistant", "content": { "type": "text", "text": "Hello there!" }, "model": "test-model", "stopReason": "endTurn" },
                "client_roots": { "roots": [{ "uri": "file:///test/root", "name": "Test Root" }] }
            }),
            &partial["requestState"],
        ),
    )
    .await;
    assert_eq!(complete["result"]["resultType"], "complete", "{complete}");
    assert_eq!(
        text_of(&complete["result"]),
        "Hello, Ada! Hello there! Roots: file:///test/root (Test Root)"
    );
}

#[tokio::test]
async fn the_capability_aware_tool_never_asks_what_the_client_cannot_answer() {
    let (status, frames) = post(
        "tools/call",
        "test_input_required_result_capabilities",
        r#","arguments":{}"#,
        r#"{"sampling":{}}"#,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{frames:?}");
    let requests = frames[0]["result"]["inputRequests"].as_object().unwrap();
    assert_eq!(requests.len(), 1, "{frames:?}");
    assert!(
        requests
            .values()
            .all(|request| request["method"] == "sampling/createMessage"),
        "{frames:?}"
    );
}

#[tokio::test]
async fn a_missing_capability_is_minus_32021_over_http_400() {
    let (status, frames) = post(
        "tools/call",
        "test_missing_capability",
        r#","arguments":{}"#,
        "{}",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{frames:?}");
    let error = &frames[0]["error"];
    assert_eq!(error["code"], -32021, "{frames:?}");
    assert!(error["data"]["requiredCapabilities"]["sampling"].is_object());
}

#[tokio::test]
async fn the_logging_tool_is_silent_unless_the_request_asked() {
    let (_, silent) = post(
        "tools/call",
        "test_logging_tool",
        r#","arguments":{}"#,
        "{}",
        None,
    )
    .await;
    assert!(
        silent.iter().all(|frame| frame.get("method").is_none()),
        "LOG-008: no notifications/message without a logLevel: {silent:?}"
    );
    assert_eq!(silent.last().unwrap()["result"]["resultType"], "complete");
    let (_, asked) = post(
        "tools/call",
        "test_logging_tool",
        r#","arguments":{}"#,
        "{}",
        Some("info"),
    )
    .await;
    assert!(
        asked
            .iter()
            .any(|frame| frame["method"] == "notifications/message"),
        "a request that asked for info gets the message: {asked:?}"
    );
}

#[tokio::test]
async fn the_prompt_asks_for_its_context_and_then_answers_with_messages() {
    let (status, first) = post(
        "prompts/get",
        "test_input_required_result_prompt",
        "",
        ALL,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{first:?}");
    let result = &first[0]["result"];
    assert_eq!(result["resultType"], "input_required", "{result}");
    assert_eq!(
        result["inputRequests"]["user_context"]["method"],
        "elicitation/create"
    );
    let (_, second) = post(
        "prompts/get",
        "test_input_required_result_prompt",
        &format!(
            r#","inputResponses":{{"user_context":{}}},"requestState":{}"#,
            accepted(&json!({ "context": "testing" })),
            result["requestState"]
        ),
        ALL,
        None,
    )
    .await;
    let result = &second[0]["result"];
    assert_eq!(result["resultType"], "complete", "{result}");
    assert_eq!(
        result["messages"][0]["content"]["text"], "Context: testing",
        "{result}"
    );
}
