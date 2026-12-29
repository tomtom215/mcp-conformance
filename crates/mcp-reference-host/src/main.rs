// SPDX-License-Identifier: MIT
// Copyright 2026 Tom F. (https://github.com/tomtom215)

//! `mcp-reference-host` — drive a bounded, scripted tool-use loop against an
//! MCP server, as the official suite's client SUT or standalone.
//!
//! The pinned suite's client-SUT contract (ADR-0009): the runner appends the
//! scenario server's URL as the final argument, names the scenario in
//! `MCP_CONFORMANCE_SCENARIO`, and expects a clean exit within 30 s.
//! Standalone use: `--url <http>` or `--server-cmd "<stdio server cmd>"`.
//!
//! Exit codes: `0` run completed, `1` run failed (stop reason, transport, or
//! scenario error), `2` invocation error (clap's convention).
//!
//! Diagnostics go to stderr; stdout stays silent (suite runs capture it, and
//! a future stdout report format must not have to fight old noise).

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser as _;
use cli::{Cli, LogLevel};
use mcp_reference_host::capture::{CaptureTransport, RecordingTransport};
use mcp_reference_host::diagnose::{self, Target};
use mcp_reference_host::handler::HostHandler;
use mcp_reference_host::run::{RunPlan, StopReason, run};
use mcp_reference_host::scenario::{ScenarioPlan, plan_for};
use mcp_reference_host::script::InteractionScript;
use mcp_reference_host::{cancel, subscribe, sweep};

/// The tool the cancellation round calls twice.
///
/// `echo` because it is the least interesting tool the server has: the round is
/// about the cancellation and the message after it, and a tool that elicits or
/// samples would put an MRTR exchange in the middle of the clause being shown.
const CANCELLED_TOOL: &str = "echo";

mod cli;
mod render;
use rmcp::service::{ClientLifecycleMode, ClientServiceExt as _};
use rmcp::transport::Transport;
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let deadline = std::time::Duration::from_secs(cli.deadline_secs);
    (tokio::time::timeout(deadline, dispatch(cli)).await).unwrap_or_else(|_| {
        eprintln!(
            "mcp-reference-host: run exceeded its {}s deadline — the server \
             stopped answering; raise --deadline-secs only if the server is \
             legitimately that slow",
            deadline.as_secs()
        );
        ExitCode::FAILURE
    })
}

/// Scenario dispatch: everything between argument parsing and the exit code.
async fn dispatch(cli: Cli) -> ExitCode {
    let scenario = std::env::var("MCP_CONFORMANCE_SCENARIO").ok();
    let plan = plan_for(scenario.as_deref());
    // Only the official suite sets a scenario; announcing its absence on every
    // ordinary run, usage errors included, was noise.
    if let Some(scenario) = &scenario {
        eprintln!("mcp-reference-host: scenario {scenario:?}");
    }

    let url = cli.url.or(cli.positional_url);
    if cli.probe {
        let Some(url) = url else {
            eprintln!("mcp-reference-host: --probe needs a server URL");
            return ExitCode::from(2);
        };
        return render::probe(&url).await;
    }
    let lifecycle = ClientLifecycleMode::from(cli.protocol_version);
    let plan = overridden(
        plan,
        cli.error_budget,
        cli.turn_limit,
        cli.log_level,
        cli.traceparent.clone(),
    );
    let extras = Extras {
        subscribe: cli.subscribe,
        sweep: cli.sweep,
        cancel: cli.cancel,
    };
    match (plan, url, cli.server_cmd) {
        (ScenarioPlan::SseRetry, Some(url), _) => sse_retry(&url).await,
        (ScenarioPlan::SseRetry, None, _) => {
            eprintln!("mcp-reference-host: the sse-retry scenario needs a server URL");
            ExitCode::from(2)
        }
        (ScenarioPlan::Agent { script, plan }, url, server_cmd) => {
            let session = Session {
                script,
                plan,
                lifecycle,
                extras,
            };
            #[cfg(feature = "oauth")]
            if cli.oauth_conformance {
                return oauth_over(url, cli.trace_dir, session).await;
            }
            agent_over(url, server_cmd, cli.trace_dir, session).await
        }
    }
}

