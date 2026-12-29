// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! The asks the diagnostic tools make and the text they answer with.
//!
//! Kept apart from the handlers so each scenario's prescribed shape — the
//! property names, the messages, the greeting — is written once and read in
//! one place.

use std::collections::BTreeMap;

use rmcp::model::{
    BooleanSchema, CallToolResponse, CallToolResult, ContentBlock, ElicitRequestParams,
    ElicitationSchema, ErrorData, PrimitiveSchemaDefinition, StringSchema,
};
// SEP-2577 deprecates Sampling; `2026-07-28` still defines it.
#[allow(deprecated)]
use rmcp::model::{CreateMessageRequestParams, SamplingMessage};
use serde_json::Value;

use super::super::mrtr::Ask;

/// A one-text-block complete result.
pub(super) fn text(text: String) -> CallToolResponse {
    CallToolResult::success(vec![ContentBlock::text(text)]).into()
}

const NULL: Value = Value::Null;

/// The gathered answer under `key`; `null` if the gathering somehow lacks
/// it, which [`super::super::mrtr::Session::gather`] guarantees it does not.
pub(super) fn answer<'a>(answers: &'a BTreeMap<String, Value>, key: &str) -> &'a Value {
    answers.get(key).unwrap_or(&NULL)
}

/// An `elicitation/create` with one required string property.
pub(super) fn string_form(
    message: &str,
    property: &str,
    description: &'static str,
) -> Result<Ask, ErrorData> {
    let schema = ElicitationSchema::builder()
        .required_property(
            property,
            PrimitiveSchemaDefinition::String(StringSchema::new().description(description)),
        )
        .build()
        .map_err(super::super::invalid_schema)?;
    Ok(form(message, schema))
}

/// The scenarios' name question: a required string `name`.
pub(super) fn name_form(message: &str) -> Result<Ask, ErrorData> {
    string_form(message, "name", "Your name")
}

/// The scenarios' confirmation: a required boolean `ok`.
pub(super) fn confirm_form(message: &str) -> Result<Ask, ErrorData> {
    let schema = ElicitationSchema::builder()
        .required_property(
            "ok",
            PrimitiveSchemaDefinition::Boolean(BooleanSchema::new().description("Confirmed")),
        )
        .build()
        .map_err(super::super::invalid_schema)?;
    Ok(form(message, schema))
}

fn form(message: &str, schema: ElicitationSchema) -> Ask {
    Ask::Elicit(ElicitRequestParams::FormElicitationParams {
        meta: None,
        message: message.to_owned(),
        requested_schema: schema,
    })
}

/// A `sampling/createMessage` of one user message.
// SEP-2577 deprecates Sampling; `2026-07-28` still defines it.
#[allow(deprecated)]
pub(super) fn sample(prompt: &str, max_tokens: u32) -> Ask {
    Ask::Sample(CreateMessageRequestParams::new(
        vec![SamplingMessage::user_text(prompt)],
        max_tokens,
    ))
}

/// The string under `content.<property>` of an accepted elicitation result.
pub(super) fn accepted<'a>(answer: &'a Value, property: &str) -> Option<&'a str> {
    answer
        .pointer(&format!("/content/{property}"))
        .and_then(Value::as_str)
}

/// "Hello, <name>!" for an accepted name; what happened instead otherwise.
pub(super) fn greeting(answer: &Value) -> String {
    accepted(answer, "name").map_or_else(
        || {
            format!(
                "No name was given (action={}).",
                answer["action"].as_str().unwrap_or("unknown")
            )
        },
        |name| format!("Hello, {name}!"),
    )
}

/// The boolean `ok` of a confirmation, as text; `declined` when absent.
pub(super) fn confirmed(answer: &Value) -> String {
    answer
        .pointer("/content/ok")
        .and_then(Value::as_bool)
        .map_or_else(|| "declined".to_owned(), |ok| ok.to_string())
}

/// "Roots: <uri> (<name>), …" from a `roots/list` result.
pub(super) fn roots_text(answer: &Value) -> String {
    let roots: Vec<String> = answer["roots"]
        .as_array()
        .map(|roots| {
            roots
                .iter()
                .map(|root| {
                    let uri = root["uri"].as_str().unwrap_or("(no uri)");
                    root["name"]
                        .as_str()
                        .map_or_else(|| uri.to_owned(), |name| format!("{uri} ({name})"))
                })
                .collect()
        })
        .unwrap_or_default();
    format!("Roots: {}", roots.join(", "))
}
