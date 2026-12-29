// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! The diagnostic tools the official suite's `2026-07-28` scenarios call,
//! none of which exists at `2025-11-25`.
//!
//! The eleven `input-required-result-*` scenarios (SEP-2322) each name a tool
//! — or, for one, a prompt — and prescribe its `inputRequests` keys, the
//! request under each, and what the retry must produce; the names are the
//! contract, so each handler's doc names the scenario it satisfies and the
//! shape it was read from ([`shape`] holds those shapes, [`prompt`] the one
//! non-tool request). [`sep2575`] holds the three tools the `server-stateless`
//! scenario calls.
//!
//! Every one of them is built on [`Session`]: the `requestState` it issues is
//! integrity-protected, a retry's answers are validated against the result
//! type each ask expects, and only what is still missing is re-asked. They are
//! listed only when the served revision is `2026-07-28`
//! ([`INTRODUCED_AT_2026_07_28`]); at `2025-11-25` there is no
//! `InputRequiredResult` for them to return.

use rmcp::handler::server::router::prompt::PromptRoute;
use rmcp::handler::server::tool::{InputResponses, RequestState};
use rmcp::model::{CallToolResponse, ErrorData};
use rmcp::service::RequestContext;
use rmcp::{RoleServer, tool, tool_router};

use super::capability::{self, Required};
use super::mrtr::{Ask, Gathered, Round, Session};
use crate::server::EverythingServer;

mod prompt;
mod sep2575;
mod shape;

use shape::{
    accepted, answer, confirm_form, confirmed, greeting, name_form, roots_text, sample,
    string_form, text,
};

/// Every tool this module and [`sep2575`] add, for [`crate::tools::all_tools`]
/// to withhold from a `2025-11-25` server.
// `pub(crate)` is exact: this module is `pub(crate)` so the item is reachable
// crate-wide, and `pub` would trip rustc's `unreachable_pub`; the nursery
// lint reads any non-`pub` module as private.
#[allow(clippy::redundant_pub_crate)]
pub(crate) const INTRODUCED_AT_2026_07_28: [&str; 11] = [
    "test_input_required_result_elicitation",
    "test_input_required_result_sampling",
    "test_input_required_result_list_roots",
    "test_input_required_result_request_state",
    "test_input_required_result_multiple_inputs",
    "test_input_required_result_multi_round",
    "test_input_required_result_tampered_state",
    "test_input_required_result_capabilities",
    sep2575::MISSING_CAPABILITY,
    sep2575::STREAMING_ELICITATION,
    sep2575::LOGGING,
];

/// The route for `test_input_required_result_prompt`, for a `2026-07-28`
/// prompt router ([`crate::prompts::all_prompts`]).
// See `INTRODUCED_AT_2026_07_28` for why `pub(crate)` is the right spelling.
#[allow(clippy::redundant_pub_crate)]
pub(crate) fn input_required_prompt_route() -> PromptRoute<EverythingServer> {
    prompt::route()
}

