// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! The pinned suite's client scenarios, as scripts (ADR-0009: scenario
//! knowledge lives in one table the suite pin governs; unknown scenarios get
//! the generic discover-and-call plan).
//!
//! What each `2025-11-25` protocol scenario requires of the client, decoded
//! from the `0.1.16` bundle (verification record in ADR-0009 §Amendment):
//!
//! - `initialize` — a spec-shaped `initialize` handshake; the scenario's
//!   sessionless server judges only the request, so connecting and exiting
//!   cleanly is the whole plan.
//! - `tools_call` — discover and call `add_numbers` with numeric arguments;
//!   the scenario marks `tool-add-numbers` SUCCESS when the call arrives.
//! - `elicitation-sep1034-client-defaults` — call
//!   `test_client_elicitation_defaults`; the server elicits a five-property
//!   schema and the client must accept with every schema default filled —
//!   [`InteractionScript::default`]'s `AcceptWithDefaults` policy.
//! - `json-schema-2020-12-preservation` (added to the `2025-11-25` set by
//!   suite `0.2.0`) — list the tools, then call `json_schema_echo` with the
//!   `inputSchema` of `json_schema_2020_12_tool` as its `schema` argument,
//!   verbatim; the scenario compares what comes back with its fixture and
//!   fails each keyword (`$schema`, `$defs`, `additionalProperties`) the
//!   client dropped. The generic plan synthesizes arguments from the echo
//!   tool's own schema, which is what the client *could* send, not what it
//!   *kept* — hence [`CallPolicy::EchoInputSchema`].
//! - `sse-retry` — not an agent-loop scenario at all: the server closes the
//!   `tools/call` SSE stream after a priming event and judges the GET
//!   reconnect's timing (`retry: 500`, −50/+200 ms; > 2× fails), wanting
//!   `Last-Event-ID`. rmcp 1.7's transport cannot pass it (measured —
//!   ADR-0009 §Amendment), so the host runs its own compliant resumption
//!   dance (the `resume` module, feature `http`).
//!
//! The `auth/*` scenarios have no row here: each is an ordinary session (the
//! generic plan) that the server refuses until the client has authorized, and
//! authorizing is the transport's business (the `oauth` module, feature
//! `oauth`, the binary's `--oauth-conformance`), not the plan's.

use crate::run::{CallPolicy, RunPlan};
use crate::script::InteractionScript;

/// How the host should behave for one suite scenario.
#[derive(Debug)]
pub enum ScenarioPlan {
    /// Drive the rmcp client through the bounded loop.
    Agent {
        /// Scripted model/user behavior.
        script: InteractionScript,
        /// What to call and what to spend.
        plan: RunPlan,
    },
    /// Run the SSE-resumption dance (the `resume` module, feature `http` —
    /// a doc link would dangle in default-feature builds); the bounded loop
    /// does not apply.
    SseRetry,
}

/// The plan for `scenario` (the `MCP_CONFORMANCE_SCENARIO` value); `None` or
/// an unknown name selects the generic discover-and-call plan.
#[must_use]
pub fn plan_for(scenario: Option<&str>) -> ScenarioPlan {
    match scenario {
        Some("initialize") => ScenarioPlan::Agent {
            script: InteractionScript::default(),
            // The handshake happens on connect; an empty plan then exits
            // cleanly — exactly what the scenario's checks judge.
            plan: RunPlan {
                turn_limit: Some(0),
                error_budget: 0,
                calls: CallPolicy::Scripted(Vec::new()),
                log_level: None,
                trace_parent: None,
            },
        },
        Some("sse-retry") => ScenarioPlan::SseRetry,
        Some("json-schema-2020-12-preservation") => ScenarioPlan::Agent {
            script: InteractionScript::default(),
            plan: RunPlan {
                turn_limit: Some(1),
                error_budget: 0,
                calls: CallPolicy::EchoInputSchema {
                    focal: "json_schema_2020_12_tool".to_owned(),
                    echo: "json_schema_echo".to_owned(),
                },
                log_level: None,
                trace_parent: None,
            },
        },
        // tools_call, elicitation-sep1034-client-defaults, and anything this
        // table does not know: list the tools, call each once with
        // schema-derived arguments, answer interactions from the default
        // script. Both named scenarios publish exactly one tool, so "each
        // once" is precisely the call they require.
        //
        // No fixed turn cap: the plan is one call per listed tool, so it is
        // already finite, and the cap of 16 this used to carry only truncated
        // servers with more tools than that — this workspace's own
        // everything-server among them. The binary's deadline bounds the time.
        _ => ScenarioPlan::Agent {
            script: InteractionScript::default(),
            plan: RunPlan {
                turn_limit: None,
                error_budget: 0,
                calls: CallPolicy::EachDiscoveredToolOnce,
                log_level: None,
                trace_parent: None,
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::ElicitationPolicy;

    #[test]
    fn initialize_is_an_empty_clean_exit_plan() {
        let ScenarioPlan::Agent { plan, .. } = plan_for(Some("initialize")) else {
            panic!("initialize is an agent plan");
        };
        assert!(matches!(plan.calls, CallPolicy::Scripted(ref calls) if calls.is_empty()));
    }

    #[test]
    fn json_schema_preservation_echoes_the_focal_tools_schema() {
        let ScenarioPlan::Agent { plan, .. } = plan_for(Some("json-schema-2020-12-preservation"))
        else {
            panic!("json-schema-2020-12-preservation is an agent plan");
        };
        assert!(
            matches!(
                plan.calls,
                CallPolicy::EchoInputSchema { ref focal, ref echo }
                    if focal == "json_schema_2020_12_tool" && echo == "json_schema_echo"
            ),
            "{plan:?}"
        );
        assert_eq!(plan.turn_limit, Some(1));
    }

    #[test]
    fn sse_retry_is_the_resumption_dance() {
        assert!(matches!(
            plan_for(Some("sse-retry")),
            ScenarioPlan::SseRetry
        ));
    }

    #[test]
    fn known_tool_scenarios_and_unknowns_discover_and_call() {
        for scenario in [
            Some("tools_call"),
            Some("elicitation-sep1034-client-defaults"),
            Some("anything-future"),
            None,
        ] {
            let ScenarioPlan::Agent { script, plan } = plan_for(scenario) else {
                panic!("{scenario:?} is an agent plan");
            };
            assert!(
                matches!(plan.calls, CallPolicy::EachDiscoveredToolOnce),
                "{scenario:?}"
            );
            assert_eq!(
                plan.turn_limit, None,
                "{scenario:?} must afford every call it plans"
            );
            // SEP-1034 hinges on this policy: defaults filled, not invented.
            assert_eq!(script.elicitation, ElicitationPolicy::AcceptWithDefaults);
        }
    }
}
