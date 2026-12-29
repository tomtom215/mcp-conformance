// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! The one non-tool request the SEP-2322 scenarios make: a `prompts/get`
//! that asks for input.

use rmcp::RoleServer;
use rmcp::handler::server::router::prompt::PromptRoute;
use rmcp::model::{ErrorData, GetPromptResponse, GetPromptResult, Prompt, PromptMessage, Role};
use rmcp::service::RequestContext;

use super::super::capability::{self, Required};
use super::super::mrtr::{Gathered, Round, Session};
use super::shape::{accepted, answer, string_form};
use crate::interactive::Retry;
use crate::server::EverythingServer;

/// The prompt `input-required-result-non-tool` calls.
const INPUT_REQUIRED_PROMPT: &str = "test_input_required_result_prompt";

/// The route for [`INPUT_REQUIRED_PROMPT`].
///
/// `input-required-result-non-tool`: `prompts/get` asks for `user_context`
/// ("What context should the prompt use?", a required string `context`) and
/// the retry returns a `GetPromptResult` whose one message carries it.
pub(super) fn route() -> PromptRoute<EverythingServer> {
    PromptRoute::new_dyn(
        Prompt::new(
            INPUT_REQUIRED_PROMPT,
            Some("A prompt that asks for its context through an InputRequiredResult (SEP-2322)"),
            None,
        ),
        |prompt| Box::pin(async move { input_required_prompt(prompt.server, &prompt.context) }),
    )
}

fn input_required_prompt(
    server: &EverythingServer,
    context: &RequestContext<RoleServer>,
) -> Result<GetPromptResponse, ErrorData> {
    capability::require(context, server.revision(), Required::Elicitation)?;
    let Retry { state, responses } = context
        .extensions
        .get::<Retry>()
        .cloned()
        .unwrap_or_default();
    let mut session = Session::open(Round {
        tool: INPUT_REQUIRED_PROMPT,
        state,
        responses,
    })?;
    let answers = match session.gather(vec![(
        "user_context",
        string_form(
            "What context should the prompt use?",
            "context",
            "The context the prompt is about",
        )?,
    )])? {
        Gathered::Complete(answers) => answers,
        Gathered::Deferred(deferred) => return Ok(deferred.into()),
    };
    let context_text =
        accepted(answer(&answers, "user_context"), "context").unwrap_or("(no context given)");
    Ok(GetPromptResult::new(vec![PromptMessage::new_text(
        Role::User,
        format!("Context: {context_text}"),
    )])
    .into())
}
