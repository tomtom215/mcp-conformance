// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! The bounded loop against the real everything server, in-process over
//! `tokio::io::duplex` — every stop condition (the first M3 definition-of-done line) and the
//! scripted handlers exercised by a server that actually asks.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use mcp_everything_server::EverythingServer;
use mcp_reference_host::handler::{HostEvent, HostHandler};
use mcp_reference_host::run::{CallPolicy, PlannedCall, RunPlan, StopReason, run};
use mcp_reference_host::scenario::{ScenarioPlan, plan_for};
use mcp_reference_host::script::InteractionScript;
use rmcp::ServiceExt as _;
use rmcp::service::{RoleClient, RunningService};
use tokio_util::sync::CancellationToken;

async fn connect(
    script: InteractionScript,
) -> (RunningService<RoleClient, HostHandler>, HostHandler) {
    let (server_io, client_io) = tokio::io::duplex(4096);
    tokio::spawn(async move {
        if let Ok(server) = EverythingServer::new().serve(server_io).await {
            let _ = server.waiting().await;
        }
    });
    let handler = HostHandler::new(script);
    let client = handler
        .clone()
        .serve(client_io)
        .await
        .expect("host initializes");
    (client, handler)
}

fn call(tool: &str, arguments: &serde_json::Value) -> PlannedCall {
    PlannedCall {
        tool: tool.to_owned(),
        arguments: arguments.as_object().cloned(),
        fails_by_design: false,
    }
}

