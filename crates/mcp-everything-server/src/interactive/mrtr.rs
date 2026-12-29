// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! Multi Round-Trip Requests (SEP-2322), and the one seam that hides which
//! era a tool is running in.
//!
//! `2026-07-28` forbids the mechanism the interactive tools were built on.
//! MRTR-001 requires server-to-client requests to go "using the MRTR pattern",
//! and the two transport pages state the prohibition directly: a server MUST
//! NOT send independent JSON-RPC requests on a response stream (TRAN-066) or
//! write them to `stdout` (TRAN-120). So `elicitation/create` cannot be *sent*
//! at this revision — it is *returned*, inside an `InputRequiredResult`, and
//! the client retries the original call carrying its answer.
//!
//! That inverts control: the older flow awaits a value mid-execution, the
//! newer one returns and is called again. [`Interaction`] is the shape that
//! lets one tool body express both — [`ask`] either produces the answer (the
//! legacy round trip, or a retry that already carries it) or produces the
//! result to hand back so the client can go and get it.
//!
//! Tools that exist only at `2026-07-28` use the seam underneath it directly:
//! a [`Session`] opens the exchange the retry belongs to — verifying the
//! `requestState` it echoed — and [`Session::gather`] asks for several inputs
//! at once, re-asking only what is still missing (MRTR-024) and remembering,
//! in the state it issues, what has already been answered.
//!
//! **Both eras stay live.** `2025-11-25` has no MRTR, and the official suite's
//! elicitation and sampling scenarios drive the server-initiated form; the
//! branch here is the served revision, so neither surface can drift into the
//! other's shape.

use std::collections::BTreeMap;

use rmcp::RoleServer;
use rmcp::model::{
    ElicitRequest, ElicitRequestParams, ElicitResult, ErrorData, InputRequest, InputRequests,
    InputRequiredResult, InputResponses,
};
// SEP-2577 deprecates Sampling and Roots; both revisions still define them.
#[allow(deprecated)]
use rmcp::model::{
    CreateMessageRequest, CreateMessageRequestParams, CreateMessageResult, ListRootsRequest,
    ListRootsResult,
};
use rmcp::service::RequestContext;
use serde_json::Value;

use crate::server::ServedRevision;

mod state;
use state::Payload;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;

/// The `inputRequests` key [`ask`] assigns.
///
/// MRTR-005 requires keys unique "within the scope of the request", and every
/// tool on this seam asks for exactly one thing — so one key is the whole
/// namespace, and a constant is more honest than a counter that would only
/// ever reach one.
const KEY: &str = "input";

/// What a tool needs from the client, and how far it got.
pub(super) enum Interaction {
    /// The answer, as the client's raw result. Opaque `Value` because that is
    /// what an MRTR retry carries — `InputResponses` is a map of JSON, since
    /// the heterogeneous client-result union cannot be a typed map value — and
    /// because giving the legacy path the same type keeps one formatter for
    /// both eras rather than two that could disagree.
    Answered(Value),
    /// Nothing yet: hand this back and the client will retry with the answer.
    Deferred(InputRequiredResult),
}

/// A server-to-client request, in whichever direction this revision sends it.
pub(super) enum Ask {
    /// `elicitation/create`.
    Elicit(ElicitRequestParams),
    /// `sampling/createMessage`.
    // SEP-2577 deprecates Sampling; both revisions still define it.
    #[allow(deprecated)]
    Sample(CreateMessageRequestParams),
    /// `roots/list`.
    ListRoots,
}

impl Ask {
    /// This ask as an MRTR `inputRequests` entry.
    // SEP-2577 deprecates Sampling and Roots; both revisions still define them.
    #[allow(deprecated)]
    fn into_input_request(self) -> InputRequest {
        match self {
            Self::Elicit(params) => InputRequest::Elicitation(ElicitRequest::new(params)),
            Self::Sample(params) => InputRequest::CreateMessage(CreateMessageRequest::new(params)),
            Self::ListRoots => InputRequest::ListRoots(ListRootsRequest::default()),
        }
    }

    /// The method this ask would be sent as.
    pub(super) const fn method(&self) -> &'static str {
        match self {
            Self::Elicit(_) => "elicitation/create",
            Self::Sample(_) => "sampling/createMessage",
            Self::ListRoots => "roots/list",
        }
    }

    /// `Ok` when `answer` has the shape of the result this ask's method
    /// returns; the reason otherwise.
    ///
    /// Checked against rmcp's own result types, so "a valid elicitation
    /// result" means exactly what the SDK's client would have produced — and
    /// a `12345` where an `ElicitResult` belongs is refused (`-32602`) rather
    /// than formatted into a "complete" result that never saw a form.
    // SEP-2577 deprecates Sampling and Roots; both revisions still define them.
    #[allow(deprecated)]
    fn accepts(&self, answer: &Value) -> Result<(), String> {
        let parsed = match self {
            Self::Elicit(_) => serde_json::from_value::<ElicitResult>(answer.clone()).map(drop),
            Self::Sample(_) => {
                serde_json::from_value::<CreateMessageResult>(answer.clone()).map(drop)
            }
            Self::ListRoots => serde_json::from_value::<ListRootsResult>(answer.clone()).map(drop),
        };
        parsed.map_err(|error| format!("is not a {} result: {error}", self.method()))
    }
}