#[tool_router(router = tool_router_input_required, vis = "pub(crate)")]
impl EverythingServer {
    /// `input-required-result-elicitation`: asks for `user_name` by
    /// `elicitation/create` ("What is your name?", a required string `name`)
    /// and greets the answer: `Hello, <name>!`.
    ///
    /// # Errors
    ///
    /// `-32021` without the `elicitation` capability; `-32602` on a tampered
    /// `requestState` or an answer that is not an elicitation result.
    #[tool(
        name = "test_input_required_result_elicitation",
        description = "Asks for the caller's name through an InputRequiredResult and greets them on the retry (SEP-2322)"
    )]
    pub async fn test_input_required_result_elicitation(
        &self,
        RequestState(state): RequestState,
        InputResponses(responses): InputResponses,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        capability::require(&context, self.revision(), Required::Elicitation)?;
        let mut session = Session::open(Round {
            tool: "test_input_required_result_elicitation",
            state,
            responses,
        })?;
        let answers = match session.gather(vec![("user_name", name_form("What is your name?")?)])? {
            Gathered::Complete(answers) => answers,
            Gathered::Deferred(deferred) => return Ok(deferred.into()),
        };
        Ok(text(greeting(answer(&answers, "user_name"))))
    }

    /// `input-required-result-sampling`: asks for `capital_question` by
    /// `sampling/createMessage` ("What is the capital of France?",
    /// `maxTokens: 100`) and reports the model's text.
    ///
    /// # Errors
    ///
    /// `-32021` without the `sampling` capability; `-32602` on a tampered
    /// `requestState` or an answer that is not a sampling result.
    #[tool(
        name = "test_input_required_result_sampling",
        description = "Asks the client's model a question through an InputRequiredResult and reports its answer (SEP-2322)"
    )]
    pub async fn test_input_required_result_sampling(
        &self,
        RequestState(state): RequestState,
        InputResponses(responses): InputResponses,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        capability::require(&context, self.revision(), Required::Sampling)?;
        let mut session = Session::open(Round {
            tool: "test_input_required_result_sampling",
            state,
            responses,
        })?;
        let answers = match session.gather(vec![(
            "capital_question",
            sample("What is the capital of France?", 100),
        )])? {
            Gathered::Complete(answers) => answers,
            Gathered::Deferred(deferred) => return Ok(deferred.into()),
        };
        Ok(text(format!(
            "The model answered: {}",
            super::sampled_text(answer(&answers, "capital_question"))
        )))
    }

    /// `input-required-result-list-roots`: asks for `client_roots` by
    /// `roots/list` and lists the roots the client sent.
    ///
    /// # Errors
    ///
    /// `-32021` without the `roots` capability; `-32602` on a tampered
    /// `requestState` or an answer that is not a roots result.
    #[tool(
        name = "test_input_required_result_list_roots",
        description = "Asks for the client's roots through an InputRequiredResult and lists them (SEP-2322)"
    )]
    pub async fn test_input_required_result_list_roots(
        &self,
        RequestState(state): RequestState,
        InputResponses(responses): InputResponses,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        capability::require(&context, self.revision(), Required::Roots)?;
        let mut session = Session::open(Round {
            tool: "test_input_required_result_list_roots",
            state,
            responses,
        })?;
        let answers = match session.gather(vec![("client_roots", Ask::ListRoots)])? {
            Gathered::Complete(answers) => answers,
            Gathered::Deferred(deferred) => return Ok(deferred.into()),
        };
        Ok(text(roots_text(answer(&answers, "client_roots"))))
    }

    /// `input-required-result-request-state`: asks for `confirm` ("Please
    /// confirm", a required boolean `ok`) with a `requestState`, and on the
    /// retry — the state having verified — answers with "state-ok".
    ///
    /// # Errors
    ///
    /// `-32021` without the `elicitation` capability; `-32602` on a tampered
    /// `requestState` or an answer that is not an elicitation result.
    #[tool(
        name = "test_input_required_result_request_state",
        description = "Round-trips an integrity-protected requestState through an InputRequiredResult (SEP-2322)"
    )]
    pub async fn test_input_required_result_request_state(
        &self,
        RequestState(state): RequestState,
        InputResponses(responses): InputResponses,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        capability::require(&context, self.revision(), Required::Elicitation)?;
        let mut session = Session::open(Round {
            tool: "test_input_required_result_request_state",
            state,
            responses,
        })?;
        let answers = match session.gather(vec![("confirm", confirm_form("Please confirm")?)])? {
            Gathered::Complete(answers) => answers,
            Gathered::Deferred(deferred) => return Ok(deferred.into()),
        };
        Ok(text(format!(
            "state-ok: confirm={}",
            confirmed(answer(&answers, "confirm"))
        )))
    }

    /// `input-required-result-multiple-inputs`: asks for `user_name`
    /// (elicitation), `greeting` (sampling, "Generate a greeting",
    /// `maxTokens: 50`) and `client_roots` (`roots/list`) in one
    /// `InputRequiredResult`, and completes once all three are answered — a
    /// retry that answers some of them is asked only for the rest.
    ///
    /// # Errors
    ///
    /// `-32021` unless `elicitation`, `sampling` and `roots` are all declared;
    /// `-32602` on a tampered `requestState` or a mis-typed answer.
    #[tool(
        name = "test_input_required_result_multiple_inputs",
        description = "Asks for an elicitation, a sampling and a roots/list in one InputRequiredResult (SEP-2322)"
    )]
    pub async fn test_input_required_result_multiple_inputs(
        &self,
        RequestState(state): RequestState,
        InputResponses(responses): InputResponses,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        for required in [Required::Elicitation, Required::Sampling, Required::Roots] {
            capability::require(&context, self.revision(), required)?;
        }
        let mut session = Session::open(Round {
            tool: "test_input_required_result_multiple_inputs",
            state,
            responses,
        })?;
        let answers = match session.gather(vec![
            ("user_name", name_form("What is your name?")?),
            ("greeting", sample("Generate a greeting", 50)),
            ("client_roots", Ask::ListRoots),
        ])? {
            Gathered::Complete(answers) => answers,
            Gathered::Deferred(deferred) => return Ok(deferred.into()),
        };
        Ok(text(format!(
            "{} {} {}",
            greeting(answer(&answers, "user_name")),
            super::sampled_text(answer(&answers, "greeting")),
            roots_text(answer(&answers, "client_roots"))
        )))
    }

    /// `input-required-result-multi-round`: round 1 asks for `step1` ("Step
    /// 1: What is your name?"); the retry is asked for `step2` ("Step 2: What
    /// is your favorite color?") under a different `requestState`, which
    /// carries the name; the third call completes with both.
    ///
    /// # Errors
    ///
    /// `-32021` without the `elicitation` capability; `-32602` on a tampered
    /// `requestState` or an answer that is not an elicitation result.
    #[tool(
        name = "test_input_required_result_multi_round",
        description = "Asks two questions in two successive InputRequiredResults before completing (SEP-2322)"
    )]
    pub async fn test_input_required_result_multi_round(
        &self,
        RequestState(state): RequestState,
        InputResponses(responses): InputResponses,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        capability::require(&context, self.revision(), Required::Elicitation)?;
        let mut session = Session::open(Round {
            tool: "test_input_required_result_multi_round",
            state,
            responses,
        })?;
        let first =
            match session.gather(vec![("step1", name_form("Step 1: What is your name?")?)])? {
                Gathered::Complete(answers) => answers,
                Gathered::Deferred(deferred) => return Ok(deferred.into()),
            };
        let second = match session.gather(vec![(
            "step2",
            string_form(
                "Step 2: What is your favorite color?",
                "color",
                "Your favorite color",
            )?,
        )])? {
            Gathered::Complete(answers) => answers,
            Gathered::Deferred(deferred) => return Ok(deferred.into()),
        };
        Ok(text(format!(
            "{} Your favorite color is {}.",
            greeting(answer(&first, "step1")),
            accepted(answer(&second, "step2"), "color").unwrap_or("not given")
        )))
    }

    /// `input-required-result-tampered-state`: asks for `confirm` under an
    /// integrity-protected `requestState`; a retry whose state was altered is
    /// refused rather than completed or re-asked.
    ///
    /// Nothing here differs from the other tools — every state this server
    /// issues is protected — but the scenario names a tool, so it exists.
    ///
    /// # Errors
    ///
    /// `-32021` without the `elicitation` capability; `-32602` on a tampered
    /// `requestState` or an answer that is not an elicitation result.
    #[tool(
        name = "test_input_required_result_tampered_state",
        description = "Refuses a retry whose requestState fails integrity verification (SEP-2322)"
    )]
    pub async fn test_input_required_result_tampered_state(
        &self,
        RequestState(state): RequestState,
        InputResponses(responses): InputResponses,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        capability::require(&context, self.revision(), Required::Elicitation)?;
        let mut session = Session::open(Round {
            tool: "test_input_required_result_tampered_state",
            state,
            responses,
        })?;
        let answers = match session.gather(vec![("confirm", confirm_form("Please confirm")?)])? {
            Gathered::Complete(answers) => answers,
            Gathered::Deferred(deferred) => return Ok(deferred.into()),
        };
        Ok(text(format!(
            "requestState verified: confirm={}",
            confirmed(answer(&answers, "confirm"))
        )))
    }

    /// `input-required-result-capabilities`: asks by whichever method the
    /// request's `clientCapabilities` declare — elicitation first, then
    /// sampling, then roots — so a client that declared only `sampling` is
    /// never sent an `elicitation/create`.
    ///
    /// # Errors
    ///
    /// `-32021` when none of the three is declared; `-32602` on a tampered
    /// `requestState` or a mis-typed answer.
    #[tool(
        name = "test_input_required_result_capabilities",
        description = "Asks only through a method the client's declared capabilities support (SEP-2322)"
    )]
    pub async fn test_input_required_result_capabilities(
        &self,
        RequestState(state): RequestState,
        InputResponses(responses): InputResponses,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let declared = context.client_capabilities().unwrap_or_default();
        let (key, ask) = if declared.elicitation.is_some() {
            ("user_name", name_form("What is your name?")?)
        } else if declared.sampling.is_some() {
            ("greeting", sample("Generate a greeting", 50))
        } else if declared.roots.is_some() {
            ("client_roots", Ask::ListRoots)
        } else {
            // None of the three: the refusal names the one a client is most
            // likely to be able to add.
            return Err(capability::refusal(self.revision(), Required::Elicitation));
        };
        let method = ask.method();
        let mut session = Session::open(Round {
            tool: "test_input_required_result_capabilities",
            state,
            responses,
        })?;
        match session.gather(vec![(key, ask)])? {
            Gathered::Complete(_) => Ok(text(format!("Received the {method} result under {key}."))),
            Gathered::Deferred(deferred) => Ok(deferred.into()),
        }
    }
}