/// `--oauth-conformance`: the agent session over the transport that
/// authorizes itself, as whichever client the suite's context names.
#[cfg(feature = "oauth")]
async fn oauth_over(url: Option<String>, trace_dir: Option<PathBuf>, session: Session) -> ExitCode {
    let Some(url) = url else {
        eprintln!("mcp-reference-host: --oauth-conformance needs a server URL");
        return ExitCode::from(2);
    };
    let context = std::env::var("MCP_CONFORMANCE_CONTEXT").ok();
    let identity = match mcp_reference_host::oauth::context::identity(context.as_deref()) {
        Ok(identity) => identity,
        Err(error) => {
            eprintln!("mcp-reference-host: {error}");
            return ExitCode::from(2);
        }
    };
    match mcp_reference_host::connect::authorizing_http(&url, identity).await {
        Ok(transport) => {
            let kind = CaptureTransport::StreamableHttp;
            recorded(transport, kind, trace_dir, session, Target::Url(url)).await
        }
        Err(error) => {
            eprintln!("mcp-reference-host: cannot set up authorization for {url}: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Connects the agent session over whichever transport the invocation named.
///
/// The two real transports differ only in how they are built and what the
/// trace calls them; keeping the arms adjacent is what stops one of them
/// silently missing an option the other gained.
async fn agent_over(
    url: Option<String>,
    server_cmd: Option<String>,
    trace_dir: Option<PathBuf>,
    session: Session,
) -> ExitCode {
    match (url, server_cmd) {
        (Some(url), None) => {
            let transport = mcp_reference_host::connect::streamable_http(&url);
            let kind = CaptureTransport::StreamableHttp;
            recorded(transport, kind, trace_dir, session, Target::Url(url)).await
        }
        (None, Some(command)) => match mcp_reference_host::connect::child_process(&command) {
            Ok(transport) => {
                let kind = CaptureTransport::Stdio;
                recorded(
                    transport,
                    kind,
                    trace_dir,
                    session,
                    Target::Command(command),
                )
                .await
            }
            Err(error) => {
                eprintln!(
                    "mcp-reference-host: {}",
                    diagnose::spawn_failure(&command, &error)
                );
                ExitCode::FAILURE
            }
        },
        (None, None) => {
            eprintln!(
                "mcp-reference-host: pass a server URL (positional or --url) or --server-cmd"
            );
            ExitCode::from(2)
        }
        (Some(_), Some(_)) => {
            // clap's conflicts_with already rejects this; kept as defense.
            eprintln!("mcp-reference-host: --url and --server-cmd are mutually exclusive");
            ExitCode::from(2)
        }
    }
}

/// Everything a run needs beyond its transport.
///
/// One struct because the four always travel together and neither transport
/// arm varies them; splitting them across an argument list only gave the two
/// arms more to keep in step.
struct Session {
    script: InteractionScript,
    plan: RunPlan,
    lifecycle: ClientLifecycleMode,
    extras: Extras,
}

/// Runs `session` over `transport`, wrapping it in the recorder when the
/// operator asked for a trace. `target` is what the transport reaches, named
/// in the diagnostic should the session fail to start.
async fn recorded<T: Transport<rmcp::service::RoleClient> + 'static>(
    transport: T,
    kind: CaptureTransport,
    trace_dir: Option<PathBuf>,
    session: Session,
    target: Target,
) -> ExitCode {
    match trace_dir {
        Some(dir) => match recording(transport, kind, &dir) {
            Ok(transport) => agent_run(transport, session, &target).await,
            Err(code) => code,
        },
        None => agent_run(transport, session, &target).await,
    }
}

/// `plan` with the operator's bounds applied, when they gave any.
///
/// The scenario table's bounds are a *contract* with the official suite, so
/// they are the default and never rewritten in place; an override is for a run
/// the suite does not define, such as a recording that must reach every tool
/// even past an unexpected failure.
fn overridden(
    plan: ScenarioPlan,
    error_budget: Option<u32>,
    turn_limit: Option<u32>,
    log_level: Option<LogLevel>,
    trace_parent: Option<String>,
) -> ScenarioPlan {
    let ScenarioPlan::Agent { script, mut plan } = plan else {
        // `sse-retry` runs its own dance with no plan to bound.
        return plan;
    };
    if let Some(error_budget) = error_budget {
        plan.error_budget = error_budget;
    }
    if let Some(turn_limit) = turn_limit {
        plan.turn_limit = Some(turn_limit);
    }
    // Left `None` unless asked: the suite's scenarios judge a session that
    // requested no logs, and a host that asked anyway would change what the
    // server under test emits during a scenario nobody wrote for it.
    plan.log_level = log_level.map(Into::into);
    // Same rule, same reason: propagated only when the caller supplied one.
    plan.trace_parent = trace_parent;
    ScenarioPlan::Agent { script, plan }
}

/// What a run does either side of the tool loop.
///
/// Bundled rather than passed as two `bool`s: at the call sites they are
/// adjacent and identically typed, which is exactly where an argument swap
/// stops being a compile error.
#[derive(Debug, Clone, Copy)]
struct Extras {
    /// Drain one `subscriptions/listen` stream before the loop.
    subscribe: bool,
    /// Drive the non-tool surface after it.
    sweep: bool,
    /// Cancel one answered call, then make another, after both.
    cancel: bool,
}

/// The sse-retry scenario: the host's own compliant resumption dance
/// (rmcp 1.7's transport cannot pass it — ADR-0009 §Amendment).
async fn sse_retry(url: &str) -> ExitCode {
    match mcp_reference_host::resume::run_sse_retry(url).await {
        Ok(report) => {
            eprintln!(
                "mcp-reference-host: sse-retry dance completed (waited {:?}, \
                 Last-Event-ID {:?}): {}",
                report.waited, report.last_event_id, report.tool_result_text
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("mcp-reference-host: sse-retry dance failed: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Wraps `transport` in the trace recorder, creating the directory and a
/// timestamped file name; failures are invocation errors (exit 2) because
/// the operator asked for a recording that cannot happen.
fn recording<T>(
    transport: T,
    kind: CaptureTransport,
    dir: &std::path::Path,
) -> Result<RecordingTransport<T>, ExitCode> {
    if let Err(error) = std::fs::create_dir_all(dir) {
        eprintln!(
            "mcp-reference-host: cannot create trace dir {}: {error}",
            dir.display()
        );
        return Err(ExitCode::from(2));
    }
    // One file per run: scenario name (when set) + pid keeps concurrent
    // suite scenarios from colliding in a shared directory.
    let scenario = std::env::var("MCP_CONFORMANCE_SCENARIO").unwrap_or_else(|_| "run".to_owned());
    let path = dir.join(format!(
        "{}-{}.jsonl",
        scenario.replace(['/', '\\'], "-"),
        std::process::id()
    ));
    eprintln!("mcp-reference-host: recording trace to {}", path.display());
    RecordingTransport::create(transport, kind, &path).map_err(|error| {
        eprintln!("mcp-reference-host: cannot create trace file: {error}");
        ExitCode::from(2)
    })
}

/// Connects over `transport`, runs the bounded loop, and reports.
// `client` is an rmcp `RunningService`, whose `Peer` holds a `Mutex` since
// rmcp 3.17.0 and so counts as a significant drop to the lint; it is used to
// the end of the function.
#[allow(clippy::significant_drop_tightening)]
async fn agent_run(
    transport: impl Transport<rmcp::service::RoleClient> + 'static,
    session: Session,
    target: &Target,
) -> ExitCode {
    let Session {
        script,
        plan,
        lifecycle,
        extras,
    } = session;
    let handler = HostHandler::new(script);
    let client = match handler
        .clone()
        .serve_with_lifecycle(transport, lifecycle)
        .await
    {
        Ok(client) => client,
        Err(error) => {
            // Said in the operator's words: rmcp's own `Display` names the
            // transport's generic type and buries the cause (`diagnose`).
            eprintln!(
                "mcp-reference-host: {}",
                diagnose::initialization_failure(target, &error)
            );
            return ExitCode::FAILURE;
        }
    };
    if extras.subscribe && !drained(&client).await {
        let _ = client.cancel().await;
        return ExitCode::FAILURE;
    }
    let report = run(&client, &plan, &CancellationToken::new()).await;
    render::run(&report, &plan);
    if extras.sweep {
        // After the loop, not before: the sweep reads resources the tools may
        // have changed, and a recording is easier to follow when the
        // discovery-driven half sits on one side of the tool calls.
        render::sweep(&sweep::run(client.peer()).await);
    }
    if extras.cancel {
        // Last, so the cancellation stands over nothing the other phases need:
        // every server message after it is judged against the clause, and a
        // sweep step arriving later would be judged for no reason.
        render::cancel(&cancel::round(client.peer(), CANCELLED_TOOL).await);
    }
    let clean_shutdown = client.cancel().await.is_ok();
    if report.stop == StopReason::Completed && clean_shutdown {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Drives one subscription to its end, reporting what it carried.
///
/// Before the tool loop rather than after: the loop ends by disconnecting, and
/// a subscription still open at that moment would end abruptly — which is a
/// different clause from the graceful closure this is here to exercise.
async fn drained<S: rmcp::service::Service<rmcp::service::RoleClient>>(
    client: &rmcp::service::RunningService<rmcp::service::RoleClient, S>,
) -> bool {
    // The URIs the reference server publishes and one it does not, so the
    // acknowledgment in a recording shows the server narrowing the filter
    // rather than leaving that to be assumed.
    let filter = subscribe::everything("test://static-text", "test://not-a-resource");
    match subscribe::drain(client, filter).await {
        Ok(report) => {
            eprintln!(
                "mcp-reference-host: subscription acknowledged [{}], received [{}], ended {}",
                report.acknowledged.join(", "),
                report.notifications.join(", "),
                report.ended
            );
            true
        }
        Err(error) => {
            eprintln!("mcp-reference-host: subscription failed: {error}");
            false
        }
    }
}
