// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! The three tools the `server-stateless` scenario (SEP-2575) calls by name.
//!
//! Each exists so one requirement can be exercised against a real handler:
//! that an undeclared capability is refused with `-32021` and HTTP 400, that
//! a tool which asks for input puts nothing but the `InputRequiredResult` on
//! the response stream, and that a tool which would log stays silent for a
//! request that asked for no `logLevel`.

use rmcp::handler::server::tool::{InputResponses, RequestState};
use rmcp::model::{CallToolResponse, ErrorData};
// SEP-2577 deprecates Logging; `2026-07-28` still defines `notifications/message`.
#[allow(deprecated)]
use rmcp::model::{LoggingLevel, LoggingMessageNotificationParam};
use rmcp::service::RequestContext;
use rmcp::{RoleServer, tool, tool_router};

use super::super::capability::{self, Required};
use super::super::mrtr::{Gathered, Round, Session};
use super::shape::{accepted, answer, string_form, text};
use crate::server::EverythingServer;

/// Requires `sampling`; the scenario calls it with no capabilities declared.
pub(super) const MISSING_CAPABILITY: &str = "test_missing_capability";
/// Asks for input; the scenario reads the response stream it comes back on.
pub(super) const STREAMING_ELICITATION: &str = "test_streaming_elicitation";
/// Logs at `info` when the request allows it.
pub(super) const LOGGING: &str = "test_logging_tool";

#[tool_router(router = tool_router_sep2575, vis = "pub(crate)")]
impl EverythingServer {
    /// `sep-2575-missing-capability-http-400` and
    /// `sep-2575-server-rejects-undeclared-capability`: needs `sampling`, so
    /// a request whose `clientCapabilities` is `{}` is refused with `-32021`
    /// naming `sampling` — which rmcp's HTTP layer carries as a 400.
    ///
    /// # Errors
    ///
    /// `-32021` without the `sampling` capability.
    #[tool(
        name = "test_missing_capability",
        description = "Requires the sampling capability, so an undeclared one is refused with -32021 (SEP-2575)"
    )]
    pub async fn test_missing_capability(
        &self,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        capability::require(&context, self.revision(), Required::Sampling)?;
        Ok(text(
            "The sampling capability was declared; nothing was asked of it.".to_owned(),
        ))
    }

    /// `sep-2575-http-server-no-independent-requests-on-stream`: asks for
    /// `input` by `elicitation/create`, so the only thing on the response
    /// stream is the `InputRequiredResult` — never an independent request.
    ///
    /// # Errors
    ///
    /// `-32021` without the `elicitation` capability; `-32602` on a tampered
    /// `requestState` or an answer that is not an elicitation result.
    #[tool(
        name = "test_streaming_elicitation",
        description = "Asks for input through an InputRequiredResult; the response stream carries nothing else (SEP-2575)"
    )]
    pub async fn test_streaming_elicitation(
        &self,
        RequestState(state): RequestState,
        InputResponses(responses): InputResponses,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        capability::require(&context, self.revision(), Required::Elicitation)?;
        let mut session = Session::open(Round {
            tool: STREAMING_ELICITATION,
            state,
            responses,
        })?;
        let answers = match session.gather(vec![(
            "input",
            string_form("Anything to add?", "note", "A note from the caller")?,
        )])? {
            Gathered::Complete(answers) => answers,
            Gathered::Deferred(deferred) => return Ok(deferred.into()),
        };
        Ok(text(format!(
            "Noted: {}",
            accepted(answer(&answers, "input"), "note").unwrap_or("(nothing)")
        )))
    }

    /// `sep-2575-server-no-log-without-loglevel`: emits one `info` message
    /// when the request asked for that level in its `_meta`, and nothing
    /// otherwise (LOG-008) — the result says which happened.
    ///
    /// # Errors
    ///
    /// Never fails: log delivery is best-effort by design.
    #[tool(
        name = "test_logging_tool",
        description = "Logs at info only for a request whose _meta asked for a logLevel (SEP-2575)"
    )]
    pub async fn test_logging_tool(
        &self,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        // SEP-2577 deprecates Logging; `2026-07-28` still defines it.
        #[allow(deprecated)]
        let permitted = self.log_permits(&context, LoggingLevel::Info);
        if permitted {
            // SEP-2577 deprecates Logging; `2026-07-28` still defines it.
            #[allow(deprecated)]
            let message = LoggingMessageNotificationParam::new(
                LoggingLevel::Info,
                serde_json::Value::String("test_logging_tool ran".to_owned()),
            )
            .with_logger(LOGGING);
            // SEP-2577 deprecates Logging; `2026-07-28` still defines it.
            #[allow(deprecated)]
            let sent = context.peer.notify_logging_message(message).await;
            let _ = sent;
        }
        Ok(text(if permitted {
            "Logged one message at info.".to_owned()
        } else {
            "The request asked for no logLevel, so nothing was logged.".to_owned()
        }))
    }
}
