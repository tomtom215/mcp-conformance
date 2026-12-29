// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! Prompt surface of the everything server.
//!
//! The suite's `prompts-*` scenarios name four prompts and their exact
//! message shapes; each handler documents the scenario it satisfies. The
//! doc comment on each `#[prompt]` method doubles as the prompt's listed
//! description (the scenarios require one). Those four are `prompts/list`'s
//! first page; the second carries [`AUDIO_PROMPT`] ([`crate::pagination`]).

use rmcp::handler::server::router::prompt::PromptRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{AudioContent, ContentBlock, Prompt, PromptMessage, Role};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, prompt, prompt_router};

use crate::fixtures::{TINY_PNG_BASE64, TINY_WAV_BASE64};
use crate::server::{EverythingServer, ServedRevision};

/// Arguments of `test_prompt_with_arguments`.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct PromptArgs {
    /// First test argument
    pub arg1: String,
    /// Second test argument
    pub arg2: String,
}

/// Arguments of `test_prompt_with_embedded_resource`.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmbeddedResourceArgs {
    /// URI of the resource to embed
    pub resource_uri: String,
}

// The #[prompt] macro generates undocumented `pub fn *_prompt_attr()`
// companions (rmcp-macros prompt.rs hardcodes `pub`), which trips the
// workspace's missing_docs=deny; scoped allow rather than weakening the lint.
#[allow(missing_docs)]
#[prompt_router(router = "prompt_router_all", vis = "pub(crate)")]
impl EverythingServer {
    /// A simple prompt for testing
    #[prompt(name = "test_simple_prompt")]
    async fn test_simple_prompt(&self) -> Result<Vec<PromptMessage>, ErrorData> {
        Ok(vec![PromptMessage::new_text(
            Role::User,
            "This is a simple prompt for testing.",
        )])
    }

    /// A prompt that formats its two required arguments
    #[prompt(name = "test_prompt_with_arguments")]
    async fn test_prompt_with_arguments(
        &self,
        Parameters(PromptArgs { arg1, arg2 }): Parameters<PromptArgs>,
        _context: RequestContext<RoleServer>,
    ) -> Result<Vec<PromptMessage>, ErrorData> {
        Ok(vec![PromptMessage::new_text(
            Role::User,
            format!("Prompt with arguments: arg1='{arg1}', arg2='{arg2}'"),
        )])
    }

    /// A prompt embedding the resource named by its argument
    #[prompt(name = "test_prompt_with_embedded_resource")]
    async fn test_prompt_with_embedded_resource(
        &self,
        Parameters(EmbeddedResourceArgs { resource_uri }): Parameters<EmbeddedResourceArgs>,
        _context: RequestContext<RoleServer>,
    ) -> Result<Vec<PromptMessage>, ErrorData> {
        Ok(vec![
            PromptMessage::new_resource(
                Role::User,
                resource_uri,
                Some("text/plain".into()),
                Some("Embedded resource content for testing.".into()),
                None,
                None,
                None,
            ),
            PromptMessage::new_text(Role::User, "Please process the embedded resource above."),
        ])
    }

    /// A prompt carrying image content
    #[prompt(name = "test_prompt_with_image")]
    async fn test_prompt_with_image(&self) -> Result<Vec<PromptMessage>, ErrorData> {
        // `PromptMessage` is non-exhaustive and its `new_image` constructor
        // is gated behind rmcp's base64 feature (re-encoding raw bytes the
        // fixture already has encoded); a serde round-trip is the documented
        // construction path for non-exhaustive protocol types.
        let image_message: PromptMessage = serde_json::from_value(serde_json::json!({
            "role": "user",
            "content": {
                "type": "image",
                "data": TINY_PNG_BASE64,
                "mimeType": "image/png",
            },
        }))
        .map_err(|error| {
            ErrorData::internal_error(
                "image prompt message construction failed",
                Some(serde_json::json!({ "error": error.to_string() })),
            )
        })?;
        Ok(vec![
            image_message,
            PromptMessage::new_text(Role::User, "Please analyze the image above."),
        ])
    }

    // Not a suite fixture: it is listed on `prompts/list`'s second page, and it
    // exists because audio is the one content type a prompt may carry that no
    // other prompt here does — so without it the clause binding audio in
    // prompts (`PROM-017`: base64 data, a valid MIME type) has no traffic to
    // judge. The content is annotated, and the prompt carries a title and
    // icons, so the listing exercises those fields too. The description is
    // given explicitly because the macro would otherwise join every doc line.
    #[prompt(
        name = "test_prompt_with_audio",
        description = "A prompt carrying audio content",
        title = "Prompt with audio",
        icons = crate::fixtures::icons()
    )]
    async fn test_prompt_with_audio(&self) -> Result<Vec<PromptMessage>, ErrorData> {
        Ok(vec![
            PromptMessage::new(
                Role::User,
                ContentBlock::Audio(
                    AudioContent::new(TINY_WAV_BASE64, "audio/wav")
                        .with_annotations(crate::fixtures::annotations()),
                ),
            ),
            PromptMessage::new_text(Role::User, "Please transcribe the audio above."),
        ])
    }
}

/// Every prompt the server exposes at `revision`; [`EverythingServer::serving`]
/// is the single caller, so the prompt inventory has one assembly point.
///
/// The SEP-2322 prompt (`test_input_required_result_prompt`) answers
/// with an `InputRequiredResult`, which `2025-11-25` does not define, so it is
/// routed only when the served revision is `2026-07-28`.
pub(crate) fn all_prompts(revision: ServedRevision) -> PromptRouter<EverythingServer> {
    let routed = EverythingServer::prompt_router_all();
    if revision.is_stateless() {
        routed.with_route(crate::interactive::diagnostics::input_required_prompt_route())
    } else {
        routed
    }
}

/// Which page of `prompts/list` a prompt is listed on.
#[must_use]
pub fn page_of(prompt: &Prompt) -> usize {
    usize::from(prompt.name == AUDIO_PROMPT)
}

/// The prompt listed on `prompts/list`'s second page.
pub const AUDIO_PROMPT: &str = "test_prompt_with_audio";