/// Obtains `ask`'s answer by the mechanism `revision` defines.
///
/// `round` is what the client re-sent from the previous round; both of its
/// optional fields are `None` on a first call.
pub(super) async fn ask(
    context: &RequestContext<RoleServer>,
    revision: ServedRevision,
    round: Round,
    ask: Ask,
) -> Result<Interaction, ErrorData> {
    if !revision.is_stateless() {
        return legacy(context, ask).await.map(Interaction::Answered);
    }
    let mut session = Session::open(round)?;
    match session.gather(vec![(KEY, ask)])? {
        Gathered::Complete(mut answers) => answers
            .remove(KEY)
            .map(Interaction::Answered)
            .ok_or_else(|| {
                ErrorData::internal_error("a complete gathering lacks the key it gathered", None)
            }),
        Gathered::Deferred(deferred) => Ok(Interaction::Deferred(deferred)),
    }
}

/// What a `tools/call` (or `prompts/get`) carried from the previous MRTR
/// round.
pub(super) struct Round {
    /// The tool being called, which names the state this server issues.
    pub(super) tool: &'static str,
    /// The `requestState` the client echoed back, if any.
    pub(super) state: Option<String>,
    /// The `inputResponses` the client supplied, if any.
    pub(super) responses: Option<InputResponses>,
}

/// One exchange as the server sees it: what earlier rounds established, and
/// what this round brought.
#[derive(Debug)]
pub(super) struct Session {
    payload: Payload,
    responses: InputResponses,
}

/// What [`Session::gather`] produced.
#[derive(Debug)]
pub(super) enum Gathered {
    /// Every asked key has a validated answer, by key.
    Complete(BTreeMap<String, Value>),
    /// At least one key is still unanswered: the `InputRequiredResult`
    /// asking for exactly those, with the state the client must echo.
    Deferred(InputRequiredResult),
}

impl Session {
    /// Opens the exchange `round` belongs to.
    ///
    /// A `requestState` is verified before anything in it is read ([`state`]),
    /// and must have been issued for this same request. A retry that carries
    /// `inputResponses` but no state is an exchange with no memory: its
    /// answers are still read, validated and used, because the state carries
    /// only what earlier rounds established — a client that answers a
    /// first-round ask in one request, echoing nothing, has given the server
    /// everything it would have asked for (the suite's
    /// `input-required-result-ignore-extra-params` does exactly this).
    pub(super) fn open(round: Round) -> Result<Self, ErrorData> {
        let Round {
            tool,
            state,
            responses,
        } = round;
        let Some(state) = state else {
            return Ok(Self {
                payload: Payload::fresh(tool),
                responses: responses.unwrap_or_default(),
            });
        };
        let payload = state::verify(&state)?;
        if payload.tool != tool {
            return Err(ErrorData::invalid_params(
                format!(
                    "requestState was issued for {}, not for {tool}",
                    payload.tool
                ),
                None,
            ));
        }
        Ok(Self {
            payload,
            responses: responses.unwrap_or_default(),
        })
    }

    /// The answers to `asks`, or the result that asks for the missing ones.
    ///
    /// Each key is answered by this round's `inputResponses` first (validated
    /// against the ask's result type), then by what an earlier round carried.
    /// Anything still missing is re-asked — only that, per MRTR-024 — and the
    /// state issued with the re-ask carries every answer gathered so far, so
    /// the client never has to resend what it already sent.
    pub(super) fn gather(&mut self, asks: Vec<(&'static str, Ask)>) -> Result<Gathered, ErrorData> {
        let mut answers = BTreeMap::new();
        let mut missing = InputRequests::new();
        for (key, ask) in asks {
            if let Some(answer) = self.responses.get(key) {
                ask.accepts(answer).map_err(|why| {
                    ErrorData::invalid_params(format!("inputResponses.{key} {why}"), None)
                })?;
                self.payload.carried.insert(key.to_owned(), answer.clone());
                answers.insert(key.to_owned(), answer.clone());
            } else if let Some(answer) = self.payload.carried.get(key) {
                answers.insert(key.to_owned(), answer.clone());
            } else {
                missing.insert(key.to_owned(), ask.into_input_request());
            }
        }
        if missing.is_empty() {
            return Ok(Gathered::Complete(answers));
        }
        self.payload.round = self.payload.round.saturating_add(1);
        let state = state::issue(&self.payload)?;
        Ok(Gathered::Deferred(InputRequiredResult::new(
            Some(missing),
            Some(state),
        )))
    }
}

/// The `2025-11-25` flow: send the request and await the client's answer.
async fn legacy(context: &RequestContext<RoleServer>, ask: Ask) -> Result<Value, ErrorData> {
    let what = ask.method();
    // SEP-2577 deprecates Sampling and Roots; both revisions still define them.
    #[allow(deprecated)]
    let result = match ask {
        Ask::Elicit(params) => context
            .peer
            .create_elicitation(params)
            .await
            .map(serde_json::to_value),
        Ask::Sample(params) => context
            .peer
            .create_message(params)
            .await
            .map(serde_json::to_value),
        Ask::ListRoots => context.peer.list_roots().await.map(serde_json::to_value),
    };
    let value = result.map_err(|error| {
        ErrorData::internal_error(
            format!("{what} failed"),
            Some(serde_json::json!({ "error": error.to_string() })),
        )
    })?;
    value.map_err(|error| {
        ErrorData::internal_error(
            format!("{what} result is not representable"),
            Some(serde_json::json!({ "error": error.to_string() })),
        )
    })
}