#[tokio::test]
async fn scripted_plan_completes_with_pinned_outcomes() {
    let (client, _) = connect(InteractionScript::default()).await;
    let plan = RunPlan {
        turn_limit: Some(10),
        error_budget: 0,
        calls: CallPolicy::Scripted(vec![
            call("echo", &serde_json::json!({"message": "hi"})),
            call("add", &serde_json::json!({"a": 2, "b": 3})),
        ]),
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(report.stop, StopReason::Completed);
    assert_eq!(report.turns, 2);
    assert_eq!(report.errors, 0);
    assert_eq!(
        report.outcomes[0].result.as_deref(),
        Ok("Echo: hi"),
        "{report:?}"
    );
    assert_eq!(
        report.outcomes[1].result.as_deref(),
        Ok("The sum of 2 and 3 is 5."),
        "{report:?}"
    );
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn turn_limit_stops_the_loop_mid_plan() {
    let (client, _) = connect(InteractionScript::default()).await;
    let plan = RunPlan {
        turn_limit: Some(1),
        error_budget: 0,
        calls: CallPolicy::Scripted(vec![
            call("echo", &serde_json::json!({"message": "one"})),
            call("echo", &serde_json::json!({"message": "two"})),
            call("echo", &serde_json::json!({"message": "three"})),
        ]),
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(report.stop, StopReason::TurnLimit);
    assert_eq!(report.turns, 1, "exactly one call was spent: {report:?}");
    assert_eq!(report.outcomes.len(), 1);
    assert_eq!(
        report.planned, 3,
        "the report knows what was left: {report:?}"
    );
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn protocol_errors_exhaust_the_budget() {
    let (client, _) = connect(InteractionScript::default()).await;
    let plan = RunPlan {
        turn_limit: Some(10),
        error_budget: 0,
        calls: CallPolicy::Scripted(vec![
            call("no-such-tool", &serde_json::json!({})),
            call("echo", &serde_json::json!({"message": "never reached"})),
        ]),
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(report.stop, StopReason::ErrorBudgetExhausted);
    assert_eq!(report.turns, 1);
    assert_eq!(report.errors, 1);
    assert!(report.outcomes[0].result.as_deref().is_err(), "{report:?}");
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn in_band_tool_errors_count_against_the_budget_too() {
    // test_error_handling answers isError:true with a 200-shaped result —
    // a budget that ignored in-band failures would loop forever on a
    // persistently failing tool.
    let (client, _) = connect(InteractionScript::default()).await;
    let plan = RunPlan {
        turn_limit: Some(10),
        error_budget: 0,
        calls: CallPolicy::Scripted(vec![call("test_error_handling", &serde_json::json!({}))]),
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(report.stop, StopReason::ErrorBudgetExhausted);
    assert_eq!(report.errors, 1);
    let detail = report.outcomes[0].result.as_deref().unwrap_err();
    assert!(
        detail.contains("intentionally returns an error"),
        "the outcome carries the tool's own message: {detail}"
    );
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn a_budget_tolerates_exactly_its_count() {
    let (client, _) = connect(InteractionScript::default()).await;
    let plan = RunPlan {
        turn_limit: Some(10),
        error_budget: 1,
        calls: CallPolicy::Scripted(vec![
            call("no-such-tool", &serde_json::json!({})),
            call("echo", &serde_json::json!({"message": "recovered"})),
        ]),
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(
        report.stop,
        StopReason::Completed,
        "one error within a budget of one: {report:?}"
    );
    assert_eq!(report.errors, 1);
    assert_eq!(report.outcomes[1].result.as_deref(), Ok("Echo: recovered"));
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn cancellation_wins_before_any_call() {
    let (client, _) = connect(InteractionScript::default()).await;
    let cancel = CancellationToken::new();
    cancel.cancel();
    let plan = RunPlan {
        turn_limit: Some(10),
        error_budget: 0,
        calls: CallPolicy::Scripted(vec![call("echo", &serde_json::json!({"message": "no"}))]),
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &cancel).await;
    assert_eq!(report.stop, StopReason::Cancelled);
    assert_eq!(report.turns, 0, "no call is spent after cancellation");
    assert!(report.outcomes.is_empty());
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn sep1034_defaults_round_trip_through_a_real_elicitation() {
    // The suite's elicitation-sep1034-client-defaults behavior, end to end
    // against the same tool the server-side suite run exercises: the server
    // elicits a five-type schema with defaults, the scripted handler accepts
    // by filling exactly those defaults, and the tool's reply proves what
    // arrived on the wire (BTreeMap key order).
    let (client, handler) = connect(InteractionScript::default()).await;
    let plan = RunPlan {
        turn_limit: Some(1),
        error_budget: 0,
        calls: CallPolicy::Scripted(vec![call(
            "test_elicitation_sep1034_defaults",
            &serde_json::json!({}),
        )]),
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(report.stop, StopReason::Completed, "{report:?}");
    assert_eq!(
        report.outcomes[0].result.as_deref(),
        Ok(
            "Elicitation completed: action=accept, content={\"age\":30,\"name\":\"John Doe\",\
             \"score\":95.5,\"status\":\"active\",\"verified\":true}"
        ),
        "{report:?}"
    );
    assert!(
        handler
            .events()
            .contains(&HostEvent::FormElicitationAnswered("accept")),
        "{:?}",
        handler.events()
    );
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn url_elicitation_round_trips_consent_and_completion() {
    // The everything server's test_url_elicitation sends a mode:"url"
    // elicitation and, on consent, the completion notification for the same
    // id — the loop the host's pending-id set exists to close. End to end:
    // consent recorded, id spent exactly once, by name.
    let (client, handler) = connect(InteractionScript::default()).await;
    let plan = RunPlan {
        turn_limit: Some(1),
        error_budget: 0,
        calls: CallPolicy::Scripted(vec![call("test_url_elicitation", &serde_json::json!({}))]),
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(report.stop, StopReason::Completed, "{report:?}");
    let text = report.outcomes[0].result.as_deref().unwrap();
    assert!(text.contains("action=accept"), "{text}");

    let events = handler.events();
    let answered = events.iter().find_map(|event| match event {
        HostEvent::UrlElicitationAnswered {
            elicitation_id,
            action: "accept",
        } => Some(elicitation_id.clone()),
        _ => None,
    });
    let answered = answered.unwrap_or_else(|| panic!("consent was recorded: {events:?}"));
    assert!(
        events.contains(&HostEvent::UrlElicitationCompleted(answered.clone())),
        "the same id {answered} was completed: {events:?}"
    );
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn url_elicitation_decline_sends_no_completion() {
    let script = InteractionScript {
        url_elicitation: mcp_reference_host::script::UrlElicitationPolicy::Decline,
        ..InteractionScript::default()
    };
    let (client, handler) = connect(script).await;
    let plan = RunPlan {
        turn_limit: Some(1),
        error_budget: 0,
        calls: CallPolicy::Scripted(vec![call("test_url_elicitation", &serde_json::json!({}))]),
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(report.stop, StopReason::Completed, "{report:?}");
    let text = report.outcomes[0].result.as_deref().unwrap();
    assert!(text.contains("action=decline"), "{text}");
    let events = handler.events();
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, HostEvent::UrlElicitationCompleted(_))),
        "declined consent must not be followed by a completion: {events:?}"
    );
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn sampling_is_answered_from_the_script() {
    let (client, handler) = connect(InteractionScript::default()).await;
    let plan = RunPlan {
        turn_limit: Some(1),
        error_budget: 0,
        calls: CallPolicy::Scripted(vec![call(
            "test_sampling",
            &serde_json::json!({"prompt": "Say hello"}),
        )]),
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(report.stop, StopReason::Completed, "{report:?}");
    assert_eq!(
        report.outcomes[0].result.as_deref(),
        Ok("LLM response: Scripted response")
    );
    assert_eq!(handler.events(), vec![HostEvent::SamplingAnswered]);
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn discovery_policy_calls_every_tool_with_synthesized_arguments() {
    // The generic plan the suite's tools_call scenario relies on: list, then
    // call each tool once with schema-derived arguments. Against the
    // everything server some tools fail by design (test_error_handling) or
    // dislike probe arguments — the loop's job is to survive on budget and
    // the known-good tools must succeed.
    let (client, _) = connect(InteractionScript::default()).await;
    let plan = RunPlan {
        turn_limit: Some(64),
        error_budget: 16,
        calls: CallPolicy::EachDiscoveredToolOnce,
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(report.stop, StopReason::Completed, "{report:?}");
    assert!(
        report.turns >= 10,
        "the everything server lists its surface"
    );
    let outcome_of = |tool: &str| {
        report
            .outcomes
            .iter()
            .find(|outcome| outcome.tool == tool)
            .unwrap_or_else(|| panic!("{tool} was discovered and called"))
            .result
            .as_deref()
    };
    assert_eq!(outcome_of("add"), Ok("The sum of 7 and 7 is 14."));
    assert_eq!(outcome_of("echo"), Ok("Echo: probe"));
    assert_eq!(
        outcome_of("get-structured-content"),
        Ok("{\"conditions\":\"Cloudy\",\"humidity\":82.0,\"temperature\":33.0}"),
        "first enum value selects New York"
    );
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
// The client handle holds rmcp 3.17.0's `Peer`, whose `std::sync::Mutex` makes
// clippy's `significant_drop_tightening` read it as a lock to drop early; the
// test uses it to its end.
#[allow(clippy::significant_drop_tightening)]
async fn listing_failure_spends_the_budget_and_the_budget_decides() {
    // Discovery itself failing is an error like any other: with no budget the
    // run stops exhausted; with budget it is recorded and tolerated (there is
    // simply nothing to call). Kills the comparison and accounting mutants in
    // the resolve-failure arm, which no happy path can reach.
    // The *server* is what goes away, not the client: `run` now takes the
    // running service (it must, to drive MRTR rounds), so the way to make
    // discovery fail is to leave the host connected to a transport whose far
    // end has hung up.
    let (server_io, client_io) = tokio::io::duplex(4096);
    let server = tokio::spawn(async move {
        if let Ok(server) = EverythingServer::new().serve(server_io).await {
            let _ = server.waiting().await;
        }
    });
    let client = HostHandler::new(InteractionScript::default())
        .serve(client_io)
        .await
        .expect("host initializes");
    server.abort();
    // Awaited, not just signalled: `abort` schedules the task's future to be
    // dropped, and it is that drop which closes the duplex's server end.
    // Without the await, `tools/list` races the teardown and sometimes gets a
    // real answer — a turn the assertions below say did not happen.
    let _ = server.await;

    let exhausted = run(
        &client,
        &RunPlan {
            turn_limit: Some(5),
            error_budget: 0,
            calls: CallPolicy::EachDiscoveredToolOnce,
            log_level: None,
            trace_parent: None,
        },
        &CancellationToken::new(),
    )
    .await;
    assert_eq!(
        exhausted.stop,
        StopReason::ErrorBudgetExhausted,
        "{exhausted:?}"
    );
    assert_eq!(exhausted.errors, 1);
    assert_eq!(exhausted.turns, 0, "listing is not a turn");
    assert_eq!(exhausted.outcomes[0].tool, "tools/list");
    assert!(exhausted.outcomes[0].result.is_err());

    let tolerated = run(
        &client,
        &RunPlan {
            turn_limit: Some(5),
            error_budget: 1,
            calls: CallPolicy::EachDiscoveredToolOnce,
            log_level: None,
            trace_parent: None,
        },
        &CancellationToken::new(),
    )
    .await;
    assert_eq!(
        tolerated.stop,
        StopReason::Completed,
        "one error within a budget of one, nothing left to call: {tolerated:?}"
    );
    assert_eq!(tolerated.errors, 1);
}

#[tokio::test]
async fn the_echo_policy_fails_the_listing_when_the_focal_tool_is_not_listed() {
    // The suite's json-schema-2020-12-preservation scenario names two tools
    // the everything server does not have. Against it the plan must stop at
    // the listing — one error, no turn, the missing tool named — rather than
    // echo some other tool's schema and let the scenario judge the wrong one.
    let (client, _) = connect(InteractionScript::default()).await;
    let report = run(
        &client,
        &RunPlan {
            turn_limit: Some(1),
            error_budget: 0,
            calls: CallPolicy::EchoInputSchema {
                focal: "json_schema_echo_focal_that_is_not_served".to_owned(),
                echo: "json_schema_echo".to_owned(),
            },
            log_level: None,
            trace_parent: None,
        },
        &CancellationToken::new(),
    )
    .await;
    assert_eq!(report.stop, StopReason::ErrorBudgetExhausted, "{report:?}");
    assert_eq!(report.turns, 0, "listing is not a turn");
    assert_eq!(report.outcomes[0].tool, "tools/list");
    let reason = report.outcomes[0].result.as_ref().unwrap_err();
    assert!(
        reason.contains("json_schema_echo_focal_that_is_not_served"),
        "{reason}"
    );
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn the_generic_plan_completes_against_the_everything_server_by_default() {
    // The toolkit's own pairing under the generic plan's own bounds: no turn
    // cap below the plan, no error budget. The server's tool that fails by
    // design answers as documented and is recorded, not counted; every other
    // tool must still succeed for the run to complete.
    let (client, _) = connect(InteractionScript::default()).await;
    let ScenarioPlan::Agent { plan, .. } = plan_for(None) else {
        panic!("the generic plan is an agent plan");
    };
    assert_eq!(plan.error_budget, 0, "the default budget stays strict");
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(report.stop, StopReason::Completed, "{report:?}");
    assert_eq!(report.errors, 0, "{report:?}");
    assert_eq!(report.expected_failures, 1, "{report:?}");
    assert_eq!(report.turns, report.planned, "every listed tool was called");
    assert!(report.turns > 16, "more tools than the old fixed cap of 16");
    let documented = report
        .outcomes
        .iter()
        .find(|outcome| outcome.tool == "test_error_handling")
        .expect("discovered and called");
    assert!(documented.expected_failure, "{documented:?}");
    assert!(
        documented.result.is_err(),
        "still recorded as the error it is"
    );
    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn a_tool_documented_to_fail_is_still_held_to_its_documentation() {
    // The expectation is checked, not waived: a success, or a protocol error
    // in place of the in-band result, counts like any other error.
    let (client, _) = connect(InteractionScript::default()).await;
    let expect_failure = |tool: &str, arguments: &serde_json::Value| PlannedCall {
        fails_by_design: true,
        ..call(tool, arguments)
    };
    let plan = RunPlan {
        turn_limit: None,
        error_budget: 2,
        calls: CallPolicy::Scripted(vec![
            expect_failure("echo", &serde_json::json!({"message": "fine"})),
            expect_failure("no-such-tool", &serde_json::json!({})),
            expect_failure("test_error_handling", &serde_json::json!({})),
        ]),
        log_level: None,
        trace_parent: None,
    };
    let report = run(&client, &plan, &CancellationToken::new()).await;
    assert_eq!(report.stop, StopReason::Completed, "{report:?}");
    assert_eq!(
        report.errors, 2,
        "the success and the protocol error: {report:?}"
    );
    assert_eq!(report.expected_failures, 1, "{report:?}");
    let flags: Vec<bool> = report
        .outcomes
        .iter()
        .map(|outcome| outcome.expected_failure)
        .collect();
    assert_eq!(flags, [false, false, true]);
    client.cancel().await.expect("clean shutdown");
}
