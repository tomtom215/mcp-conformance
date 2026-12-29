<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright 2026 Tom F. (https://github.com/tomtom215) -->

# Changelog

All notable changes to this project are documented in this file.

The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Pre-1.0, minor releases may contain breaking changes; entries say so explicitly.

## [Unreleased]

**This release adds one variant to a public enum of `mcp-reference-host`**, which
pre-1.0 SemVer permits in a minor release ([STABILITY.md](STABILITY.md) says what counts as
breaking). Verdicts, report formats and the recorder are unchanged; the one break below is
stated again in its entry.

| Surface | Change | Migration |
|---------|--------|-----------|
| Rust API | `mcp_reference_host::run::CallPolicy` gains the variant `EchoInputSchema` (the plan for the suite's `json-schema-2020-12-preservation` scenario); the enum is exhaustive, so a `match` over it without a wildcard arm stops compiling | Add an arm, or a wildcard; the host's own `main` and tests are the only matches in this repository |

### Added

- **The everything server answers every `2026-07-28` scenario the official suite `0.2.0`
  has: 119 passing, 0 failing, 0 warnings over 37 scenarios** (`conformance/draft-readiness.json`,
  from 95 / 14 / 2 when the pin moved). The fourteen called diagnostic tools the server did
  not have; it has them now, at `2026-07-28` only (`crates/mcp-everything-server/src/
  interactive/diagnostics.rs`): the eight SEP-2322 `test_input_required_result_*` tools and
  the prompt `test_input_required_result_prompt`, each returning the `InputRequiredResult`
  its scenario prescribes (keys, messages, schemas, `maxTokens`) and completing on the retry
  with the text the scenario reads; and SEP-2575's `test_missing_capability` (`-32021`
  naming `sampling`, HTTP 400), `test_streaming_elicitation` and `test_logging_tool`.
  `test_trigger_tool_change` and `test_trigger_prompt_change` were not added: their checks
  pass by the subscription's own announcement. Underneath, the MRTR seam
  (`interactive/mrtr.rs`) asks for several inputs in one result, validates each answer
  against rmcp's result type for its method (`-32602` for a `12345` where an `ElicitResult`
  belongs), re-asks only what is missing (MRTR-024) and accepts `roots/list`; and the
  `requestState` it issues is now integrity-protected (MRTR-007, MRTR-008): HMAC-SHA-256
  under a 32-byte per-process key from the OS CSPRNG over a base64url payload carrying the
  tool, the round and the answers so far (`mrtr/state.rs`), so a later round builds on
  earlier ones without re-asking and a state the server did not issue — the suite appends
  `-TAMPERED` — is refused with `-32602` before anything in it is read. The reference
  host's sweep fetches prompts through `RunningService::get_prompt`, so a prompt that
  answers `input_required` is completed round by round like a tool (`Peer::get_prompt`
  reported that answer as unexpected). The three `2026-07-28` draft captures are
  re-recorded with the new tools and the prompt in the sweep (`corpus/draft/captured/`),
  the goldens re-blessed; the exerciser test that calls every tool of the modern server
  raises its `--max-tool-calls` past the default 25, which 30 tools exceed. New manifest dependencies of
  `mcp-everything-server`: `hmac >= 0.12.1` (new to the lock), `sha2 >= 0.10.9`,
  `getrandom >= 0.4.4`, `base64 >= 0.22.1` (all three already in the tree).
- **The official suite's `json-schema-2020-12-preservation` client scenario passes.**
  `0.2.0` lists it for `2025-11-25`; the reference host now has a plan for it (SEP-1613,
  SEP-2106): list the tools, find `json_schema_2020_12_tool`, and call `json_schema_echo`
  with the focal tool's `inputSchema` as the `schema` argument, unchanged — `$schema`,
  `$defs`, `additionalProperties`, the composition, conditional and anchor keywords all
  kept (nine checks). Before it, the host synthesised arguments from the schema and failed
  three of them (`crates/mcp-reference-host/src/run.rs`, `CallPolicy::EchoInputSchema`;
  `scenario.rs`).
- **A fifth class in the wire-schema divergence ledger, `deliberate-probe`.** The `0.2.0`
  runner's `2026-07-28` scenarios send messages they know to be invalid — three
  `server/discover` requests missing the `_meta` the revision requires, two malformed
  `inputResponses` — to watch the server reject them. The runner's own `wire-schema-valid`
  check judges only the implementation's messages, so it never flags these; the validator
  judges both directions and does. The five are recorded under the new class with links to
  the scenario sources at `v0.2.0`, and the ledger's policy text and
  `docs/plan/03-conformance-strategy.md` say what the class means
  (`xtask/src/agreement/schema_ledger.rs`, `conformance/wire-schema-divergences.json`).
- **The client leg fails a scenario that leaves no `checks.json`.** Since `0.2.0` the
  runner answers a scenario outside its `--spec-version` window with a `SKIPPED` line and
  exit 0, writing nothing, and on 2026-12-29 fourteen of the twenty-eight `auth/*`
  scenarios read as passed for one run that way. The gate now passes `--force` on every
  client scenario it names and requires exactly one new `checks.json` per scenario
  (`xtask/src/conformance/client.rs`). All twenty-eight pass: 930 checks, none failing.
- **`cargo xtask suite-currency` reads an `alpha` dist-tag that is a pre-release of
  `latest` as superseded by it** and holds the draft pin to `latest` in that case — the
  state npm is in since `0.2.0` shipped with `alpha` still at `0.2.0-alpha.12`
  (`xtask/src/suite_currency.rs`, with a test for the rule).
- **Registry entry `PROG-020`** (`2026-07-28`, `basic/patterns/progress`): every request
  MUST include the required `_meta` fields — a clause `cargo xtask spec-drift` found
  unregistered. Three quotes the specification reworded (`BASE-074`, `ELIC-060`,
  `RES-015`) are re-quoted, the censuses in `sources.json` corrected, and the new
  `extensions/events/overview` page recorded out of scope with a deferral row
  (`mcp-events-extension`, review by 2027-03-31). `spec-drift` is clean again: 363 MUST,
  196 SHOULD and 100 MAY keywords across the 25 in-scope pages, each inside a quote. The
  golden reports and pages are re-blessed for it (`PROG-020` is excluded, with its reason in
  `corpus/golden/exclusions`, so a `2026-07-28` session now counts 301 excluded clauses, not
  300) and for the vendored schema's new upstream commit in every report's `schema` link.

### Changed

- **The official suite pins are `0.2.0`**, the first stable release since `0.1.16`
  (2026-03-30), for both the `2025-11-25` gate (`VERSION`) and the `2026-07-28` ratchet
  (`DRAFT_SUITE_VERSION`, from `0.2.0-alpha.12`). Measured against it: the everything
  server passes all 33 server scenarios at `2025-11-25` (92 checks, among them the new
  `server-session-lifecycle`); the reference host passes the five protocol scenarios and
  all twenty-eight `auth/*` scenarios, so `conformance/expected-failures.yaml` is empty —
  `auth/2025-03-26-oauth-metadata-backcompat`, its one entry at `0.1.16`, passes against
  the `0.2.0` fixture; the `2026-07-28` ratchet, first re-recorded at 95 / 14 / 2 (passing /
  failing / warnings) over 37 scenarios — the fourteen all one gap, `0.2.0`'s SEP-2322
  `InputRequiredResult` scenarios and its wider `server-stateless` calling diagnostic tools
  the everything server did not have — now reads **119 passing, 0 failing** with those tools
  added (under *Added*). Every check `alpha.12` had still passes.
- **The one explained server-side agreement divergence moved scenarios.** Upstream
  conformance#338 (the `dns-rebinding-protection` probe never sent
  `notifications/initialized`) was fixed in `0.2.0`; the same omission now comes from
  `server-initialize`'s raw session-id probe, and the `LIFE-003` entry in
  `conformance/agreement-divergences.json` says so.
- **Rust 1.101.0** is the pinned toolchain (`rust-toolchain.toml`, the CI matrix, the
  container images); the MSRV stays 1.88. rmcp 3.17.0's `Peer` holds a `std::sync::Mutex`,
  which makes clippy's `significant_drop_tightening` read ordinary client handles as
  locks to drop early; each such site carries a documented `allow`.
- **Dependencies, to the newest releases outside the seven-day cooldown on 2026-12-29:**
  rmcp 3.17.0 (from 3.11.0; its `rmcp-macros` requirement is exact since 3.15.0, so the
  everything server's ceiling shim is now only what keeps a minor bump deliberate),
  jsonschema 0.67 (from 0.60), nix 0.32, `http` 1.2 as a floor, and the lockfiles with
  them. rmcp 3.17.0 itself was published 2026-12-22 13:53 UTC, six days and sixteen hours
  before the lock was written — inside the cooldown by hours, and recorded here as the
  one deliberate exception; 3.17.1 (2026-12-28) is not taken. The interop crate's and the
  fuzz crate's lockfiles follow the same rule; the Go interop module moves to go-sdk
  v1.9.1 and the other interop pins to the Dependabot proposals of the week
  (`interop/sdk-pins.env`). cargo-deny's `skip` list is rewritten for the tree as it is
  (`windows-*` duplicates from process-wrap 11; the sha2 and getrandom entries removed),
  and its `ignore` for RUSTSEC-2026-0543 (chrono, unmaintained) is now a note, because
  under config v2 that check never reached a transitive crate and the entry only drew a
  warning. `@playwright/test` 1.64.1 → 1.65.1 (the visual suite): twenty screenshot
  baselines re-taken from the CI runner — the eight report pages for the vendored schema's
  new commit in their `schema` link (801 to 819 pixels each), and twelve workbench pages
  for the new Chromium's checkbox outline (147 pixels on the library view).
- **The cross-architecture job runs the QEMU user-mode binaries by their Debian names**
  (`qemu-s390x`, `qemu-ppc`, from the `qemu-user` package) and the hints follow
  (`.cargo/config.toml`, `xtask/src/cross_arch.rs`, `scheduled.yml`).

### Fixed

- **The reference host sends `MCP-Protocol-Version` on every request after
  `initialize` in its SSE-resumption dance** (`resume.rs`, the `sse-retry` scenario). It
  did not: the dance drives rmcp's `StreamableHttpClient` seam directly and passed empty
  headers, and nothing had judged it, because the `0.1.16` fixture negotiated
  `2025-03-26`, a revision the validator has no registry for. `0.2.0`'s fixture
  negotiates `2025-11-25`, the session is judged, and `LIFE-018`/`TRAN-017` found the
  missing header. The negotiated version now travels with the session id, and the
  module's scripted-seam test asserts the header on the notification, the call and the
  reconnect, and its absence on `initialize`.
- **The recorder's TLS connector keeps rustls's `ring` provider deliberately.**
  rustls 0.23.48 deprecates `rustls::crypto::ring::default_provider()` for lacking
  post-quantum key exchange; `aws-lc-rs` fails this repository's licence allowlist and
  needs a C toolchain, so the deprecation is expected at the one call site with the reason
  beside it (`crates/mcp-trace-capture/src/http/connect.rs`). The crate's `rustls` floor is
  `0.23.48` for the same reason: below it the expectation is unfulfilled, which the floors
  job showed on the first push of this change.

### Security

- **Four RustSec advisories left the tree with the lockfile update:** RUSTSEC-2026-0592,
  -0649, -0650 and -0659, and the yanked `pin-project-lite`, `serde`, `serde_core` and
  `serde_derive` releases the previous lock held. `cargo deny check` is clean (one
  pre-existing informational warning, now a note).

## [0.7.1] - 2026-11-22

**A patch release, and the first release of everything `0.7.0` lists.** `0.7.0` was
tagged on 2026-11-21 and never published: its release run stopped at the first
SBOM attestation, before the GitHub release, crates.io, npm and PyPI steps. Nothing
under that version exists on any registry. `0.7.1` is the same code with the release
pipeline fixed, so **everything this release brings is listed under
[`0.7.0`](https://github.com/tomtom215/mcp-conformance/blob/main/CHANGELOG.md#070---2026-11-21)**:
`mcp-conformance check`, the HTML report, baselines, the npm and PyPI packages, the
container image, forty-one more clauses judged, and a breaking-changes table that is
what moving from `0.6.0` to `0.7.1` means.

### Fixed

- **The release's SBOMs carry a serial number, so they can be attested.**
  `actions/attest` (v4.2.2) takes a file for a `CycloneDX` SBOM only when
  `bomFormat`, `specVersion` and `serialNumber` are all present, and the SBOMs here
  omitted the last on purpose: `cargo cyclonedx` leaves the random serial number out
  when `SOURCE_DATE_EPOCH` makes its output reproducible. `cargo xtask sbom` now adds
  one derived from the document's own content (a version 8 UUID of its hash), so the
  same commit still gives the same bytes, and it refuses a document without one. That
  check runs on every pull request and every rehearsal; the attestation steps
  themselves run only on a tag, which is why no rehearsal had met the refusal.
- **A request head that arrives in pieces is served on the oldest dependency
  versions too.** `hyper` requires `httparse` "1.9", which admits 1.9.3, and with
  1.9.3 a request head that reaches the server in more than one read is not parsed:
  `mcp-trace-capture`'s proxy and `mcp-everything-server`'s HTTP transport dropped
  the connection with no response. Both now require `httparse` 1.9.4 or newer. A
  build from this repository's lockfile, and every release binary, already had 1.10.1
  and was never affected; a dependent that resolved the minimum was. Found by the
  minimal-versions CI job, where a test client that wrote its request in several
  small writes lost the race about once in thirty runs; measured by sending a head in
  five pieces 20 ms apart (dropped 12 of 12 at 1.9.3, served 12 of 12 at 1.9.4).

## [0.7.0] - 2026-11-21

> **Tagged, never published** (see `0.7.1`). Kept as written, because it is the
> record of what changed since `0.6.0`.

**A minor release with breaking changes**, which pre-1.0 SemVer permits and
[STABILITY.md](STABILITY.md) defines: verdicts, report formats, the trace format, the
recorder and the Rust API all change, and the table under the highlights lists every
one with its migration. It is also the first release of the `mcp-conformance` binary,
of the npm and PyPI packages and of the container image.

### Highlights

The short version of this release; every item is stated again, with its reasoning,
in the sections below.

- **`mcp-conformance check`: one command from a server to its clause report**
  ([ADR-0024](docs/plan/decisions/0024-check-an-exerciser-that-does-only-what-a-client-does.md)).
  `mcp-conformance check -- python my_server.py`, or `--url <endpoint>`. No client to
  write, no SDK, no Node.js. Read-only by default (it calls only tools the server
  annotates `readOnlyHint: true`), bounded, and it names everything it left alone.
- **Nothing to configure.** A bare `mcp-conformance` says where to start; `check` with
  no flags also leaves the report as a page to open (`report.html` beside the
  recording) and ends with one plain sentence; `--html-report FILE` writes the page
  beside any other format. `check` resumes an event stream a server closes before its
  answer (`Last-Event-ID`). The GitHub Action writes the page too (`html-file`,
  default `mcp-conformance-report.html`).
- **The official suite's OAuth client scenarios.** `mcp-reference-host` gains an
  `--oauth-conformance` mode (crate feature `oauth`, off by default; rmcp's OAuth client
  with a headless consent step that only answers at a loopback address), and the gate
  runs 20 of the suite's 22 `auth/*` client scenarios: 19 pass, and
  `auth/2025-03-26-oauth-metadata-backcompat` is recorded as an expected failure (rmcp
  refuses the fixture's issuer mismatch). Two extension scenarios are not run
  (`client-credentials-jwt`, `cross-app-access-complete-flow`). `mcp-conformance test
  --client-command` still runs the four protocol scenarios by default, so a client
  without OAuth support is not failed for it.
- **`check` probes by default.** After the ordinary requests it sends a short fixed
  list made wrong on purpose (a prompt and a resource the server does not have, a
  prompt without its required arguments, a completion it cannot resolve, an invalid
  log level or cursor), because the error-handling clauses are judged only on a
  session that carries their stimulus. None can change anything on a server; the
  summary names each with its answer; `--no-probes` leaves them out.
  Over HTTP, a server that demands a bearer token is also sent a harmless request with
  no credential and one with a token nobody issued; a server that answers `401` before
  any session exists now gets a report on how it refuses, instead of only "no session
  was established". The recorder keeps that one public `Authorization` value and no
  other.
- **Every scenario the official suite lists.** `mcp-conformance test` and this
  project's own gate run all 32 server scenarios of suite `0.1.16`, the two it marks
  pending included; the everything server passes them (47 checks) with the new
  `test_reconnection` fixture.
- **One binary.** `mcp-conformance` also offers `validate`, `requirements` and
  `completions`, which are `mcp-trace-validator`'s from the same definitions.
- **Baselines**: `--baseline` and `--write-baseline` gate on *new* findings, so a
  server with known findings can adopt the tool in CI the day it starts
  ([ADR-0025](docs/plan/decisions/0025-a-baseline-for-validate.md)).
- **Findings say whose they are.** `validate --party server` judges one end of a
  session; `mcp-conformance test` no longer blames a server for the official suite's
  own client.
- **The HTML report and the workbench are redesigned** on one token system (light and
  dark, a type and spacing scale, focus and motion). The report opens on the verdict, one
  plain sentence and what to do next, with the counts drawn as bars and a results-by-area
  table; each finding says what was seen before it quotes the rule. The workbench gains
  an app shell, a theme switch, a filterable library table and labelled charts. Still
  one self-contained file with no script, and nothing loaded from anywhere.
- **Forty-one more clauses judged**, each one the registry had excluded, found
  judgeable by re-reading all 566 exclusions. Base and lifecycle: a notification
  answered (`BASE-011`, `BASE-061`), a fallback version that is not the latest
  (`LIFE-012`). Client features: roots changed with no notification (`ROOT-002`), a
  declared elicitation mode answered method-not-found (`ELIC-005`). Server features:
  the error codes their pages name (`LOG-003`, `PROM-007`/`PROM-019`, `RES-008`,
  `RES-019`, `COMP-003`/`COMP-008`, `PAGE-011`). Transport: a terminated session still
  served (`TRAN-015`), a missing session id refused with the wrong status (`TRAN-014`),
  an invalid `Origin` refused with anything but 403 (`TRAN-007`/`TRAN-052`), a declined
  notification answered under a 2xx (`TRAN-028`/`TRAN-062`), a correctly encoded header
  rejected as a mismatch (`TRAN-090`/`TRAN-091`/`TRAN-103`, and `TRAN-101` for an
  integer respelled). Authorization: a token nobody issued served, or refused with
  anything but `401` and a Bearer challenge (`AUTH-042`, `AUTH-044`, `AUTH-047`,
  `AUTH-048`, `AUTH-081`, `AUTH-082` and their six `2026-07-28` counterparts), judged on
  the public probe credential `check` sends; and the Protected Resource Metadata a
  challenge names not being served, or naming no authorization server (`AUTH-006`,
  `AUTH-010`, `AUTH-011` and `AUTH-091`, `AUTH-141`, `AUTH-142`), judged on the document
  `check` fetches (next item). Each judges only when the session carries the stimulus,
  and is *not observed* otherwise. `2025-11-25` now judges 123 clauses (was 102) and
  `2026-07-28` 201 (was 181). **A session that passed can now fail or warn** on these.
- **A recording can hold a server's Protected Resource Metadata**
  ([ADR-0026](docs/plan/decisions/0026-one-recorded-path-the-well-known-one.md)). For a server that
  answers `401`, `check` fetches the document from where the challenge says it is (or,
  when it names no URL, from the well-known locations), with nothing of the user's on
  the request. The recorder keeps that request's path and the JSON document that came
  back: an `http` event gains `path`, written only for a path under `/.well-known/`
  (RFC 8615's home for public metadata) and never with a query, and `document`. The MCP
  endpoint's own path is still never recorded. Such a fetch is judged only as what it
  is; a test inserts one at three places in every corpus trace and requires that no
  other clause's judgement moves.
- **Every message is held to the revision's JSON Schema**, and the `2025-11-25`
  registry gains the ping, progress and cancellation pages.
- **Current as of 2026-11-21**: Rust 1.100.0, rmcp 3.10.0 (3.9.0 fixed
  RUSTSEC-2026-0462), jsonschema 0.61.2, every
  quote re-verified against the published specification, the vendored schema at
  upstream `main`.


**This release changes verdicts, report formats and what the capture tool
records, and removes one deprecated module**, as pre-1.0 SemVer permits in a minor release
([STABILITY.md](STABILITY.md) says what counts as breaking). A session that
passed under 0.6.0 can fail now with nothing in it changed: a `2025-11-25` report
carries 206 more rows than under 0.6.0 (55 judged, 151 excluded with a reason) and a
`2026-07-28` report 228 more (57 judged, 171 excluded), some clauses once excluded are judged, every message is now held to its revision's own JSON Schema, and
several checks now catch what they missed. Other checks stop failing conforming sessions. Every change
below is stated again in its entry, with the reasoning.

| Surface | Change | Migration |
|---------|--------|-----------|
| Verdict, now failing | Every message is validated against its revision's JSON Schema (the report's new `wire_schema`, [ADR-0020](docs/plan/decisions/0020-wire-schema-validation.md)): a missing required member, a wrong type, a value outside an enumeration, an unknown content-block type fails the verdict, though no requirement row changes | Fix the sender; the finding names the schema definition and the member's path |
| Verdict, now judged | With an engine to apply schemas: `BASE-017`/`BASE-073` (a schema invalid in its declared or default dialect) and `TOOL-045`/`TRAN-137`/`TRAN-082` (an `x-mcp-header` annotation on a property no chain of `properties` keys reaches) move from excluded to checked; `TOOL-011`/`TOOL-040` now hold `structuredContent` to the whole `outputSchema`, not only its presence and root type | Fix the schema, the annotation's placement, or the structured result |
| Report totals | `excluded` falls by 1 at `2025-11-25` and by 4 at `2026-07-28`, the clauses above | Re-baseline any comparison of totals across versions |
| JSON report | A report, and each summary of a multi-revision one, gains `wire_schema`; `report.schema.json` describes it | Accept the member (adding one is not breaking, STABILITY.md) |
| JUnit report | Each suite gains a `wire schema` test case, so `tests` is one more than the requirement count | Do not equate the test count with the registry's size |
| SARIF | A failed wire schema is the rule `wire-schema` (`wire-schema@<revision>` when two revisions judged it), one result per invalid message | None |
| Rust API | `Report` gains `wire_schema` and `has_errors()` counts it; `RevisionSummary` gains `wire_schema`; new `mcp_trace_validator::wire_schema` and `mcp_conformance_core::wire_schema` modules | Both structs are `#[non_exhaustive]`; nothing to change unless you read `has_errors()` as "a row failed" |
| Licence | `mcp-conformance-core` is `MIT AND Apache-2.0`: it ships the specification's JSON Schemas under the specification's licence (`spec-schema/LICENSE`) | Check the expression against your licence policy |
| `validate`, several traces | When a trace cannot be judged, the overall verdict is `incomplete`: the JSON envelope's `verdict` gains that value (and is no longer `null` when nothing was judged) plus `unjudged_traces`; JUnit gains an `<error>` test case and an `errors` count; SARIF reports `executionSuccessful: false`. A run that judged every trace renders as before | Treat `incomplete` as not passing; the exit code (2 or 3) is unchanged |
| `validate` flags | `--max-events 0` and `--max-line-bytes 0` exit `2` (bad invocation), not `3` | Pass a limit of at least 1 |
| `validate` human output | At most 20 findings under a clause, then a count of the rest | `--all`, or a machine format, for every finding |
| Rust API | `context::draft` removed (deprecated in 0.6.0) | `context::stateless` holds the same items |
| Rust API, `mcp-trace-capture` | `traces::Traces::respond` takes a third argument, `succeeded`; `http::Options`, `traces::Traces`, `traces::Route` and `recorder::Recorder` are no longer `UnwindSafe` or `RefUnwindSafe`; `framing::Line` is `#[non_exhaustive]` and gains `Unterminated`; `signals::Stop` gains `Quit`; `http::Unrecorded` gains `over_budget`, `refused_paths`, `refused_connects` and `stalled_bodies`, `stdio::Unrecorded` gains `unterminated`; `http::Options` gains `buffer_budget`, `header_read_timeout`, `connect_timeout` and `body_read_timeout`, and `http::Options::new` sets `preserve_host` for a loopback upstream; `run::http` takes `impl Into<HostHeader>` (a `bool` still compiles: `false` now means "by the upstream's address"), and `http::is_loopback` and `run::HostHeader` are new | Pass whether the response was a 2xx; wrap any of the four in `AssertUnwindSafe` to move it into `catch_unwind`; match `Line` with a wildcard arm (the structs are `#[non_exhaustive]`) |
| `mcp-trace-capture http` | A request path with a `.` or `..` segment is answered `400` by the proxy; `CONNECT` is answered `405`, and a path that is not UTF-8 once percent-decoded, or has a `.` or `..` segment once decoded and shorn of `;parameters`, `400`; a request head not complete within 30 s, or an idle kept-alive connection, is closed, and a request body that stalls for 60 s is answered `408`; an upstream not connected within 10 s is a `502`; ids the server has not assigned share one trace until it accepts one | Send normalized paths; nothing to do for a conforming client |
| `2026-07-28` verdict, new rows | `CANC-003`/`CANC-011`: a server `notifications/cancelled` naming anything but a `subscriptions/listen` request fails | Servers end only subscriptions this way |
| `2026-07-28` verdict, new rows | `PROG-001`/`002`/`003`, and on stdio `PROG-005`/`008`: a progress token that is not a string or integer, one shared by two unanswered requests, a `progress` value that does not increase, progress after the answer | Fix the sender |
| `2026-07-28` verdict, new rows | Over Streamable HTTP, `TRAN-132`–`TRAN-136`: an `Mcp-Param-*` header for a `null` or absent parameter, a `HeaderMismatch` for a POST that omitted one correctly, a result for a POST missing the header its body requires | Clients omit the header when there is no value; servers reject a missing header and accept an omitted one |
| `2026-07-28` verdict, new rows | Rows restating rules already judged share their checks, so an existing failure also fails them: `TRAN-066`/`TRAN-120`/`MRTR-001` → `BASE-084`, `TRAN-123` → `CANC-005`, `TRAN-079` → `TRAN-130`, `TRAN-097` → `TRAN-131` | Gate on requirement IDs, not on how many rows fail |
| `2026-07-28` verdict | `TRAN-081`, which was excluded, is judged by `TOOL-034`'s check: over Streamable HTTP, a header-mirrored integer outside ±(2^53−1) fails both | Keep mirrored integers in the safe range |
| Verdict, now failing | `BASE-052` (and `BASE-009` at `2025-11-25`): a `"id": null` error answering a request whose id could be read, on Streamable HTTP | Answer with the request's id |
| Verdict, now failing | `BASE-039`: a `subscriptionId` naming no `subscriptions/listen` request (including `"1"` for id `1`) | Tag with the listen request's id, as sent |
| Verdict, now failing | `BASE-034`, `MRTR-012`, `MRTR-013`: URL-mode elicitation to a client without `elicitation.url`; sampling with `tools`/`toolChoice` to one without `sampling.tools` | Check the sub-capability, not only the top-level one |
| Verdict, now failing | `LOG-009`: an untagged log sent while no request but a `subscriptions/listen` is in flight; `SUBS-002`: a reopened subscription's missing acknowledgment | Send logs on a request's stream; acknowledge every opening |
| Verdict, now failing or warning | `TOOL-034`: a header-mirrored integer of 2^63 or more, or written as a float (`9007199254740992.0`); `BASE-040`: `traceparent` version `ff`; `TRAN-068`: an SSE response whose media type is not lowercase, without `X-Accel-Buffering: no` | Fix the sender |
| Verdict, no longer failing | `LIFE-001`/`LIFE-004` at `2025-11-25` (a dual-era client's refused modern attempt over Streamable HTTP before `initialize`), `SUBS-001` (reused subscription ids), `MRTR-018` (a round before the recording), `TRAN-124` (a reused cancelled id), `CACH-008` (`ttlMs` written as `60000.0`), `BASE-040` (a higher `traceparent` version with extra fields), `TRAN-070` (a stream close after another response), `TRAN-073`/`TRAN-074`/`VERS-001`/`TRAN-096` (another defined rejection; a discover probe answered with its result), `BASE-031`/`BASE-045`/`TRAN-097`/`TRAN-100` (a retry after a null-id refusal), `BASE-034`/`MRTR-012`/`MRTR-013` (a reused request id) | None: these failed conforming sessions |
| Verdict, now not observed | `TRAN-074` on stdio (an HTTP clause; `VERS-001` judges stdio); `DISC-002`/`TRAN-128` over Streamable HTTP (stdio rules) | None; `VERS-001` still judges the unsupported-version rule on stdio |
| SARIF | Findings against `TRAN-074` name a new check, so their fingerprints change | An open alert for one closes and reopens once |
| `mcp-trace-capture` traces | A message whose parsed value would differ from its text (an integer past 64 bits, a repeated member name) is recorded as its raw line over stdio and left out over HTTP; SSE events whose type is not `message` are not recorded; a forced HTTP stop ends the trace with `transport-abort` | None for a conforming peer; the summary counts what was left out |
| `mcp-trace-capture stdio` | A stop gives the server 1 s (was 3 s) before its process group is killed, inside the official SDKs' 2 s; on Windows the exit code is the server's whole code, not its low eight bits | A server needing longer to shut down should finish on stdin closing |
| Report totals | Against 0.6.0, every change in this release together (the wire-schema row above included): a `2025-11-25` report has 348 rows (was 142) and `excluded` 225 (was 86); a `2026-07-28` report has 501 (was 273) and `excluded` 300 (was 149) | Re-baseline any comparison of totals across versions |
| Verdict, new rows | `AUTH-045`/`AUTH-049`/`AUTH-124`/`AUTH-130`: a protected server's challenge with the wrong status for its declared error (`invalid_token` not 401, `insufficient_scope` not 403); with the others of the 12 judged `AUTH` rows, from the `WWW-Authenticate` header ([ADR-0022](docs/plan/decisions/0022-judge-the-challenge-not-the-flow.md)) | Answer each error with the status the authorization page names |
| Trace format | An `http` event may carry `path` (a request to a well-known URI, and the answer to it) and `document` (the JSON that answer carried). `trace-event.schema.json` describes both | A consumer that rejects unknown members: accept them. An event with a `path` is not MCP traffic; skip it, or use `mcp_trace_validator::fetches::split` |
| `mcp-trace-capture http` | A request that reaches the server under `/.well-known/` is recorded with its path (never its query), and a JSON answer to it is the `document` of the response's `http` event, where 0.6.0 wrote a `message` event. Reachable only when the upstream URL has no path of its own, as under `mcp-conformance check` | Read the document from the `http` event |
| Rust API | `mcp_conformance_core::trace::EventBody::Http` gains the fields `path` and `document` | Code that builds the variant adds `path: None, document: None`; code that matches it without `..` names them |
| Rust API | New: `trace::RECORDED_PATH_PREFIX` and `trace::records_path`; `mcp_trace_validator::fetches` (`split`, `Fetches`) and `TraceContext::with_fetches` | A caller that builds a `TraceContext` itself splits the events first, as `engine::validate` does; nothing to change otherwise |
| Verdict, new rows | `AUTH-006`/`AUTH-010`/`AUTH-091`/`AUTH-141`: the URL a `Bearer` challenge names as `resource_metadata`, fetched, answers anything but `200` with a JSON object. `AUTH-011`/`AUTH-142`: a returned document names no authorization server. Judged only on a recording that holds the fetch | Serve the document where the challenge says it is, with `authorization_servers` |
| Rust API | `mcp_conformance_core::trace::RECORDED_HEADERS` and `mcp_everything_server::tap::RECORDED_HEADERS` are `[&str; 11]` (were `[&str; 10]`): `WWW-Authenticate` is recorded | Iterate the array or take it as a slice, not by its length |
| JSON report | A report, and each summary of a multi-revision one, gains `extensions` when the session exercised an extension ([ADR-0023](docs/plan/decisions/0023-extensions-are-reported-never-scored.md)); `report.schema.json` describes it, and its `source.url` pattern also admits an extension's own publication | Accept the member; the verdict never reads it |
| SARIF | Findings against an extension's clauses are results at level `note`, with `properties.extension` and `properties.scored: false` | A consumer treating every result as an error filters on the level or on `scored` |
| JUnit | One more suite per exercised extension, named `… (revision, extension ID, not scored)`; its findings sit in passing cases' `<system-out>`, never a `<failure>` | None: those suites hold no failures |
| Registry data | `TOOL-033` and `TRAN-080` quotes rewritten in the flattened-list form (`; ` between items), the clauses unchanged. `TOOL-034` and `TRAN-081` each bundled clauses binding different parties: both now name only the safe-integer bound (binding the client), and the reachability and client-rejection clauses are `TOOL-045`, `TOOL-046` and `TRAN-137` | Key on the requirement ID; gate on the new IDs for the clauses that moved |
| Verdict | A session with a completed `initialize` handshake is judged under the revision the server's result negotiated, alone: one that proposes X and negotiates Y is no longer also judged at X, and one that negotiates a revision with no registry (such as `2025-03-26`) exits `2`, naming both, where it was judged at what else it declared ([ADR-0018](docs/plan/decisions/0018-judge-the-declared-revision.md) §Amendment) | `--revision X` judges the proposal; a trace with no completed handshake is judged as before |
| Verdict, now failing | `data` of image and audio content and `blob` of binary resource contents that is not base64 also fails the report's `wire_schema`: the schema's `format: "byte"` is now asserted (`uri` and `uri-template` are not; [ADR-0020](docs/plan/decisions/0020-wire-schema-validation.md) §Amendment) | Send base64; the clause checks for these fields already failed them |
| JSON report | Every row gains `actor` (required by `report.schema.json`, so a report from an earlier version no longer validates against that schema; the Rust types still read one) and every finding `party`; a report gains `party_view` when `--party` was given and `unanswered_requests` when the trace ended with requests unanswered | Accept the members; validate old reports against the old schema |
| JUnit, SARIF, HTML | Each carries the party a finding is held against, and the unanswered-requests note | None |
| `validate --party` | New: `--party client\|server` counts only that party's findings (and those held against nobody, which the verdict line says it counted) toward the verdict and exit status | None; without it the verdict and exit status are unchanged |
| Rust API | `report::{Party, PartyTally, TraceEnding, UnansweredRequest, UnansweredRequests}` are new; `Report` gains `party_view` and `unanswered_requests`, `RequirementReport` gains `actor`, `Finding` gains `party` (a report written before them still deserialises, with `None`); `declared::Selection` gains `proposed`, `UnjudgeableRevisions` gains `negotiated` and `proposed` (each is `#[non_exhaustive]`) | None for callers that read; construct through the crate's functions |
| `2025-11-25` verdict, new rows | `PING-001`, `PROG-009`–`PROG-011`, `PROG-013`–`PROG-016`, `PROG-019` and `CANC-018`–`CANC-020` are judged, in both directions: a ping answered with content or with an error (unless the error rode an HTTP error status, which is the transport refusing the request, as the `400` an unsupported `MCP-Protocol-Version` requires), a progress token that is not a string or integer, shared by two unanswered requests of one party, or never issued in the session, progress that does not strictly increase or continues after completion (`PROG-019` on stdio only) or after a task's terminal status, a task whose progress token changes, a cancellation naming a request its sender never issued, a cancelled `initialize`, and a task cancelled by notification now fail; `CANC-021` warns (stdio only) on an answer to a cancelled request once the receiver demonstrably read the cancellation | Stop doing those; re-baseline totals (every `2025-11-25` report gains 27 rows: 13 for judged clauses, 14 excluded) |

### Removed

- **`context::draft`**, deprecated in 0.6.0 as promised there: use
  `context::stateless`, which holds the same items.

### Fixed

- **`watch` could print a finding and then withdraw it** when a first `initialize` was
  refused and a later one served: the refused one was judged under the newest revision
  until the session declared its own. Findings are now held while a handshake is
  unresolved.
- **`check` gave up on a server that closed an answer's event stream to be polled**
  (SEP-1699): it reported the session ended and exercised nothing after it. It now
  returns with `Last-Event-ID`, after the `retry` the server asked for (capped at two
  seconds, three times at most).

- **`mcp-everything-server` in its `2025-11-25` mode named `2026-07-28` among the
  revisions it supported** (rmcp's whole list, in `server/discover` and in what
  `initialize` would agree to) and did not keep that revision's rules: no `serverInfo`
  in results (`BASE-037`), and log notifications no request asked for (`LOG-008`).
  `mcp-conformance check` found it. The mode now names the revisions up to its own and
  answers a `2026-07-28` request with `UnsupportedProtocolVersionError` (`-32022`, HTTP
  `400`) listing them. **Behaviour change** for anyone who sent that mode `2026-07-28`
  requests: use `--protocol-version 2026-07-28`. `cargo xtask draft-readiness` measures
  the stateless mode alone (42 passing / 0 failing on `0.2.0-alpha.12`).

- **`mcp-conformance test` held a server to the official suite's own client's
  findings.** A conforming third-party server ended `agreement: does not hold`
  because the suite's client calls `logging/setLevel` and others on servers that
  never declared them (`LIFE-009`). Each report is now viewed for the subject's
  party: the other end's findings are listed, labelled, and set aside.
  **Behaviour change:** `sessions.verdict` in `test`'s JSON is the subject's verdict;
  `agreement.party` and `agreement.divergences.set_aside` are new.
- **`check` blamed a server that was not there.** A URL nothing answers at ended
  "the server answered HTTP 502", which was the recorder's own status; it now ends
  "cannot reach the server at <url>: <cause>". A program that cannot start is named
  once, not twice.
- **`requirements <ID>` refused an ID of the other revision while naming it.** With no
  `--revision`, an ID is now looked up in the revision that has it.
- **The recorder's hints.** A `404` the MCP server itself sent (a JSON-RPC error or an
  event stream) no longer draws "is the endpoint path right?"; a `403` to a client's
  foreign `Host` suggests `--no-preserve-host`.
- **The workbench and `library list` named no server for a `2026-07-28` session**; they
  now read `serverInfo` from the discover result's `_meta`.
- **`watch`'s tally** says how many clauses its findings are.
- **Four `2026-07-28` quotes** follow upstream's rewording (`AUTH-124`, `BASE-041`,
  `BASE-052`, `RES-018`), and the skills extension's entries follow its move to
  `specification/beta/skills.mdx`. No check, level or verdict changed; a report's
  `quote`, `section` and schema link text did.

**Checks that missed failures**

- **`TOOL-011`/`TOOL-040`** ("Servers MUST provide structured results that conform
  to this schema") judged only that `structuredContent` was present and, for an
  object schema, an object, so `{"temperature": "warm"}` passed a schema typing it
  `number`. It is now validated against the `outputSchema` in its declared dialect;
  a schema the engine cannot apply (an unknown dialect, or a `$ref` to a document
  outside it, which is never fetched) is still held only to its root type.
- **`TRAN-079`** judged only that a mirrored `Mcp-Param-*` header was present, not
  its value (`transport.x-mcp-header-value-mirrored`); **`TRAN-029`/`TRAN-063`**
  judged only success statuses, so a `4xx`/`5xx` JSON-RPC error with no
  `Content-Type` passed. Both found by the `mcpsnoop` comparison.
- **`BASE-039`** checked only a `subscriptionId`'s presence; its value must be "the
  JSON-RPC ID of the `subscriptions/listen` request". A tag matching no listen
  request in the trace now fails, including `null` and `"1"` for a request whose id
  is `1` (ids compare as values).
- **`BASE-034`, `MRTR-012` and `MRTR-013`** compared only top-level capability
  names: a URL-mode `elicitation/create` to a client declaring only
  `elicitation.form`, or a `sampling/createMessage` with `tools` or `toolChoice` to
  one without `sampling.tools`, now fails (no `mode` counts as form mode, and an
  empty `elicitation: {}` as form-only declared, as `client/elicitation`
  specifies). They also looked capabilities up by id across the whole trace, so
  after a client reused an answered id — which `2026-07-28` permits — an
  `input_required` result was judged against a *later* request (failing a server's
  elicitation because a later request with that id had not declared
  `elicitation`); each is now judged against the request it answers.
- **`LOG-009`** judged only logs tagged with a subscription id. A
  `notifications/message` must ride the response stream of the request that set
  the level, so it now also fails an untagged log sent while nothing but a
  `subscriptions/listen` is in flight, unless a later response answers a request
  sent before the recording began.
- **`SUBS-001`/`SUBS-002`** keyed subscriptions by id alone, so a
  `subscriptions/listen` reusing a closed subscription's id replaced it: the old
  stream's notifications were judged by the new filter (a false `SUBS-001` failure)
  and never examined (a missed `SUBS-002` acknowledgment). A subscription is now
  open from its request until its response or a cancellation naming it, each
  opening owes its own acknowledgment, and a tagged message is judged against the
  subscription open when it was sent.
- **`TOOL-034`** read arguments as 64-bit signed integers, which serde_json cannot
  hold for 2^63 and up, so the largest out-of-range values went unjudged. Any
  number with no fractional part is now an integer (as for `CACH-008`):
  `9223372036854775808` and `9007199254740992.0` fail, `1.0` passes.
- **`BASE-040`** read every `traceparent` as version `00`, so it failed a higher
  version with fields after the flags, which W3C Trace Context allows (future
  versions are "additive"), and passed `ff`, which it forbids. `00` is still
  exactly four fields, a higher version is judged on the four it shares with `00`,
  and `ff` fails.
- **`TRAN-068`** recognized only a lowercase `text/event-stream`; media types are
  case-insensitive (RFC 9110 §8.3.1), so a `Text/Event-Stream` response without
  `X-Accel-Buffering: no` now warns too.
- **Base64 in image, audio and blob data** was held only by the clause checks on
  prompts and resources: the schema's `format: "byte"` was an annotation the engine
  ignored, so an image `data` in a tool result that was not base64 passed every check
  (`corpus/violations/wire-schema-tool-image-data-not-base64.jsonl`). The engine now
  asserts `byte` with the same predicate the clause checks use, and nothing else
  ([ADR-0020](docs/plan/decisions/0020-wire-schema-validation.md) §Amendment). The
  official runner registers `byte` as always valid (`addFormat("byte", true)` in the
  `0.2.0-alpha.12` bundle), so a non-base64 value this fails, the runner passes.

**Checks that failed conforming sessions**

- **`SUBS-001` accepts `notifications/tasks` requested through the tasks extension's
  `taskIds` filter**, and **`TOOL-040` judges a task-augmented call's completed result**
  (from `tasks/get`) against the tool's `outputSchema`, not the `CreateTaskResult`
  handle. Both failed conforming tasks sessions; no committed verdict moves.
- **A null-id answer on Streamable HTTP now closes its request for every check**,
  not only `TRAN-073`/`TRAN-096`, when its status ties it to one POST. Left open, a
  retry with the same id failed `BASE-045` and its result was held against the
  first request (`BASE-031` after a `-32602` for a malformed `_meta`,
  `TRAN-097`/`TRAN-100` after a header mismatch). So `BASE-052` (and `BASE-009` at
  `2025-11-25`, sharing its check) judges such an answer instead of *not observed*:
  `null` for a request whose id could be read fails, as the clause excuses only
  "error cases where the ID could not be read". Two `2026-07-28` corpus goldens
  record that new failure.
- **`BASE-009`/`BASE-052` accept the id-less error a server may return in the body
  of a `403` Origin refusal**, which both revisions' transport pages permit (the
  official suite's DNS-rebinding scenario drew it). The everything server's
  refusal body now omits `id` rather than sending `null`, which the schema does not
  admit.
- **A request a protected server refused with 401 (or 403 with a challenge), resent
  by the client with the same id,** no longer fails `BASE-003`/`BASE-045` or counts
  as a second session: the refused request was not delivered. The refusal's OAuth
  error body (`{"error":"invalid_token"}`) is no longer judged as a JSON-RPC message
  (it failed `BASE-006`/`008`/`009` and the wire schema).
- **A request that earns more than one rejection may draw any of them.** A POST
  whose `MCP-Protocol-Version` header disagrees with a body `_meta` naming a version
  the server does not implement may get `-32020` (`HeaderMismatch`) or `-32022`
  (`UnsupportedProtocolVersionError`), which the specification defines without
  ordering, yet `TRAN-073` failed the first and `TRAN-074`/`VERS-001` the second;
  likewise `-32022` against the `-32602` a missing required `_meta` field draws.
  `TRAN-073`, `TRAN-074`, `VERS-001` and `TRAN-096` now accept the code of any
  rejection the request also earned; a result, or any other code, still fails. A
  `server/discover` probe answered with the `DiscoverResult` listing the versions
  the server does implement no longer fails `TRAN-074`/`VERS-001`: it is the
  outcome `basic/versioning`'s compatibility matrix names.
- **`LIFE-001`/`LIFE-004` at `2025-11-25` failed a dual-era client's modern first
  attempt over Streamable HTTP**, which `2026-07-28` permits ("detect which era the
  server implements by attempting a modern request first", then fall back to
  `initialize`). Such an attempt — a request carrying the per-request `_meta`
  revision, sent before the first `initialize`, that no result answered — is now
  set aside, as a failed stdio `server/discover` probe already was. A legacy
  request with no `_meta` before `initialize` still fails.
- **`MRTR-018`** failed a retry carrying `requestState` with no recorded
  `input_required` before it, but `requestState` is designed to reach a server
  instance that never saw the round, and a capture can start mid-flow. Like
  `MRTR-015`/`MRTR-016`, it now judges only retries of a recorded round.
- **`TRAN-124` on stdio** failed any later response with the id of a request
  cancelled by notification,
  including the answer to a new request reusing that id after the first was
  answered. A new request now clears the cancellation, progress token and send time
  recorded under its id, as the Streamable HTTP check (`TRAN-070`) already did.
- **`TRAN-070`** read a `transport-close` recorded straight after a response as
  cancelling the one other request still open, failing a subscription answered
  after a `tools/call` beside it completed; it is that response's stream ending
  ("The final JSON-RPC response SHOULD terminate the stream").
- **`CACH-008`** accepted only a `ttlMs` that parses as a 64-bit signed integer, so
  `"ttlMs": 60000.0` failed, though the schema's JSON Schema `integer` admits any
  number with a zero fractional part. It now accepts any non-negative number with
  no fractional part, and still fails a negative or fractional one.
- **A session whose server negotiated another revision was judged at the client's
  proposal.** The official suite's `sse-retry` scenario answers a `2025-11-25`
  `initialize` with `2025-03-26`; the client then sends POSTs without
  `MCP-Protocol-Version`, which `2025-03-26` does not define, and `LIFE-018` and
  `TRAN-017` failed it against a correct client (recorded as `our-bug (revision
  attribution)` in `conformance/wire-findings.json` until now). A completed handshake
  is now judged under the revision the server's result names, alone; the client's
  proposal, when it differs, is noted on stderr, and a negotiated revision with no
  registry is refused (exit `2`) rather than approximated by the proposal
  ([ADR-0018](docs/plan/decisions/0018-judge-the-declared-revision.md) §Amendment).
  `mcp-conformance test` lists such a session as unjudged, with that reason.

**Which clauses a check judges**

- **`TRAN-074` is judged on Streamable HTTP only.** It is the transport page's
  unsupported-version rule (under `#protocol-version-header`) but shared
  `VERS-001`'s check, so a stdio session answering `-32022` correctly reported a
  `TRAN-074` *pass*. Its own check, `transport.unsupported-version-error-http`,
  reports *not observed* on stdio, where `VERS-001` judges the rule as before.
  Three stdio goldens record the change; findings against `TRAN-074` name the new
  check, so their SARIF fingerprints change and an open code-scanning alert for one
  closes and reopens once.
- **`DISC-002`/`TRAN-128` are judged on stdio only.** Both state the stdio probe
  rule; over Streamable HTTP a dual-era client "MAY detect which era the server
  implements by attempting a modern request first", and doing so drew a warning.
  The committed HTTP probe capture loses its two warnings, and both clauses join
  the list no capture reaches.
- **`TOOL-034` and `TRAN-081` name one clause each.** Each quote joined list items
  binding different parties: the safe-integer bound on a mirrored value (the
  client's, judged by `tools.x-mcp-header-integer-range`), static reachability (the
  server's schema) and, in `TOOL-034`, the client's duty to reject an invalid
  definition. So the rows disagreed about whom the integer sentence binds:
  `TRAN-081` was excluded because "the safe-integer bound … require[s] walking the
  tool's JSON Schema", while `TOOL-034` judged it. Both now quote only the bound,
  bind the client and share the check. Reachability is `TOOL-045` and `TRAN-137`,
  the rejection duty `TOOL-046` (twin of `TRAN-083`); these and `TRAN-082`, first
  left excluded for want of telling subschemas from instance data, are now all
  judged (see Added).
- **The `2026-07-28` page set's reason for excluding `deprecated` was wrong**: it
  said the page had no keyword instances, but it carries a SHOULD NOT and a SHOULD.
  The page stays out of scope for the reason that holds: those keywords bind an
  implementer's adoption plans, which no trace carries.

**`validate`, `requirements` and the GitHub Action**

- **A multi-trace `validate` run that could not judge a trace no longer reads as
  passing.** With a malformed trace among good ones it exited 3 yet reported
  `overall verdict: pass` (`"verdict": "pass"` in JSON), no JUnit suite for the
  trace, and `executionSuccessful: true` in SARIF. The overall verdict is now
  `incomplete`, and each format names each such trace with its error: a
  `not judged:` section (human), `unjudged_traces` (JSON), a suite with an
  `<error>` test case and an `errors` count on `<testsuites>` (JUnit), an error
  notification located at the trace with `executionSuccessful: false` (SARIF).
  **This can break a consumer**; the JSON `verdict` is also no longer `null` when
  no trace was judged. A run that judged every trace renders byte-for-byte as
  before; `report.schema.json` documents the new members.
- **Errors about a trace's content name the trace** when several are judged
  (`error: traces/b.jsonl: malformed trace: line 4: …`); a single trace reads as
  before. Hints now cover a glob the
  shell passed through unmatched, a directory, a trailing blank line at the end of
  the file, and a bare JSON-RPC message with no event around it. A record's parse
  error no longer repeats serde's `line 1`, which contradicted the line it named;
  the column stays.
- **The human report lists at most 20 findings under a clause**, then counts the
  rest and says how to see them: a trace repeating one defect 250,000 times printed
  four million lines. `--all` lists every clause *and* every finding; JSON, JUnit
  and SARIF carry every finding, and a report with 20 or fewer per clause is
  unchanged.
- **Flags.** `--strict` over several traces notes once, naming the traces it
  failed, not once per trace with nothing to tell them apart. A repeated
  `--revision` is judged once, not as two identical columns. `--max-events 0` and
  `--max-line-bytes 0` are refused as bad flags (exit 2) rather than failing every
  trace as malformed.
- **`requirements`.** `requirements --help` offers only `human` and `json` (it
  listed `junit` and `sarif`, then rejected them). `requirements --excluded` prints
  why, as its help promised ("with why"): a `why:` line with the registry's reason
  follows each row, which showed only `(excluded)`; the JSON form, which always
  carried `exclusion`, and the listing without `--excluded` are unchanged. An ID of
  the other revision says which has it (`requirements BASE-003` at the default
  `2026-07-28`: "it is a 2025-11-25 requirement: pass --revision 2025-11-25").
- **Library text no longer names CLI flags.** `Report::render_human` told library
  callers to "re-run with `--revision …`"; it now words the advice without a flag,
  and the CLI asks for its own wording (`HumanOptions::cli`).
- **A crafted trace could make `validate` take minutes.** Era detection before
  `initialize`, request/response pairing and the handshake count each scanned
  forward from every request for its answer, quadratic in unanswered requests, and
  every HTTP check rebuilt the HTTP framing. Lookups are now indexed once (keyed by
  canonical id, confirmed by value equality, so pairing is unchanged) and the
  framing built once per trace; instruction counts grow linearly with the trace. On
  one 4-vCPU Xeon at 2.10 GHz, release builds, three runs each: 80,000
  pre-`initialize` requests over Streamable HTTP, 35.8 s before and 6.0 s after;
  20,000 unanswered requests then 20,000 unmatched responses, 4.25–4.36 s before
  and 0.46–0.64 s after.
- **`validate` read the whole input before any limit applied**: a 1 GiB file
  reached 1 GiB of memory before `--max-line-bytes` refused its first line, and
  `validate /dev/zero` never ended. Lines are now read one at a time, stopping
  after the line `--max-events` refuses or at a line over `--max-line-bytes`, whose
  length is counted without being kept (up to sixteen times the limit; beyond that
  the error gives a lower bound). The same file now peaks at 70 MiB, `/dev/zero`
  exits `3` in half a second, and an earlier line's error is still reported first.
- **Human output escapes control characters** (`\u{1b}`): findings quote the trace
  (a method name, an id), so an `ESC` sequence in a recorded method could rewrite
  the terminal or a CI log. JSON, JUnit and SARIF already escaped them.
- **JUnit output replaces U+FFFE and U+FFFF with U+FFFD.** Like the C0 controls the
  renderer already replaced, they are outside XML 1.0's `Char` production, so a
  trace naming a method with either produced a report a strict CI parser rejects.
- **The GitHub Action writes its reports when the validator cannot start.** A
  `traces` pattern matching nothing wrote none, and a lone unreadable or malformed
  trace left both files empty, so the README's paired `upload-sarif` step
  (`if: always()`) failed and hid the real error. Each configured report is now a
  SARIF run marked `executionSuccessful: false`, or a JUnit `<error>`, naming the
  problem; the `exit-code` output is unchanged. `action.yml` now says exit `2` also
  covers output not written, and `fail-on-findings: false` stops exit `2` and `3`
  failing the step too.

**`mcp-trace-capture http`**

- **Memory no longer grows with concurrent exchanges.** Each request body and
  non-SSE response was read whole, up to `--max-message-bytes`, with no limit on how
  many at once: eight concurrent 60 MB POSTs held 488 MB. Bodies and SSE events now
  share one budget of four times `--max-message-bytes` (256 MiB by default); one
  arriving while it is spent is streamed on intact, left out of the trace, and
  counted in the exit summary.
- **Session ids the server has not accepted no longer open traces or take over the
  current session.** With `{session}`, every unseen `Mcp-Session-Id` began a
  numbered file and a never-removed map entry (a file per invented id), and became
  the session later id-less requests joined even when answered 404. Such exchanges
  now share one trace, apart from the current session's, until the server answers
  one with a 2xx, making that trace the id's session and the current one; a refused
  id is not remembered, and a `DELETE` the server accepts ends its session.
- **Timeouts.** `axum::serve` set no timer, so hyper's header read timeout never
  applied; the proxy now serves through hyper with a 30-second request-head
  timeout, which also closes kept-alive connections idle that long. An upstream
  that never completes the connection is a `502` after 10 seconds, not whenever
  the operating system gives up; a connected one may still take as long as it likes
  to answer.
- **Paths and redirects.** A path with `.` or `..` segments (spelled out or
  percent-encoded), which reached `/mcp/../../secret` for `/../../secret` with
  `--upstream http://h/mcp`, is answered `400` by the proxy, not recorded, and
  counted at exit. The proxy's root path reaches the `--upstream` URL itself; it
  appended `/` (making `/mcp/`, which servers answer with a redirect), so no client
  URL reached exactly `/mcp`. Other paths are still appended (`/x` reaches
  `/mcp/x`). A `Location` pointing into the upstream is pointed back at the proxy,
  so the client stays in the recording, via the local address the client's
  connection reached, not its `Host` header (`Host: evil.example` had turned it
  into `http://evil.example/…`).
- **Headers.** `Content-Length` is forwarded as sent, both ways: a `HEAD` response
  reached the client as `content-length: 0`, and a body over the message limit went
  out chunked. `Proxy-Connection` (hop-by-hop in practice) and `Expect` (asking the
  upstream to approve a body the proxy had already accepted and read) are no longer
  forwarded upstream.
- **A plain `http://` upstream works where the platform has no root certificates**
  (a minimal container). They were loaded for every upstream, failing after the
  trace file and the "listening on" line, leaving an empty trace that made the next
  run refuse to start without `--force`; they are now loaded only for an `https://`
  upstream, before the trace file is created.
- **Stopping cuts only standalone event streams.** Every event stream was ended
  cleanly at once, including SSE responses to POSTs, whose response then never
  arrived. Only the GET stream a client holds for its session is cut, aborted
  rather than ended so the client can tell it from one the server finished; a
  POST's SSE response gets the same 3 seconds as any other request in flight.
- **Aborted exchanges are recorded as such.** A forced stop (a second signal) cuts
  off the requests in flight but recorded an orderly `transport-close`; it now ends
  the trace with `transport-abort`. A client that disconnects mid-body is recorded
  as `transport-abort` too, where its request's `http` event stood alone,
  unanswered. Events refused because the trace was already closed are counted in
  the summary, over HTTP and stdio alike.
- **Only SSE events of type `message` are recorded.** One with another `event:`
  type was recorded as a message, though MCP clients (both official SDKs') ignore
  it; it is forwarded, left out, and counted.
- **A refused `--upstream` is never repeated.** A value that would not parse
  (`http://user:pa ss@host/`, `?key=SEC RET`) was echoed whole, credentials and
  all, as was a scheme other than `http`/`https`; errors now say what is wrong
  without the value.

**`mcp-trace-capture stdio`**

- **An official SDK stopping the wrapper no longer strands the server, and the
  trace is always closed.** The Python and TypeScript stdio clients close stdin,
  wait 2 seconds, send `SIGTERM`, wait 2 more, then `SIGKILL` the wrapper
  (TypeScript) or its process group (Python), never the server's. The wrapper
  relayed `SIGTERM` and waited 3 seconds, so it was killed mid-wait, leaving a
  server ignoring `SIGTERM` running and the trace unclosed. A stop now writes the
  closing `transport-close` first, then gives the server and anything still holding
  its stdout 1 second (was 3) from the signal before the group is killed. Later
  output is relayed and counted in the summary (`N event(s) came after the trace was
  closed`), not recorded; a stop ending in a kill ends the trace with that
  `transport-close`, not `transport-abort`.
- **Signals.** `SIGQUIT` is now a stop request like `SIGINT`, `SIGTERM` and
  `SIGHUP`; its default action ended the wrapper at once, orphaning the server in
  its own process group with the trace unclosed. On Windows a Ctrl-C between two
  waits is no longer lost to the default handler (ending the capture without its
  closing event): the listener is created once, at start, not per wait.
  Compile-checked only, not yet run on Windows.
- **On Windows the wrapper exits with the server's whole exit code**, not its low
  eight bits, which made a server exiting 256 exit 0. Unix behaviour is unchanged.
- **A last line with no newline is recorded as a string, even when it is JSON.**
  stdio framing never delivered it, and both official SDKs drop it; it is recorded
  like other undelivered lines and counted in the summary.
- **A client that has gone away is reported.** A failed write to it (a closed
  pipe) silently ended the relay of the server's output; it is now reported once on
  stderr.

**`mcp-trace-capture`, both modes**

- **No recorded value the message did not carry.** An integer past 64 bits (an id
  of `12345678901234567890123`) was recorded as the nearest double, then convicted
  as a non-integer id (`BASE-043`), and a member name repeated in one object kept
  only its last value. No parsed payload can be faithful to such a message, so it is
  treated as non-JSON — recorded as the line over stdio, left out over HTTP — and
  counted in the summary. A spelling (`1E2` for `100`) is not a change of value and
  is recorded as before.
- **`{session}` numbers continue after the highest one present**, so files sort in
  session order (the lowest free number filled a deleted trace's gap), and a stray
  file numbered past the search bound is ignored (a hand-named `s-9999999.jsonl`
  made every later session fail with "no free trace number").
- **A trace with no exchange in it is not offered for validation.** For a server
  that exited before any message (`stdio -- true`, `sh -c 'exit 7'`) the summary
  said "recorded 2 event(s) … validate with …", and the validator refused the trace;
  it now says the server exited, with its status, before any message was exchanged.
  The suggested `mcp-trace-validator validate` command quotes a path with spaces or
  shell metacharacters.
- **`mcp-trace-capture`'s README states what it did not**: how the default `Host`
  rewrite defeats a server's DNS-rebinding check and when `--preserve-host` keeps it
  effective; what works on Windows (no signals or process groups: Ctrl-C only, no
  grace period, a launcher's children are not ended); that a non-SSE response is
  held until complete; that every `2026-07-28` session through one proxy lands in
  one trace; and the exit codes it left out (`stdio` 1 when waiting for the server
  fails, `http` 2 when serving fails).

**The everything server and the reference host**

- **The everything server names itself on every `2026-07-28` result** (`BASE-037`):
  `io.modelcontextprotocol/serverInfo` is in the `_meta` of every result, not only
  `server/discover` and `subscriptions/listen`, from one seam each handler returns
  through, with the value `server/discover` reports. `2025-11-25` is unchanged.
- **The everything server refuses `logging/setLevel` at `2026-07-28`** with
  `-32601`. That revision removed the method; rmcp still dispatches it, and the
  server answered `{}`, without the `resultType` that revision requires. No
  recording sends it.
- **The everything server's tap writes events in the order it observes them.** It
  sequenced a request after the service answered, so overlapping requests on a
  session were
  written in answer order and a notification could precede the request that caused
  it; a request naming no session now reserves its place in the `stateless` trace
  until its response says whether it opened one. A POST's request event and message
  were queued separately, so a concurrent GET's event could land between them and
  the validator (which pairs a message with the HTTP request before it) read the
  message as riding the GET (`TRAN-049`), failing an official-suite session's
  agreement check in CI. A request's event and message, a JSON response's status
  and body, and a teardown's status and close are now adjacent lines.
- **The tap's file names are safe.** `--tap-dir` wrote `NNN-<Mcp-Session-Id>.jsonl`
  with the header as sent, so an id carrying `/` named a path outside the file and
  one carrying `:` an NTFS alternate data stream on Windows. The id is reduced to
  letters, digits, `-`, `_` and `.`, at most 64 characters; the ordinal before it
  keeps every name unique. A request naming an `Mcp-Session-Id` the server never
  assigned (answered 404) no longer opens a file named after it; every such exchange
  goes to the run's one `unassigned` trace.
- **The reference host answers a form with content its schema admits** (`ELIC-095`).
  `AcceptWithDefaults` fills each SEP-1034 default, then gives each required
  property still missing a deterministic value of its type and format (`"scripted"`
  padded or cut to the length bounds, `user@example.com` for `email`, `0` moved into
  range, `false`, the first enum value or the first `minItems` values); a form whose
  required properties cannot be satisfied is declined. The new public
  `mcp_reference_host::script::accepted_content` states the rule.
- **`mcp-reference-host` names `2025-11-25` in its `initialize` request.** rmcp
  3.5.0 made `ProtocolVersion::LATEST` `2026-07-28`, a revision with no
  `initialize`, and the host took its handshake version from it, failing the
  official suite's client `initialize` scenario.
- **`mcp-reference-host --sweep` drives only declared capabilities.** It sent
  `completion/complete`, `resources/*` and `prompts/*` regardless, so recording a
  server without completions failed `LIFE-009` against the host; a skipped group is
  reported as skipped.
- **`reference-host-2026-07-28-{stdio,http}` and `probe-2026-07-28-http` are
  re-recorded** with the `BASE-037` and `ELIC-095` fixes: the reference-host
  captures pass with no warning, the probe baseline's `BASE-037` entry is retired,
  and the GitHub Action CI job again requires both recorded legs to judge with no
  finding at all.
- **`official-suite-2026-07-28-{scenarios,stateless}` are re-recorded** (2026-10-13,
  rmcp 3.5.1). The stateless leg passes with no warning (71 pass; was 70 and a
  `BASE-037` warning). The legacy leg passes with one warning, `BASE-037` (70 pass;
  was 69 with `CACH-001` failing): rmcp 3.5.1 fills missing cache hints for a
  `2026-07-28` peer, so the legacy server's results now carry them, and the official
  runner scores it `42 passing / 0 failing` (was `38 / 4`). The `cacheable-without-ttl`
  agreement with mcpsnoop goes with it (mcpsnoop: 75 agree, 34 both clean; were 76
  and 33).
- **`interop/ts-client.mjs` waits for its standalone GET to be answered** before its
  next request; interleaving them left `TRAN-040` unattributable, *not observed* on
  some runs.

**Gates and tests**

- **The register-currency and deferral gates accepted dates no calendar has**: a
  day of 1–31 whatever the month, so a `Verified` or review-by date of `2026-02-30`
  passed (found by `falsify-gates`), and a sign read as a digit (`2026-+8-15`). Both
  now require digits and a day the month has, leap years included.
- **`the_client_url_redirects_and_404s_are_spelled_out` failed whenever the test's
  process id contained `404`**, by asserting no stderr line held those digits while
  the startup line's trace path carries the process id; it now asserts the absence
  of the 404 remark itself. Only the coverage job, then informational, saw it fail.

### Added
- **The GitHub Action checks a server.** New inputs `check` (a stdio server's command
  line) and `check-url` (an HTTP endpoint) run `mcp-conformance check` and judge the
  session for the server; `check-options` passes more of its flags. `party` and
  `baseline` are new inputs for every mode. A server that cannot be started or reached
  is exit code `2`, with the SARIF and JUnit reports still written. The action is now
  named `MCP Conformance` (was `MCP trace conformance`); `check` with `version` needs
  `0.7.0` or later, the first release whose archives carry `mcp-conformance`.

- **`mcp-conformance check`** (ADR-0024). Exercises a server as a conforming client
  would, through the recorder, and judges the recording with `validate`'s own code,
  viewed for the server. A stdio server's command goes after `--`; `--url` names a
  Streamable HTTP endpoint and `--header` adds a header (its value is not recorded).
  It asks `server/discover` and falls back to `initialize` (`--spec-version` names one
  revision); lists what the server declares; reads listed resources; gets prompts that
  need no arguments; calls tools annotated `readOnlyHint: true`, or those named with
  `--call`, or all with `--call-all`. Arguments are built from each tool's
  `inputSchema` and validated against it before sending; a tool they cannot be built
  for is skipped with the reason. Bounds: `--max-requests` 100, `--max-tool-calls` 25,
  `--max-reads` 25, `--max-pages` 20, `--timeout` 30 s, `--max-time` 300 s,
  `--max-response-bytes` 2 MiB. The run's account goes to stderr and, with
  `--summary`, to a JSON file; the trace is kept (`-o`). Exit codes are `validate`'s,
  plus `2` when no session could be held and `130` when interrupted. Held in CI by
  `cargo xtask exerciser`: four sessions against the everything server, each judged
  clean for the server and, under `validate --strict` with no party view, for the
  exerciser itself.
- **`mcp-conformance validate`, `requirements` and `completions`**: the validator's
  subcommands under the one binary, from the same definitions, so the flags cannot
  drift. `mcp-conformance --version` adds the revisions the build judges, as
  `mcp-trace-validator --version` does (`-V` is unchanged).
- **`validate --baseline FILE`, `--write-baseline FILE`, `--allow-stale-baseline`**
  (ADR-0025). A baseline lists accepted findings by their SARIF fingerprint, each with
  a required reason and an optional `expires` day. Accepted findings stay in every
  format, marked and counted apart; only the others decide the verdict and the exit
  status. An entry that matches nothing is stale and fails the run; an expired entry
  accepts nothing. `check` takes the same flags. New public items:
  `mcp_trace_validator::baseline`, `mcp_trace_validator::fingerprint`, and
  `baseline` members on `Report` and `Finding` (both `#[non_exhaustive]`).
- **`validate --area` and `--level`**: display filters for the human report. They
  change no verdict, total or exit status, say how many findings they hide, and are
  refused with a machine format.
- **`mcp_trace_validator::cli`** (feature `cli`): the command line as a library
  module, for this workspace's binaries. Not a stable Rust interface (STABILITY.md).
- **`mcp-conformance test` notes missing fixtures.** When the suite fails scenarios
  against a server that does not list the tools, prompts and resources the suite asks
  for by name, the report says which names were asked for and not listed
  (`suite.fixtures` in JSON), instead of leaving eighteen failures unexplained.
- **`mcp-conformance watch http` takes `--preserve-host` and `--no-preserve-host`**,
  as `mcp-trace-capture http` does.

**Judging**

- **Every message is checked against its revision's JSON Schema**, reported as
  `wire_schema` beside the rows
  ([ADR-0020](docs/plan/decisions/0020-wire-schema-validation.md)). The schema is
  "the source of truth for all protocol messages and structures", but most of what
  it constrains (required members, types, enumerations, content-block shapes) has no
  RFC 2119 sentence to quote, so a resource without a `uri` or a log at level
  `chatty` passed every check. Each message is held to the definition the official
  suite's `wire-schema-valid` check picks (by `method`, error `code`, or the method
  of the request a result answers) in the specification's `schema.json`, vendored in
  `mcp-conformance-core` at a pinned commit. Two contradictions of `schema.ts` are
  corrected on load, each recorded with its deciding declaration:
  `ElicitResult.content` and `JSONValue` admit non-integer numbers (and `JSONValue`
  `null`). Every conforming corpus trace and capture passes; the suite's
  `2026-07-28` capture of the legacy server failed on the four results `CACH-001`
  flagged, until its re-recording on rmcp 3.5.1 (see Fixed). Three
  hand-written violation traces with an incidental schema defect were made
  single-issue (`base-060`, `log-010`, `subs-006`); `log-010` rightly keeps one
  finding, its client's `logLevel: "verbose"`, outside the schema's enumeration.
- **Five clauses that waited on a JSON Schema engine are judged**, as ADR-0020's
  engine removed the reason for their exclusion. `base.schemas-valid-for-dialect`
  holds every schema a session carries (a tool's `inputSchema` and `outputSchema`,
  an elicitation's `requestedSchema`) to its declared dialect's metaschema
  (`BASE-017`, `BASE-073`), leaving a dialect the engine does not know unjudged.
  `transport.x-mcp-header-statically-reachable` walks a tool's `inputSchema` by
  keyword, never mistaking data under `default`, `const`, `enum` or `examples` for
  a schema, and fails every `x-mcp-header` annotation no chain of `properties` keys
  reaches — under `items`, a composition or conditional keyword, or a `$defs` entry
  reached by `$ref` (`TOOL-045`, `TRAN-137`, `TRAN-082`). Each has a violating
  corpus trace per revision it binds.
- **Seven disputed exclusions are judged** (review finding M1): `TRAN-020` (a
  version the server declined at `initialize`, sent again in
  `MCP-Protocol-Version`, must draw `400`); `TRAN-083`/`TRAN-084` with
  `TOOL-046`/`TOOL-035` (a Streamable HTTP client must not call a tool whose
  `x-mcp-header` annotations it had to reject); and `BASE-033`, `BASE-037` and
  `DISC-003` (`clientInfo` on requests, `serverInfo` on results, as warnings). rmcp
  names the server on two result kinds only, so the Rust SDK capture and the
  official-suite pair's legacy leg (the everything server serving `2025-11-25`, held
  to `2026-07-28` on purpose) warn on `BASE-037`; the Go and Python SDK servers pass
  it, and the everything server at `2026-07-28` does since it names itself on every
  result (see Fixed).
- **Every finding says which party it is held against**, and `validate --party
  client|server` views a report for one. `mcp-conformance test` drives a server with the
  suite's client, which breaks clauses of its own (calling `logging/setLevel` on a server
  that declared no `logging`, closing a session it never sent `notifications/initialized`
  on); those findings are real and are not the server author's to fix. Each row names the
  actor the registry binds (`actor`) and each finding the party it is held against
  (`party`): the clause's actor when it names one, else the sender of the message at the
  finding's `seq`. Under `--party` only that party's findings, and those held against
  nobody (which the verdict line says it counted), reach the verdict and exit status; the
  rows and totals stay the trace's facts. The default verdict and exit status are
  unchanged. Human output prefixes a finding with `[client]` or `[server]`; JUnit and
  SARIF carry the party as a property and HTML as a pill. `mcp-conformance test` does not
  use the view yet.
- **A report says which requests the trace ended without answering**
  (`unanswered_requests`: the count, up to ten with method, id, `seq` and sender, and how
  the trace ended: `transport-close`, `transport-abort` or stopped), in human, JSON, JUnit,
  SARIF and HTML output. It is a note, not a finding: the verdict is unchanged. A request
  answered later or out of order, answered over SSE, cancelled by its sender after it was
  sent, or refused by the HTTP layer before the protocol saw it (`401`, `403`) is not
  listed; a request a server met with `202` and nothing else is.

**The registry**

- **The census covers every RFC 2119 keyword family.** `cargo xtask spec-drift`
  counts MUST-family (now with `REQUIRED`), SHOULD-family (`SHOULD`, `SHOULD NOT`,
  `RECOMMENDED`, `NOT RECOMMENDED`) and MAY-family keywords per in-scope page, table
  rows included, committed as `must_census`, `should_census` and `may_census`, and
  fails unless every MUST- and SHOULD-family keyword sits inside the quote of an
  entry citing its page; MAY-family keywords are counted only.
- **15 requirements for the 16 keywords the census found unentered**: at
  `2025-11-25` `BASE-085`–`BASE-087`, `LIFE-019`, `LIFE-020`, `TRAN-138`–`TRAN-140`,
  `TOOL-047`–`TOOL-049`; at `2026-07-28` `BASE-088`, `TRAN-141`, `TRAN-142`,
  `VERS-009`. Three are judged: `BASE-086`/`BASE-088` ("Implementors are RECOMMENDED
  to use JSON Schema 2020-12") by the new SHOULD check `base.schemas-use-2020-12`,
  and `TRAN-141` ("These headers are REQUIRED for compliance") by
  `transport.request-metadata-headers`. The registries grew to 153 and 314 entries
  (before the client-feature and authorization pages below). No conforming corpus
  trace's verdict changes; the TypeScript SDK's conformance server now reads
  *pass-with-warnings* at `2025-11-25`, as two of its tools declare draft-07 input
  schemas.
- **The client-feature pages** (`client/elicitation`, `client/sampling`,
  `client/roots`), excluded wholesale, **are entered at both revisions**: every
  MUST- and SHOULD-family keyword, 83 entries at `2025-11-25` and 78 at
  `2026-07-28` (areas `ELIC`, `SAMP`, `ROOT`). 45 are judged by 26 new checks, each
  with a passing and a violating corpus trace — undeclared elicitation modes, each
  mode's required parameters, an RFC 3986-valid `url`, tool-enabled sampling
  without `sampling.tools`, the deprecated `includeContext` values,
  tool-use/tool-result balance, `toolChoice` honoured, `file://` roots, answering a
  feature never declared, accepted form content against its schema, and at
  `2025-11-25` the `elicitationId` and `-32042` bookkeeping and the client error
  codes; the rest carry exclusions saying why a recording cannot show them. No
  verdict changed: the Go SDK at `2026-07-28` fails `ELIC-059` on the elicitation
  `BASE-034` already reports. The reference host warned `ELIC-095` (accepting a
  form with empty content where the schema requires fields) until fixed (see
  Fixed).
- **The authorization pages are entered at both revisions** (review item 2.8,
  [ADR-0022](docs/plan/decisions/0022-judge-the-challenge-not-the-flow.md)): every
  MUST- and SHOULD-family keyword, 85 entries at `2025-11-25` and 109 at
  `2026-07-28` (area `AUTH`). 12 are judged by 7 checks that read a protected
  server's `WWW-Authenticate` challenge: `scope` on a 401; the status for each
  declared error; the 401 for `invalid_token`; the `insufficient_scope` response's
  403, `scope` and `resource_metadata`; and, at `2026-07-28`, no `offline_access`
  and no scope added on a retried request's second challenge. The OAuth flow, the
  authorization server, credential headers, query-string tokens and Protected
  Resource Metadata are excluded, each with the reason a recording cannot show it.
  Every `AUTH` trace in the corpus is authored: no committed capture is of a
  protected server. No committed verdict changed. `mcp-trace-capture` and the
  everything server's tap now record `WWW-Authenticate` (`RECORDED_HEADERS` grows
  from 10 to 11 entries).
- **`2026-07-28` rows for three pages that were in neither page list** —
  `basic/patterns/cancellation` (`CANC-001`–`CANC-017`), `basic/patterns/progress`
  (`PROG-001`–`PROG-008`) and `basic/patterns/index` (`BASE-084`, "Servers MUST NOT
  initiate JSON-RPC requests"), entering every MUST, SHOULD and their negations
  there with a check or a documented exclusion — **and for the `x-mcp-header`
  behaviour table** on `basic/transports/streamable-http` (`TRAN-130`–`TRAN-136`),
  plus the caching page's "Caches MUST NOT be shared across authorization contexts"
  (`CACH-019`, excluded: a cache hit sends nothing). **Ten checks** judge them:
  `cancellation.server-cancels-only-subscriptions`; `progress.token-type`,
  `progress.token-unique-in-flight`, `progress.value-increases` and
  `progress.no-progress-after-completion`; and
  `transport.x-mcp-header-{null,absent}-omitted`,
  `transport.{null,absent}-param-header-not-expected` and
  `transport.missing-param-header-rejected`, each with unit tests and a passing and
  a violating trace in `corpus/draft/`.
- **The spec page set is a gate.** `cargo xtask spec-drift` reads the site's
  navigation and fails when a published page is in neither `in_scope` nor
  `out_of_scope` of its revision's `sources.json`, or a listed page is not
  published; `cargo xtask gates` (new task `page-set`) checks offline that no page
  is in both lists, every exclusion has a reason, and every in-scope page names its
  source file and has a census entry.
- **Tracking the unreleased draft.** `cargo xtask spec-drift --draft` reports,
  informationally, what the specification's unreleased draft has changed since
  `2026-07-28`: page set and census against a committed tracking skeleton, keywords
  no released quote covers, and whether each `2026-07-28` quote is still on its
  draft page (present, changed, removed, page removed). The weekly `draft-drift`
  job runs it, with the report in the job summary. **`registry/draft/`** holds the
  skeleton and a post-release record — data only: not embedded, not a `--revision`
  value, excluded from the published crate. Its first record is `TRAN-081`'s
  rewording ("for JavaScript" → "for integers represented using IEEE754
  double-precision floating point numbers"); the bound and the verdict are
  unchanged.

- **The tasks and skills extensions are judged beside `2026-07-28`, and never scored**
  (review item 2.6, [ADR-0023](docs/plan/decisions/0023-extensions-are-reported-never-scored.md)).
  Every MUST- and SHOULD-family keyword of `io.modelcontextprotocol/tasks` (ext-tasks,
  its `2026-07-28` text) and `io.modelcontextprotocol/skills` (ext-skills, stable) is
  entered: 49 `TASK` entries (25 judged by 18 checks) and 99 `SKILL` entries (34 judged
  by 31 checks), each check with a violating corpus trace, plus three conforming
  sessions. They sit in `registry/2026-07-28/extensions/` and the registry keeps them
  apart (`Registry::extension_requirements`), so core totals, coverage and ledgers
  never count them. A report gains an `extensions` block, one entry per extension the
  session exercised (by the protocol's own negotiation; there is no flag), with its own
  totals and verdict that the report's verdict and exit status never read, `--strict`
  or not — as the official suite lists its tasks scenarios under
  `not_scored: extension`. Tasks at `2025-11-25` stays out of scope (experimental
  there; SEP-1730 and the suite score none of it), and MCP Apps is deferred
  (`mcp-apps-extension`). `spec-drift` holds the extension pages and both censuses.
- **The `2025-11-25` ping, progress and cancellation pages are entered** (`basic/utilities/ping`,
  `progress`, `cancellation`), which the registry had left out as an "unclaimed surface".
  Entered by the census method: 27 entries (`PING-001`–`007`, `PROG-009`–`019`,
  `CANC-018`–`026`), 13 judged by 11 new checks and 14 carrying a documented exclusion
  (for reasons such as a rate over time, a timeout, a configuration surface, logging, or
  the absence of a reaction, which no message in a trace shows), so the revision has 348 entries, 102 judged by 96 checks and
  246 excluded. No `2026-07-28` ID is reused: an unchanged sentence at a new revision gets a
  new entry, as `BASE-043` does. The clauses bind both parties here (either issues requests),
  where the `2026-07-28` pages bind one. The task-related clauses (`PROG-014`–`016`,
  `CANC-020`) are judged although the tasks page is out of scope at this revision, because a
  recording carries every element they need; the checks abstain on any task whose creation
  the recording did not see. Fifteen corpus traces pin them: three good (`stdio-progress`,
  `stdio-task-progress`, `stdio-cancellation`) and twelve violations, each failing its named
  clause (the progress and task ones also fail the rows that share their check).
  `PING-001` first failed a ping the server refused with HTTP `400` for an unsupported
  `MCP-Protocol-Version` (`tran-018-declined-version-header-refused-400`), a refusal the
  transport requires; an error that rode an HTTP error status is now not a ping answer.


**Calibration and captures**

- **The cross-SDK matrix.** Each Tier 1 SDK's own conformance server (TypeScript
  1.32.0, Python 2.3.0, Go v1.8.0, rmcp 3.5.1) is recorded through
  `mcp-trace-capture` while an official SDK client drives it, judged at each
  revision it serves, and committed as corpus (`corpus/captured/`,
  `corpus/draft/captured/sdk-*`). `cargo xtask sdk-matrix` publishes the results as
  a book page; `sdk-matrix --check` (a new gate) holds the page, the pins and their
  guide; a weekly job re-records every session and fails if a result moves. At
  `2026-07-28` the Go SDK's server asks a client for `elicitation/create` it never
  declared (`BASE-034`, `MRTR-012`/`MRTR-013`) and omits `X-Accel-Buffering`
  (`TRAN-068`), published as found. When they landed, the SDK captures evidenced
  six more `2026-07-28` clauses: 125 of the 145 judgeable, up from 119. A book
  chapter, **"Recording an SDK's server"**, gives worked guides for the TypeScript
  and Python SDKs, its commands included from `interop/matrix.sh`, which the
  scheduled job runs.
- **The everything server serves the surface the suite does not name, behind a
  cursor.** Every listing (`tools/list`, `prompts/list`, `resources/list`,
  `resources/templates/list`) is paginated, its first page exactly the suite's
  catalogue; the second carries `test_resource_link` (a `resource_link` result with
  annotated text, tool annotations and icons), `test_parameter_headers` (three
  `x-mcp-header` designations), an audio prompt, and a resource and a template with
  titles, icons and annotations, and the server names itself with an icon. Cursors
  are stateless; one never issued gets `-32602` at both revisions.
  **`mcp-reference-host` follows `nextCursor`** in its tool loop and sweep, and
  `--probe` adds a call leaving out a designated argument's `Mcp-Param-*` header
  (`TRAN-136`). The `2026-07-28` captures evidenced `140 of the 154 judgeable clauses` when this surface landed (`127` before it; later registry rows have since raised both counts),
  adding `CACH-015`/`CACH-016`, `PROM-017`, `TOOL-034`, `TRAN-079`, `TRAN-081`,
  `TRAN-130`, `TRAN-134`, `TRAN-135` and `TRAN-136`; the ten that remained then
  are listed in `corpus/README.md` with their reasons.
- **A second calibration source: `mcpsnoop`.** `cargo xtask mcpsnoop` converts every
  corpus trace into `mcpsnoop`'s capture format and judges it with the pinned
  `mcpsnoop check` 0.26.1, the conversion held against `mcpsnoop`'s own recordings
  of the same sessions on every measurement. Over 208 traces, `mcpsnoop` flagged
  none this validator passed; 9 divergent traces are triaged in a book page
  (`book/src/mcpsnoop.md`), gated offline by `mcpsnoop --check` in `cargo xtask
  gates`, and re-measured by an informational scheduled job.
- **The official suite's schema check is reconciled with the validator's, message
  by message.** `cargo xtask conformance` and `cargo xtask draft-readiness` match
  the invalid messages the suite reports to the tapped sessions by sender and
  canonical JSON and compare each with the report's `wire_schema` member. A message
  flagged by one side only fails the run unless
  `conformance/wire-schema-divergences.json` explains it (triage class, upstream
  link, reason); an entry that explains nothing fails it too. The pinned suite
  `0.1.16` predates the check, so any validator schema finding there is a
  divergence from its green run. On `0.2.0-alpha.12`, 28 server scenarios, the
  client leg and both draft-readiness legs agree with no divergences, but neither
  side flagged a message: so far only unit tests, not a real disagreement, prove
  the comparison.

**`mcp-conformance`** (new crate `mcp-conformance-cli`, binary `mcp-conformance`;
not yet published to crates.io)

- **`mcp-conformance test`** runs the pinned official suite against a server
  (`--url`, or `--command` for a stdio server through a loopback bridge) or a
  client (`--client-command`) through `mcp-trace-capture`, and reports the suite's
  checks, the clause report of every recorded session
  (`--format human|json|junit|sarif`, `-o`) and whether the two agree against a
  divergence baseline. Exit 0, 1 or 2; a run whose recording is incomplete (a
  write to a trace failed, through the proxy or the stdio bridge alike) exits 2
  and names the traces. Needs Node.js 18+, installs nothing, and
  refuses any suite version other than the pin. `cargo xtask conformance` runs it
  against the everything server and the reference host and holds each report to
  its own results.
- **`mcp-conformance watch stdio|http`** records a session exactly as
  `mcp-trace-capture` does and judges it as it runs: each new fail or warn finding
  prints on stderr as the exchange showing it completes (clause ID, level, `seq`,
  detail, the quoted clause), with a running tally and the validator's report at
  the end. Judging runs off the forwarding path and never delays traffic.
  **`watch --otlp <url>`** exports one span per exchange over OTLP/HTTP JSON under
  the OpenTelemetry MCP semantic conventions (Development stability), each finding
  a `mcp_conformance.finding` span event, through a bounded queue: a collector that
  is down is counted and does not affect the session. No new dependencies.
- **`mcp-conformance serve`**, a local browser workbench over a library of
  recordings: search (`method:` `tool:` `resource:` `prompt:` `session:` `code:`
  `req:` `server:` `tag:` `verdict:`, free text), a session timeline and inspector
  in the HTML report's style with findings and events linked both ways, a
  two-session diff, a live view of a trace being written, SVG dashboards (verdicts
  over time, clause coverage, findings by area and server), and import, tags,
  retention, delete, export and redacted copies. It binds loopback, admits only the
  browser that opened its single-use link, checks `Host` and `Origin`, serves a
  strict Content Security Policy, renders trace content only as text, and sends
  nothing anywhere. **`mcp-conformance library`** (`stats`, `list`, `import`,
  `redact`, `prune`, `tag`, `delete`, `export`) does the same from the command
  line; `stats --format json` is exactly what the dashboards read. **Importers**
  (`mcp_conformance_cli::import`) read `mcpsnoop` captures and MCP Inspector
  protocol exports, each listing what its source does not record.
- **Distribution.** The release archives carry `mcp-conformance` beside the
  validator and the recorder. **npm and PyPI packages** (not yet published):
  `npx mcp-conformance` / `npm install -g mcp-conformance` and
  `pip install mcp-conformance` install the release's own `mcp-conformance`,
  `mcp-trace-validator` and `mcp-trace-capture` binaries — on npm a main package
  plus one `@mcp-conformance/<os>-<cpu>` optional dependency per target, with no
  install scripts; on PyPI one wheel per target, tagged from the binary's own
  headers. `cargo xtask packages` builds them from the release archives, checked
  against `SHA256SUMS-binaries`; CI installs and runs them on Linux, macOS and
  Windows; `release.yml` publishes them by trusted publishing once the owner has
  set up the registries (RELEASING.md).

**`mcp-trace-validator`**

- **Extension results in every format**: JSON `extensions[]` (also
  `RevisionSummary.extensions`), a human block headed "not scored", JUnit suites
  without failures, SARIF `note`s, an "Extensions — not scored" section in the HTML
  report, and the book page `reference/extensions-2026-07-28.md`. Rust API:
  `Requirement.extension`, `Requirement::url`, `Registry::extension_requirements`,
  `Report.extensions`, `ExtensionReport`.
- **`validate --format html`**, and `html::render` / `html::render_run`: one
  self-contained page per run — the verdict and counts per revision, each failing
  or warning clause with its quote, link and findings, the message timeline with
  request/response pairing, HTTP exchanges and every finding at its event (linked
  both ways), and the excluded / not-applicable / not-observed accounting with
  reasons. No script, font or image; a Content Security Policy admits only the
  inline stylesheet, by its SHA-256, and all trace text is escaped. Its layout is
  not a stable surface (STABILITY.md). **A screenshot suite** (`visual/`,
  Playwright 1.56.1) and its CI job compare a passing, a failing and a two-revision
  page at 1280 and 360 px, light and dark, with committed baselines, opened with no
  network request allowed.
- **`requirements LIFE-001 …`** prints a requirement in full — level, the party it
  binds, the clause verbatim with its link, its capability gate, and its checks or
  the reason it is excluded — and `--area`, `--level`, `--checked` and `--excluded`
  filter the listing, in human or JSON form.
- **`mcp-trace-validator completions <shell>`** prints a bash, zsh, fish,
  PowerShell or elvish completion script generated from the command-line
  definition (new optional dependency `clap_complete`, under `cli`).
- **`--version` names the protocol revisions the build judges** on a second line;
  the first line, and `-V`, are unchanged.
- **Library API.** `judge::judge_with(document, &Options)` judges a document by the
  CLI's rules under caller-chosen reader limits and revisions; `Judgment` gains the
  parsed `events` a `sarif::Artifact` needs, and `JudgeError` gains
  `UnknownRevision`. The crate-level example uses it, so copying it no longer
  judges a `2026-07-28` recording by `2025-11-25` rules. `report::Unjudged`,
  `junit::render_run` and `sarif::render_run` take the traces a run could not
  judge; `report::HumanOptions` with `Report::render_with` and
  `MultiReport::render_with` choose the clause filter, the finding limit and the
  wording; `Verdict` gains `Incomplete`. All additions; every enum and struct
  touched is `#[non_exhaustive]`. `mcp_trace_validator::timeline` (`shape`,
  `pair`, `preview`), `mcp_trace_validator::html::STYLESHEET` and
  `report::printable` are public.
- **Examples and an upgrade guide.** A runnable library example, `cargo run -p mcp-trace-validator --example
  judge_file -- <trace.jsonl>`, judges a trace, prints its findings, and exits 1
  unless the session passed (2 when the file cannot be read or judged). The
  validator README's example of the library API judging a trace is compiled and run
  as a doctest, so it cannot rot. The book gains "Upgrading": where each release states what it breaks, how
  to compare a recording's verdicts across two versions by requirement ID, and how
  to pin the version a CI gate runs. The root README carries CI, crates.io,
  docs.rs, MSRV and licence badges, the last three read from crates.io rather than
  restated.

**`mcp-trace-capture`, the GitHub Action and the servers**

- **The GitHub Action can record the sessions it judges.** `capture: stdio` runs
  `server` under `mcp-trace-capture` for the `client` command, which launches
  `$MCP_SERVER_COMMAND`; `capture: http` puts the recording proxy in front of
  `upstream` and gives the client `$MCP_PROXY_URL`, optionally starting and
  stopping `server`. Every recorded session is judged, with SARIF and JUnit as
  before; a failing client fails the step after its sessions are reported
  (`client-exit-code`). `traces` is now optional; existing inputs are unchanged.
- **`mcp-trace-capture http` names the client URL when it starts, and the statuses
  when it stops**: how many responses were not 2xx and, for 404s, whether the
  endpoint path is right — with an upstream path ending in `/mcp`, a client also
  asking for `/mcp` reaches `/mcp/mcp` and was answered 404 without a word.
- **`mcp-trace-capture` explains near-miss arguments, and `--help` lists the exit
  codes.**
  `--upstream localhost:3999` suggests `http://localhost:3999`; `--listen
  18081` and `--listen localhost:18081` show the `IP:PORT` form that works (they
  said only "invalid socket address syntax"); a `{…}` in `-o`'s file name that is
  not `{session}` (`{sesion}`) is warned about rather than silently naming one
  literal file.
- **`mcp-trace-capture` library:** `stdio::relay`, the stdio wrapper with caller-supplied client
  streams; `Signals::requested` with `StopRequests`; `run::stdio`/`run::http`,
  `output`, `run::values`, the `Observer` trait, `http::client` and a public
  `output::EXIT_INCOMPLETE`.
- **`--revision` on `mcp-everything-server` and `mcp-reference-host`** (an alias of
  `--protocol-version`, the validator's spelling), and **`--listen`** on the server
  (an alias of `--bind`, the capture proxy's). The HTTP server prints its endpoint
  URL after its readiness line.
- **The cross-SDK matrix has a TypeScript v2 row, and moves its pins to releases at least a
  week old** (the cooldown in `.github/dependabot.yml`; the one exception is stated in
  `interop/README.md`). `interop/` now records `@modelcontextprotocol/server` 2.3.1 (with
  `node` 2.1.1 and `express` 2.0.2; the conformance server taken unmodified from tag
  `v2.3.1`, hash-checked) at both `2025-11-25` and `2026-07-28`: it answers `server/discover`
  with `supportedVersions ["2026-07-28"]` and judges `pass` at both. The TypeScript v1 pin
  moves to 1.32.1 (with express 5.3.0 and zod 4.6.7, the set Dependabot #67 proposes) and the
  Rust pin to rmcp 3.7.0, the one release inside the cooldown, because the workspace builds
  against it (the 3.5.x it replaces is in the range of GHSA-4432-vg92-fqh6, fixed in 3.6.0).
  Python (2.3.0) and Go (v1.8.0) are already the latest. No existing row's golden changed:
  the corpus gains two captured sessions and their goldens, and `sdk-matrix --check` now holds
  the three v2 packages to `sdk-pins.env`. TypeScript 1.32.2 and `server` 2.4.0 (published
  2026-10-23) become eligible on 2026-10-30; 2.4.0's conformance server also declares the
  skills extension, which 2.3.1's does not.


**Releases, documentation and gates**

- **[STABILITY.md](STABILITY.md)**: what each release keeps stable (the Rust API,
  verdicts, requirement IDs, exit codes, CLI flags, the JSON, JUnit and SARIF
  reports, the trace format, the MSRV, Cargo features, and the little the HTML
  report and the workbench promise), what counts as breaking each, and how a
  breaking change is made.
- **A CycloneDX SBOM for every crate, attested.** Each release attaches
  `<crate>-<version>.cdx.json` beside the `.crate` (checksummed in
  `SHA256SUMS-sbom`) with a signed attestation binding the two; RELEASING.md's
  "Verifying a release" gives the `gh attestation verify` commands.
- **Release binaries embed their dependency list** (built with `cargo auditable`),
  so `cargo audit bin` checks a downloaded `mcp-trace-validator` or
  `mcp-trace-capture` (or `mcp-conformance`, built the same way) against RustSec
  without its lockfile.
- **A container image**, `ghcr.io/tomtom215/mcp-conformance:<version>`, carrying
  `mcp-trace-validator` and `mcp-trace-capture`, built from the locked workspace
  with the pinned toolchain and `cargo auditable` on distroless (non-root, no
  shell), linux/amd64. `release.yml` publishes it on release tags with build
  provenance for its digest
  (`gh attestation verify oci://ghcr.io/tomtom215/mcp-conformance:<version>
  -R tomtom215/mcp-conformance`); CI builds and runs it on every push.
  **`cargo xtask toolchain-pin` also checks the `Dockerfile`** builds on the
  pinned toolchain's `rust` image.
- **Versioned documentation.** <https://mcp-conformance.com> documents the newest
  release at its root, every release's book at `/vX.Y.Z/` and `main`'s at `/dev/`,
  with a version selector; a page for anything but the newest release says so, and
  a release's links into the repository open that release's files, not `main`'s.
  Built by `cargo xtask book-site`. **A requirement reference in the book** gives
  every clause of each revision under its ID, with its level, the party it binds,
  the verbatim quote, a link to the published text, and the checks that judge it or
  the reason none can.
- **Every offline gate is shown able to fail, in CI.** `cargo xtask falsify-gates`
  runs each gate `cargo xtask gates` runs, and the golden corpus, on the clean
  tree, makes one edit of the kind it exists to catch, and requires it to go red
  naming that edit; it restores each file and fails unless the tree is clean at the
  end. A gate added without a falsifier fails a unit test. The `doc` job runs it
  after the gates.
- **Coverage is gated.** The coverage job fails below 95% of lines (96.40% measured
  on 2026-10-13, all features) and is no longer informational; as informational it
  had hidden a failing test (see Fixed).

### Changed

- **Every file states its licence** ([REUSE 3.3](https://reuse.software/spec-3.3/)).
  The files that can carry a comment already carried the two-line SPDX header; the
  1,027 that cannot (JSON, recorded traces, images, lock files, fuzz seeds, golden
  pages) are named in `REUSE.toml`, which also records the vendored specification
  schemas as the specification's work under its own licence. `LICENSES/` holds the
  licence texts, `cargo xtask spdx` fails for a tracked file with neither a header nor
  an entry, and `reuse lint` 6.3.0 reports the tree compliant.

- **Tests leave nothing behind in the temporary directory.** The workbench's
  fixture libraries are removed when their test ends (a guard that deletes on
  drop); a full workspace test run left about 36 MB there, and now leaves about
  2 MB of fixed-name directories each run reuses. A mutation run executes the
  suite once per mutant, so the leftovers had filled CI runners' disks. Each
  mutation shard also frees unused toolchains first and runs under a 6 GiB
  data-segment cap, so a mutant that loops while allocating fails its own test.
- **The PR mutation gate runs in sixteen shards**, as the scheduled sweep now does
  (below): `--shard k/16` over the same `--no-shuffle --in-diff` list, with a final
  `Mutants (PR diff)` job that passes only when every shard did, so the gate keeps
  its name. This release's diff holds 3,485 mutants at about 33 s each; one job, or
  eight shards of 436, could not finish it inside GitHub's job limits.
- **Deprecation allows are narrowed to what uses them.** `mcp-everything-server`
  and `mcp-reference-host` allow rmcp's SEP-2577 deprecations (Roots, Sampling,
  Logging, which `2025-11-25` still requires) only on the items and statements that
  use them, not module-wide.
- **`2026-07-28` extensions: the skills page's new clause** that a `resources/directory/read`
  result carries `ttlMs` and `cacheScope` enters as `SKILL-100`, judged by
  `skills.directory-cacheable` on `complete` results no retry produced (an error answer or
  another result shape is no subject; `cacheScope` must be `public` or `private`); `SKILL-001`
  quotes the page's reworded `_meta` sentence and stays excluded as `BASE-030`'s restatement.
  The weekly `spec-drift` run had gone red on the page's edit of 2026-10-15.
- **The scheduled full mutation sweep runs in sixteen shards, not eight.** On
  2026-10-19 five of the eight ran into the job's 180-minute timeout and were
  cancelled, and the three that finished took 125, 175 and 175 minutes; at about 14
  seconds a mutant, the tree had outgrown eight.
- **`mcp-trace-capture http` passes the client's `Host` to an upstream on this
  machine** (`localhost`, `127.0.0.0/8`, `::1`) by default, so the server's own
  `Host`-based DNS-rebinding check judges what the client sent. `0.6.0` sent the
  server's own name for every upstream, which made that check pass for every request
  the proxy forwarded, a browser's under a rebound name included. A remote upstream
  still gets its own name; `--no-preserve-host` restores the rewrite for a local server
  that routes on its name, and the startup lines say which `Host` is sent.
  `mcp-conformance watch http` gets the same default, without the new flag yet. A local
  server that accepts only its own `host:port` now answers `403` through the proxy
  until it is run with `--no-preserve-host`.
- **Trace files are owner-only and never written through a link.** Every trace is
  created with mode `0600` on Unix (`--force` over an existing regular file narrows it
  too); a symbolic link at `-o` is refused with or without `--force` (it used to
  truncate its target); a `{session}` file is written through the handle that created
  it and never reopened by path, so a link planted after creation no longer redirects
  later events.
- **Recording uses less memory for object-heavy messages**: the faithfulness scan runs
  before the parse. Peak resident memory for one 16 MiB message of small objects, debug
  builds, three runs each (`crates/mcp-trace-capture/tools/measure-memory.py`): through
  the proxy 302 MiB before, 215 after; through the stdio wrapper 531 before, 420 after.
  A message of one long string or of one-digit numbers is unchanged (73 and 298 MiB through
  the proxy). The README states the cost by message shape and the method, and drops the
  `0.6.0` sentence "about twice its size again", which was wrong by a factor of up to 26.
- **`watch --otlp` exports less of a session.** `mcp.resource.uri` is the URI up to
  its path (userinfo, query and fragment removed: a presigned URI keeps its credential
  there); the `ERROR` status is described by the JSON-RPC code and a fixed name, never
  the server's own message; a finding's `mcp_conformance.detail` is cut at 512
  characters, marked. The README lists exactly what a span carries.
- **The workbench's API and export are bounded.** `/api/…` answers only a request whose
  `Sec-Fetch-Site` is absent, `same-origin` or `none`: a page on another port of
  `127.0.0.1` is `same-site`, is sent the cookie, and could otherwise drive the API
  with an `<img>`. An export names each recording once and holds at most 100 recordings
  and 192 MiB (one 21 KB recording named 2,000 times was a 261 MB in-memory response);
  `library export` shares both limits. The parsed events of the four recordings viewed
  last are kept, so fifty views of one parse it once (72 ms to 1.2 ms).
- **Redaction removes `Mcp-Session-Id` by default**, with `Authorization`, `Cookie`,
  `Set-Cookie` and `Proxy-Authorization`, in the page's dialog, the API and
  `library redact`; the command now prints each rule applied and says that payload
  values (arguments, results, `_meta`) stay unless `--pointer`, `--meta` or `--string`
  names them. The `serve` banner says that browsers scope the cookie to the host, not
  the port, so another local server the browser visits is sent it.
- **Each crate's crates.io page links its docs.rs documentation**
  (`documentation` in every manifest).
- **Table-row quotes have a documented form.** `SourceRef::quote` states how a
  clause that only reads as one with its table row is quoted: the row from its
  first cell to the clause's cell, cells joined with ` | `.
- **The validator's note about a trace holding several sessions names the fix**:
  `{session}` in `mcp-trace-capture`'s `-o`, which writes a numbered trace per
  session, before the old advice to record one client per run.

### Dependencies

- Rust toolchain pin 1.99.1 → 1.100.0. rmcp 3.7.0 → 3.10.0 (3.9.0 fixed
  RUSTSEC-2026-0462; the floor is now 3.10.0, and `rmcp-macros` is held to the same
  minor), rustix 1.1.6 (RUSTSEC-2026-0486), jsonschema 0.61.2 (the range admits 0.60.1
  to 0.61.x). Every other lockfile entry moved to its newest release that had been
  public for seven days on 2026-11-21; newer ones wait out the cooldown (rmcp 3.11.0,
  jsonschema 0.62.0 and clap 4.6.9 among them).
  RUSTSEC-2026-0543 (chrono unmaintained, informational) is ignored by id with the
  reason in `deny.toml` and a dated row in the deferral ledger: chrono is here only
  through rmcp. The vendored `2026-07-28` schema is upstream `main` at `8a18b4b`.
  `mcp-conformance-cli` gains `base64` and `jsonschema` (both already in the tree).

- Interop matrix pins: TypeScript SDK 1.32.2, `@modelcontextprotocol/server` 2.4.0
  with `node` 2.1.2, rmcp 3.10.0 (the Rust leg was at 3.7.0). Re-recorded: every
  cell judged as before except TypeScript v2 at `2026-07-28` (core pass 72 → 73).

- `mcpsnoop` calibration pin 0.26.1 → 0.28.0, re-measured over 358 traces. 0.28.0
  no longer shows the five defects the page triaged against 0.26.1, and adds rules
  this map now reads (an id-less error, an unfounded or wrongly-statused `-32020`,
  `outputSchema`). Divergent traces 13 → 7; agreeing 79 → 86.

- `@playwright/test` 1.63.0 → 1.64.1 (the visual suite; Dependabot #66). Eight report
  baselines re-taken from the CI runner: 6 or 12 pixels each, on the link-arrow glyph.

- `clap_complete` floor 4.5 → 4.6.3: 4.6.0 and older panic generating completions
  for `mcp-conformance` (found by CI's minimal-versions job).

- **rmcp 3.7.0** (from 3.4.1) for `mcp-everything-server` and
  `mcp-reference-host`, with `rmcp-macros` moved in lockstep. The official suite's
  `2026-07-28` scenarios pass 42 of 42 against the server serving `2025-11-25`
  too (since 3.5.1, which adds the cache hints `2026-07-28` peers need). 3.6.0 fixes
  GHSA-4432-vg92-fqh6, an unbounded cache of request-supplied tool names in the
  streamable-HTTP server (3.5.1 had it; its advisory lists `>= 3.0.0, < 3.6.0`).
  RustSec does not list it, so `cargo audit` could not have said so. The development toolchain pin is Rust
  1.99.1; the MSRV stays 1.88.
- **jsonschema 0.60.1** (from 0.58.6), the engine behind the wire-schema check. Every
  committed golden report is byte-identical under it, and its verdicts on the official
  suite's traffic still agree with the runner's (zero messages flagged on either side).
- **Advisory fixes in the dependency tree.** `rustls` 0.23.46 (RUSTSEC-2026-0346
  to -0349), `rustls-webpki` 0.103.16 (RUSTSEC-2026-0382: certificate paths through
  distrusted intermediates, which the recorder's `https://` upstream check relies
  on) and `tokio` 1.54.1 (RUSTSEC-2026-0386, `AsyncFd`, which this workspace does
  not call). `mcp-trace-capture`'s `rustls` floor is now 0.23.46.
- **Lockfile refresh within the declared ranges:** `schemars` 1.2.3, `syn` 3.0.9,
  and twenty more packages (among them `cc`, `libc`, `smallvec`,
  `rustls-native-certs` and the `icu_*` family).

## [0.6.0] - 2026-10-06

*Erratum (2026-10-13): this heading read 2026-10-04, the day the release commit
was prepared. The `v0.6.0` tag was pushed on 2026-10-05, and the GitHub release and
the crates.io versions were published on 2026-10-06, the date given now.*

**This is a minor release with breaking behaviour changes and one Rust API
break, in `mcp-reference-host`'s run types**, which pre-1.0 SemVer permits and
this project states explicitly. `mcp-trace-capture` is new. Besides that API
change, what can break a caller is what the tools output and decide:

| Surface | Change | Migration |
|---------|--------|-----------|
| `validate` CLI | Judges the revision the trace declares (else the newest), not always `2025-11-25` | `--revision 2025-11-25` restores the old judgment |
| JSON report | Gains `verdict`; failing and warning rows gain `source`, multi-revision rows `sources` | A consumer that rejects unknown members: accept them, or validate against the published `report.schema.json` |
| `JUnit` report | A failure's body and a warning's `system-out` end with the clause (`spec:`) and its link (`see:`) | Read the finding from the `message` attribute, which is unchanged |
| `reader::Limits::default()` | Lines up to 65 MiB (was 1 MiB), up to 1,000,000 events (was 100,000) | `Limits::new(100_000, 1024 * 1024)` for the old caps |
| Registry data | 31 `source.section` anchors corrected to the ones the spec site publishes (e.g. `basic/index#meta` → `basic/index#_meta`) | Key on the requirement ID, which did not change |
| `context::draft` | Deprecated alias of `context::stateless` | Use `context::stateless`; the alias goes in the next minor |
| `validate` human output | Lists failing, warning and unsupported clauses only (the totals still count every clause) | `--all` lists every clause, as before |
| `JUnit` report | Suites and test cases name the trace (suite name, `classname` prefix, `file`); under `--strict` warnings are `<failure>`s | Match suites by revision inside the name, or pass the trace on stdin for the old names |
| SARIF | `partialFingerprints` key is `mcpConformanceFinding/v2`, free of `seq`; under `--strict` warnings are level `error` | Alerts keyed on the v1 fingerprint are reopened once |
| `CACH-001` (2026-07-28) | Requires `cacheScope` as well as `ttlMs` on cacheable results | Send both hints, as the schema's `CacheableResult` requires |
| `PAGE-010`, `PAGE-011` (2026-07-28) | Excluded: a cursor no result in the session issued no longer shows the cursor was made up or invalid | None; gate on them only at `2025-11-25` (`PAGE-002`, `PAGE-003`) |
| `BASE-055` (2026-07-28) | Split: allocating a reserved code stays `BASE-055` (now excluded); using a legacy code is `BASE-083`, a SHOULD NOT that warns | Gate on `BASE-083` where `BASE-055` was |
| `mcp-reference-host` | `cli` is a default feature, so `cargo install mcp-reference-host` installs the binary | Library users: `default-features = false` |
| `mcp-reference-host` library | `RunPlan::turn_limit` is `Option<u32>`; `PlannedCall`, `CallOutcome`, `RunReport` gain fields | `turn_limit: Some(n)`, `fails_by_design: false` for the old behaviour |

Each is stated again in the entry that introduced it, with the reasoning.

### Changed — breaking

- **`mcp-reference-host`'s run types grew the fields the two fixes below
  need.** `RunPlan::turn_limit` is now `Option<u32>` (`None`: one turn per
  planned call); `PlannedCall` gains `fails_by_design`, `CallOutcome` gains
  `expected_failure`, and `RunReport` gains `planned` and `expected_failures`.
  Code that builds these with struct literals must name the new fields —
  `turn_limit: Some(n)` keeps the old cap, and `fails_by_design: false` the old
  counting. Pre-1.0 SemVer permits this in a minor release; it is stated here
  so nobody has to find it from a compile error.
- **The human report lists what needs attention.** It printed all ~270 clauses, so a
  single failure scrolled away; it now prints failing, warning and unsupported clauses
  with their findings, then the totals and the verdict. `--all` lists every clause.
  `--quiet`, which selected this view in the 0.6.0 pre-release, is accepted and hidden.
- **`CACH-001` requires both caching hints.** The page defines "caching hints" as
  `ttlMs` and `cacheScope`, and the schema requires both; the check accepted `ttlMs`
  alone.
- **`PAGE-010` and `PAGE-011` are excluded at `2026-07-28`.** Both were judged by
  watching for a cursor no result in the session had issued. `2026-07-28` drops
  "Don't persist cursors across sessions", and its caching page tells clients to
  re-fetch an expired cached page "using its cursor" — a cursor that may predate the
  recording. Such a cursor is no longer evidence that the client made it up or that
  it is invalid, so the checks could fail a conforming client or server. Their
  `2025-11-25` counterparts (`PAGE-002`, `PAGE-003`) still judge it. The draft
  violation trace built on the old witness is retired; the registry is now 123 judged
  and 150 excluded.
- **`BASE-055` is split** so that using a legacy error code is the SHOULD NOT the
  spec makes it (`BASE-083`, a warning), while allocating one stays a MUST NOT.
- **`validate` judges the revision the trace declares, and `2026-07-28` ships in
  every build.** Until now a default install judged every trace against `2025-11-25`,
  so a conforming `2026-07-28` session failed `LIFE-001` (and often `BASE-003`) with
  exit 1 and no warning; the `2026-07-28` registry and checks needed the
  `draft-2026-07-28` feature, which the README never mentioned. Now:
  - the revision is read from the trace (`initialize`, per-request `_meta`, or the
    `MCP-Protocol-Version` header) and reported with how it was chosen —
    `revision 2026-07-28 (declared by the trace)`, and `revision_source` in JSON;
  - a trace declaring nothing is judged against the newest supported revision,
    with a note on stderr;
  - a trace declaring only revisions this build cannot judge exits 2 and says
    which, instead of being judged against the wrong rules;
  - one `--revision` gives the full single-revision report (findings, `seq`,
    JUnit); several give the multi-revision report;
  - `--registry-set` no longer requires `--revision`;
  - `requirements` prints the newest revision by default and takes `--revision`.

  Migration: pass `--revision 2025-11-25` where a script relied on the old
  default for traces that declare no revision. The `draft-2026-07-28` feature
  remains as a no-op so existing manifests keep building.

### Deprecated

- **`context::draft` is now `context::stateless`** — the `2026-07-28` lifecycle
  machine, named for what it models rather than a draft that has shipped. The old
  path still works, with a deprecation warning, until the next minor release.

### Added

- **`mcp-trace-capture` writes a trace per session: `{session}` in `-o`.** The
  validator judges a trace as one session, but a test suite records many: a client
  relaunches its stdio servers (each launch with `--force` overwrote the last
  session's trace), and one HTTP proxy carries every client session of a run. Now
  `-o 'traces/{session}.jsonl'` writes `traces/001.jsonl`, `traces/002.jsonl`, … —
  each trace from `seq` 0, each ended with its own `transport-close`. A stdio
  wrapper takes the lowest number whose file does not exist yet, so every launch gets
  its own. The proxy starts the next file when a session begins — a request naming
  an `Mcp-Session-Id` it has not seen, or an `initialize` naming none — and records
  each later exchange in the trace of the session its `Mcp-Session-Id` names, so
  interleaved sessions separate too; an exchange naming no session (all of
  `2026-07-28`, which has none) goes to the session begun most recently. Traffic is
  forwarded exactly as before: only the file an event lands in changes. A number is
  claimed by creating its file exclusively, so no existing file is overwritten,
  `--force` or not, and two launches at once cannot share one. Without `{session}`
  nothing changes; the existing warning about a trace holding several sessions now
  suggests `{session}` when the proxy wrote it. Library: `numbered::Numbered`,
  `traces::Traces` and `http::serve_traces`; `http::serve` keeps its signature. A `-o`
  path that contained `{session}` literally now names numbered traces.
- **Several traces in one run.** `validate traces/*.jsonl` judges each, prints a
  section per trace and a tally, writes one JUnit document and one SARIF run, and exits
  with the worst trace's status; a trace that cannot be judged counts. The JSON form is
  an envelope added to `report.schema.json`. Library: `junit::render_traces`,
  `sarif::render_traces`, and `Verdict::most_severe` (the most severe of several
  verdicts, as the CLI ranks them: unsupported over fail over warnings over pass).
- **A GitHub Action** (`action.yml`): validates the traces it is given, writes SARIF
  and JUnit, summarizes the findings, and fails the step on them; it builds the CLI
  from its own ref or downloads a release's checksum-verified binaries.
- **`judge::judge`**, the CLI's verdict in one library call, refusing a contentless
  trace instead of passing it.
- **A note when a trace records more than one session** (validator and capture): two
  clients in one file draw findings that are artifacts of recording them together.
- **The book has a user guide**: getting started, using it in CI, troubleshooting.
- **An interop CI job**: the official TypeScript and Python SDKs talk to each other
  through `mcp-trace-capture` over stdio and HTTP, and every session must judge clean
  at the revision its SDK speaks.
- `mcp-trace-capture` warns when `--listen` is not a loopback address.
- **`mcp-trace-capture`, a new crate: record any MCP session as a trace.** Wrap a stdio
  server (`mcp-trace-capture -o t.jsonl stdio -- <server> [args…]`, launched by the
  client in the server's place) or proxy a streamable-HTTP one
  (`mcp-trace-capture -o t.jsonl http --upstream <url>`), in any language, through any
  SDK. Bytes are forwarded unchanged; each message is recorded before the bytes that
  complete it are forwarded, so the order is causal; what cannot be recorded (non-JSON,
  over `--max-message-bytes`) is forwarded intact and counted; only allowlisted headers
  are written. `https://` upstreams are supported. CI now proves it end to end:
  reference-host sessions through the wrapper judge clean at both revisions, and the
  official suite passes 40/40 through the proxy
  ([ADR-0019](docs/plan/decisions/0019-a-recording-tap-is-not-a-gateway.md)).
- The header recording allowlist moves to `mcp_conformance_core::trace`
  (`RECORDED_HEADERS`, `RECORDED_HEADER_PREFIXES`), shared by every recorder; the
  everything server's tap re-exports it under the same names.
- **Multi-revision reports carry every finding's `seq` and reason**, per revision,
  in human and JSON output (`findings` on each row, omitted when empty), and
  `--format junit` works for them: one `<testsuite>` per revision
  (`junit::render_all`). Previously the multi-revision path printed `fail` and
  nothing else, and refused JUnit.
- **Every failing or warning row cites the clause it breaks.** Human output prints
  the quote and its link under the findings (`spec: "…"`, `see: <url>`); JSON rows
  carry `source: {section, quote, url}` (multi-revision rows: `sources`, one per
  revision, because the published page is per revision); JUnit puts both in the
  failure body and in a warning's `system-out`. `SourceRef::url` builds the link
  from the registry's `section` at the judged revision. Other rows omit it —
  `requirements` lists every clause's source.
- **`cargo xtask spec-drift` also verifies every section anchor against the
  published page's heading ids.** Checking it found 31 requirements whose anchors
  the site does not publish — GitHub-style slugs where the site keeps punctuation
  (`#meta` for `#_meta`, `#security--endpoint` for `#security-&-endpoint`,
  `#https` for `#https//`, and three more), and `#resulttype`, an `#####` heading the
  site gives no anchor (now its parent, `#result-responses`). All 31 are corrected.
- **JSON reports carry their `verdict`** (`pass`, `pass-with-warnings`, `fail`,
  `unsupported`), after the revision fields — the overall one on multi-revision
  reports — so a script can gate on `jq -e '.verdict == "pass"'` instead of
  re-deriving it from `totals`. Derived on output, never stored, so it cannot
  disagree with the counts; ignored on input.
- **`--format sarif`: SARIF 2.1.0 for code scanning.** One rule per violated clause
  (the quote, its level, its link), one result per finding at the trace line holding
  the event it names, unsupported clauses as invocation notifications; every judged
  revision in one run, as GitHub code scanning requires (`sarif::render`). CI validates
  the log of every violation trace against the OASIS schema, fetched from its official
  URL and pinned by SHA-256 rather than vendored (its licence is the OASIS IPR policy).
- **The JSON report is published as a JSON Schema**
  (`crates/mcp-trace-validator/schema/report.schema.json`, `report::JSON_SCHEMA`):
  closed, so the test that validates every golden report and both CLI shapes against
  it proves each emitted member is documented.
- **Prebuilt binaries.** Each release attaches `mcp-trace-validator` and
  `mcp-trace-capture` for five targets — Linux x86_64 and aarch64 (static musl),
  macOS arm64 and x86_64, Windows x86_64 — as archives with SLSA build-provenance
  attestations and `SHA256SUMS-binaries`, and both crates carry
  `[package.metadata.binstall]` so `cargo binstall` installs them without
  compiling. A release rehearsal builds and smoke-tests every target.
- **The trace format is published as a JSON Schema** (draft 2020-12):
  `crates/mcp-conformance-core/schema/trace-event.schema.json`, also
  `mcp_conformance_core::trace::EVENT_JSON_SCHEMA`, so a recorder in any language
  can check its output. A test holds the schema and the reader to the same answer on
  every corpus record and on one violation of each rule, and pins the one
  divergence the schema documents (`1.0` for an integer).
- `engine::try_validate` and `SeqOrderError`: for events built in code rather
  than read by `reader::parse_trace`, the report or an error naming the first pair
  out of `seq` order — where `validate` panics, as documented.
  `Totals::judged_nothing` exposes the rule the CLI uses to refuse an empty or
  contentless recording, so embedders can apply the same one.
- `declared::select`, `Selection`, `RevisionSource` and `UnjudgeableRevisions`:
  the CLI's revision choice as a library API, so embedders get the same rule.
- `RegistrySet::latest` and `BUILTIN_REVISIONS` in `mcp-conformance-core`.

### Fixed

- **The reference host passes against this project's own everything-server
  with default flags.** `mcp-reference-host --server-cmd mcp-everything-server`
  exited 1 twice over: the server's `test_error_handling` tool exhausted the
  zero error budget, and once the budget was raised the generic plan's fixed
  cap of 16 turns stopped it with two of the server's 18 tools uncalled. Both
  fixes keep the checks the host makes:
  - A tool the official suite defines as failing by design — matched by its
    exact name, `test_error_handling`, from the `tools-call-error` scenario —
    is planned *expecting* its in-band `isError: true` result. That result is
    recorded and shown (`ok   test_error_handling: failed as documented, not
    counted (…)`) instead of being counted. The expectation is held both ways:
    the same tool *succeeding*, or answering with a protocol error instead of
    the in-band result, still counts as an error, and an ordinary tool's error
    result counts exactly as before. The default error budget stays 0.
  - The generic plan no longer has a fixed turn cap. It calls each listed tool
    once, so it is finite by construction; the cap only ever truncated a
    server with more tools than 16, and `--deadline-secs` still bounds the
    time. `--turn-limit` still caps a run, and when it does the message now
    counts what it left out and names the value that fits: `stopped at the
    --turn-limit of 16 with 2 of 18 planned call(s) not made (0 error(s));
    --turn-limit 18 would let every call run`.

  The suite's own client scenarios publish one tool each, none of them
  `test_error_handling`, so their plans call exactly what they did. `cargo
  xtask draft-capture` passes `--error-budget` and `--turn-limit` explicitly
  and records the same session as before.
- **The reference host says why a session could not start, instead of
  printing rmcp's types.** A refused port printed `initialization failed: Send
  message error Transport [rmcp::transport::worker::WorkerTransport<…reqwest…>]
  error: Client error: error sending request for url (…)`. The new `diagnose`
  module walks the error's source chain by type — down to the `io::Error` under
  reqwest, or the HTTP status rmcp reports — and says it in the operator's
  words:
  - `cannot connect to http://127.0.0.1:1/mcp: connection refused — is the
    server running, and listening on that port?`
  - `http://127.0.0.1:8080/wrong: the server answered 404 Not Found — is the
    MCP endpoint path right?` (at both revisions; `2026-07-28` reports it
    through `server/discover`)
  - `the server command "false" exited before the session started — run it by
    hand to see why`
  - `cannot start the server command "/no/such/server": /no/such/server was not
    found — check the path, or that it is on PATH`

  Exit codes are unchanged: each of these is still a run failure, exit 1.
- **Wrong verdicts on conforming traffic**, each reproduced on real SDK recordings
  or the spec's own examples:
  - a session teardown `DELETE` answered `200` with no body (what the official
    TypeScript SDK sends) failed `TRAN-029`/`TRAN-040`;
  - `TOOL-011`/`TOOL-040` judged a multi-round-trip tool's `input_required` interim
    result, and a task-augmented call's `CreateTaskResult`, as the tool's result, and
    demanded an object `structuredContent` where `2026-07-28` allows any value;
  - a dual-era client's `server/discover` probe, refused by a legacy server before it
    falls back to `initialize`, failed `LIFE-001` and, over HTTP, made the trace be
    judged under `2026-07-28` too;
  - an error echoing a malformed request's readable id failed `BASE-009`;
  - an `initialize` retried after an error was never recorded, so every
    capability-gated clause afterwards went unjudged and `LIFE-005` warned falsely;
  - at `2026-07-28`: parallel multi-round-trip retries paired with the wrong round;
    concurrent HTTP requests paired with the wrong body; the stdio subscription
    teardown failed `BASE-039`/`SUBS-001`; `RES-022` convicted any empty read;
    `TRAN-070` treated an upstream abort as cancelling every request; `TRAN-097`/`100`
    compared integers as text; `TRAN-124` ignored the cancellation race; `TOOL-034`
    applied to stdio; `BASE-031`/`032` ignored the order of a reused id;
    a recording whose server never answered — the capture could not reach it, or
    the client's `initialize` went unanswered — passed on the client's clauses
    alone; it is now refused with exit 2 (`JudgeError::NeverAnswered` in the
    library), as an empty recording is;
    `LIFE-001` blamed the client when a server wrote a non-JSON line (a log banner)
    to stdout before `initialize`;
    `PROM-020` warned when a server answered a `prompts/get` missing a required
    argument by asking for input (`input_required`), or served the retry that
    supplied it.
- **Missed violations:** `application/json-seq` passed as `application/json`;
  `TRAN-073`/`096` did not judge refusals carrying `id: null`; `LOG-008` missed a log
  for a request that did not opt in;
  `LIFE-009` (2025-11-25) judged top-level capabilities only, and now also convicts
  an elicitation in a mode the client did not declare (`elicitation: {}` is form
  only), a sampling request carrying `tools` without `sampling.tools`, and a
  task-augmented `tools/call` without the server's `tasks.requests.tools.call` —
  each a MUST NOT on its own page — and a `tasks/list` or `tasks/cancel` sent to a
  party that did not declare `tasks.list` or `tasks.cancel`.
- **`mcp-everything-server` sent URL-mode elicitations to form-only clients.**
  `test_url_elicitation` checked only that the client declared `elicitation`,
  but `elicitation: {}` is form mode only and servers "MUST NOT send elicitation
  requests with modes that are not supported by the client". It now requires
  `elicitation.url` and refuses otherwise. Found by the `LIFE-009` sub-capability
  check above, on the conformance gate's own reference-host session.
  `mcp-reference-host`, which answers both modes, now declares
  `elicitation: {"form": {}, "url": {}}` rather than a bare `{}`.
- **HTTP status and `Content-Type` are judged per exchange.** `TRAN-029`/`TRAN-063`
  and `TRAN-040` shared one check that accepted either media type on any `200`, so a
  GET answered with JSON passed, a request answered `202` was never examined, and a
  bad POST response also failed the GET clause. Each response is now tied to the
  request it answered when the recording's order allows (overlapping exchanges are
  left unjudged rather than guessed): a request must get JSON or an event stream, a
  GET an event stream, each against its own clause. `TRAN-027`/`TRAN-061` — an
  accepted notification or response is answered `202` — are judged for the first
  time (they were excluded as uncorrelatable). `TRAN-016` and `TRAN-024`/`TRAN-055`
  stay excluded, with reasons that now say what the trace does and does not show.
- `validate` exits `2` when the report cannot be written (it exited `0`, leaving CI to
  upload a truncated file), and `3`, with the line, for a trace that is not UTF-8 (with
  a hint for UTF-16).
- **`mcp-trace-capture`:** non-JSON stdio lines are recorded (as string payloads) and
  judged, instead of dropped; stop signals reach a wrapped server's whole process group,
  so a launcher (`npx`, `uv run`) no longer strands it; the HTTP proxy stops promptly
  with event streams open; an upstream response cut off mid-body reaches the client as
  the same truncation instead of a proxy-made `502`; a request's headers and body are
  recorded together under concurrency; a run that fails to start leaves no empty trace
  behind; `--upstream`'s query string is kept and credentials in it are refused.
- **Release:** `mcp-trace-capture` published third would have failed every time (it
  dev-depends on a crate published after it); resuming a partly published tag failed
  on the first crate; the publish job no longer compiles anything while it holds the
  crates.io token; Windows binaries link the C runtime statically.
- The weekly dependency-floor job resolves again (one `serde_json` floor, 1.0.143).
- **A trace `mcp-trace-capture` records at its defaults is one the validator reads at
  its defaults.** The capture kept messages up to 64 MiB, the validator refused any
  line over 1 MiB, so one large tool result (a base64 image is enough) made the whole
  recording "malformed" (exit 3). Both limits now come from `mcp-conformance-core`
  (`DEFAULT_MAX_MESSAGE_BYTES`, `LINE_ENVELOPE_BYTES`, `DEFAULT_MAX_LINE_BYTES` =
  65 MiB), and the capture checks each line *as written*: re-serialization can grow a
  message (`9e15` is written back as `9000000000000000.0`), so a message within the
  limit whose line would not be is forwarded and counted as oversized, never written.
  `validate` gains `--max-line-bytes` and `--max-events` (default event cap raised
  from 100,000 to 1,000,000), and a trace over either limit is told which flag to
  raise; `reader::Limits::new` lets embedders set both. A capture with a raised
  `--max-message-bytes` prints the `--max-line-bytes` to validate with.
- **The everything server's tap no longer alters traffic it cannot record.** A
  request body over its 4 MiB recording cap reached the server as an empty body,
  and an oversized JSON response reached the client as one — the tap's own first
  rule is that it never changes an exchange. Both now pass through byte for byte
  (what was buffered, then the rest of the stream) and are left out of the trace.
- **The tap no longer stops recording an SSE stream at a split character.** Chunks
  were decoded as UTF-8 one at a time, so a multi-byte character split across two
  network reads ended the stream's recording. Frames are now cut on bytes and
  decoded whole; a frame that is not UTF-8 is skipped on its own.
- **The tap no longer holds a file descriptor per session for the life of the
  server.** Each record opens its trace file for append and closes it; only the
  next `seq` per file is kept.
- **Every published crate now ships the licence text.** `license = "MIT"` names the
  licence; MIT's notice must travel with each copy, and no release before this one
  included a `LICENSE` file in any crate. Each crate now carries the root `LICENSE`,
  and `cargo xtask license-files` (in `gates`) holds every copy byte-identical to it.
- **`cargo xtask semver` no longer aborts on a crate's first release.** It checked
  the whole workspace, and cargo-semver-checks stops at a crate with no published
  baseline — so `release.yml` would have failed at 0.6.0 on `mcp-trace-capture`. The
  gate now looks each publishable crate up in the crates.io index and excludes, by
  name and out loud, one that is not there yet; any other answer fails it.
- `requirements | head` (or any closed pipe) no longer panics.
- `validate --quiet` with several `--revision`s is now tested end to end; a
  mutation run showed the multi-revision findings-only rendering had no test that
  could fail.

## [0.5.1] - 2026-08-29

**This is a patch release. No API changes, no breaking changes, and no behaviour
changes — the only difference from `0.5.0` is one dependency version in
`Cargo.lock`.** `cargo xtask semver` reports "no semver update required" for all
four crates at `0.5.0 -> 0.5.1`, and the release exists so that the published
lockfile stops naming a yanked crate. Upgrading from `0.5.0` requires nothing;
there is no migration table because there is nothing to migrate.

### Fixed

- **`chacha20 0.10.1` was yanked upstream on 2026-08-27, turning `cargo deny
  check` red on every branch; the lockfile moves to `0.10.2`, published the same
  day.** It arrives transitively — `chacha20` <- `rand 0.10.2` <- `rmcp 3.1.4` —
  so it is in the normal dependency graph of `mcp-everything-server` and
  `mcp-reference-host`, and absent from `mcp-trace-validator` entirely.
  `cargo update -p chacha20 --precise 0.10.2` keeps the change to two lines, a
  version and a checksum.

  **This is a yank, not an advisory.** No RUSTSEC advisory exists for
  `chacha20 0.10.1`; `cargo deny`'s `yanked` check and its vulnerability check are
  separate gates, and only the former fired. Nothing here is exploitable, and no
  behaviour changes.

  Scope for anyone on 0.5.0: a published `Cargo.lock` is read only by
  `cargo install --locked`, never when a crate is consumed as a library, where
  Cargo re-resolves and already picks `0.10.2`. The shipped
  `mcp-everything-server 0.5.0` and `mcp-reference-host 0.5.0` archives do pin the
  yanked version — verified by extracting them from crates.io — so a `--locked`
  install of those two binaries pulls it; it still resolves, because a yank blocks
  new resolution rather than an existing lock. `mcp-trace-validator 0.5.0`, the
  crate the README tells you to install, does not pin `chacha20` at all and is
  unaffected.

## [0.5.0] - 2026-08-26

**This is a minor release with breaking API changes, which pre-1.0 SemVer
permits and this project states explicitly rather than leaving to a reader's
`cargo build`.** Four breaks, all small and all mechanical to migrate:

| Crate | Break | Migration |
|-------|-------|-----------|
| `mcp-everything-server` | `http::router` and `http::router_tapped` take a `ServedRevision` | Pass `ServedRevision::default()` (or `::V2025_11_25`) for 0.4.0 behaviour |
| `mcp-conformance-core` | `EventBody::Http` gained a field | A pattern destructuring it without a `..` rest no longer compiles; add `..`. Trace documents are unaffected in both directions |
| `mcp-reference-host` | `RunPlan` gained `log_level` and `trace_parent` | The struct has no `Default`, so a struct literal must name both; `None` for each reproduces 0.4.0 behaviour |
| `mcp-reference-host` | `run` takes `&RunningService<RoleClient, S>`, not `&Peer<RoleClient>` | Pass the service you already hold from `serve_client`; the function calls `.peer()` itself |

Each is stated again in the entry that introduced it, with the reasoning.
`cargo-semver-checks` additionally flags a discriminant shift on
`TraceParseError::NonMonotonicSeq`; that one is **not** a reachable break, and
the entry for it explains why.

### Added

- **The register's own 90-day rule is now a gate, and running it early found
  that three of the four premises this project was founded on had closed.**
  `docs/plan/01-ecosystem-context.md` has stated maintenance rule 1 since it was
  written — *"a row older than 90 days must be re-verified before it is cited in
  anything external"* — and nothing read it. The rule ran on a hand-written
  deferral-ledger row, and that row's own scope figure ("50 rows") was a `grep`
  miscount: the real scope was 48 facts, 39 with a per-row date and nine covered
  by a table header's.

  `cargo xtask register-currency` reads the dates the rows already carry. Without
  a flag it validates shape — a status the register's preamble defines, a date
  that parses, none dated in the future — and runs inside `cargo xtask ci`,
  because a malformed row is a defect in the change that wrote it. `--check`
  fails on rows past ninety days and runs weekly beside `deferrals --check`, for
  [ADR-0010](docs/plan/decisions/0010-deferral-ledger-and-scheduled-reverification.md)'s
  reason: an expiry pages the schedule, it does not block an unrelated pull
  request. Both halves were tripped deliberately before being trusted — a
  back-dated row and a bad status each fail with the row, its line and its age
  named. Its vacuous-walk guard is the one every walk-the-tree gate needs: a
  reshaped table that yields no rows fails rather than reporting success having
  checked nothing.

  The sweep it replaces was then run, two weeks early, against primary sources.
  **Four rows were refuted.** The current protocol revision is `2026-07-28`, not
  `2025-11-25` (row 1.1). **The Rust SDK is Tier 1**, not Tier 2 — corroborated
  three ways, and later than the revision ship, since the 2026-07-28 post still
  placed Rust outside "all four Tier 1 SDKs" (row 2.8). SEP-1627 is **superseded
  by SEP-2484**, which says in terms that "SEP-1627's golden-trace approach was
  not carried forward" while "SEP-1627's protocol-debugger ideas remain valuable
  future work" (row 2.12). And an `rmcp`-keyed RustSec advisory now exists —
  `RUSTSEC-2026-0189` — closing a gap this register had recorded as blocked, and
  recording that its own 2026-07-26 re-check had searched for a guessed filename
  and concluded "absent" about something already in the database (row 4.3).

  Three of the four gaps in the charter's third premise are therefore closed —
  the tier, the missing MSRV, and the missing advisory — leaving the everything
  server as the only published one.
  [ADR-0015](docs/plan/decisions/0015-the-tier-2-premise-is-gone.md) works
  through what that costs and what it does not: the scope decision stands on the
  premise that nobody has built the offline half, which the sweep strengthened,
  and it says plainly that an argument from absence is the weaker foundation.
  The charter, the conformance strategy and risk R2 are corrected to match. R2's
  watch signal had fired and been left armed — a signal still waiting for an
  event that already happened is a defect, not vigilance.

  Four new rows record what the sweep found rather than confirmed: the roadmap
  published 2026-08-22, whose five priority areas include SDK "conformance with
  the specification" (1.9); the official suite's frozen per-revision requirement
  sets, which reach several of this workspace's own conclusions independently
  (2.18); three of that suite's spec-reference URLs that 404 in both pinned
  versions (2.19); and the docs-site restructure that had quietly emptied the
  page rows 1.5a/1.5b cited (2.20).

  The contribution backlog is corrected with it: item 2 (the RustSec advisory)
  joins item 3 as closed-upstream-before-we-filed, item 7's coverage bar widens
  to the SHOULD level SEP-2484 actually requires, and a new item 12 offers the
  three-string-literal fix for the suite's 404ing spec references. Item 1, the
  everything server, is now the only backlog entry anchored to a gap the
  ecosystem still publishes — which is worth naming rather than celebrating a
  fourth closure: a backlog of *gaps* decays on somebody else's schedule.

  **What could not be verified was marked as unverified rather than advanced —
  and then verified.** GitHub was unreachable from the session that ran the
  sweep, so the four rows sourced only from issue state kept their original
  dates, stayed outside the citation window, and got a ledger row of their own.
  Re-dating a row nobody re-checked is the one failure that would make the
  register worthless. A later session the same day found a route the sweep had
  not: `api.github.com` and `github.com` HTML are both 403 and the
  repository-scoped tooling refuses cross-owner reads, but `github.com`'s
  *filtered issue-search* pages are reachable. Every state was taken **two-sided**
  — present in the `is:closed` result set *and* absent from the `is:open` one —
  so that the query string carries the state and nothing rests on reading a
  rendered badge. That guard earned itself immediately: reading an issue's own
  page proved unreliable, with two reads of byte-identical cached content
  disagreeing, one of them confidently.

  **Three of those four rows were wrong, which makes seven refutations in this
  sweep rather than four.** rust-sdk#684 "Conformance Testing" is closed, which
  rows 3.6 and 3.11 both asserted was still open — so the Tier-2 process backlog
  is closed out end to end, the same conclusion
  [ADR-0015](docs/plan/decisions/0015-the-tier-2-premise-is-gone.md) reached from
  the published tier table, arrived at independently from the issue tracker. Row
  3.11's SEP-implementation wave has landed in full, which spends the *offer
  timing* it was cited for. And row 3.7 named two maintainers who have not
  committed to rust-sdk in ninety days — one not since 2025-10-13 — while the
  commit log puts a different contributor at 67 of the last 181 commits. The
  ledger row is deleted, the register carries the method and states plainly that
  it is weaker than an API read, and ADR-0015 carries the procedural lesson: row
  3.7's activity half never needed GitHub at all, because `git log` answers "who
  is most active" directly and better. It was filed as blocked because the sweep
  recorded a *source* rather than a *question*.

  **One side-finding, and the honest form of it is a count.** The same route was
  turned on rust-sdk#902, this project's one live engagement offer, which the
  deferral ledger recorded on 2026-08-18 as open with zero replies at 68 days. It
  is still open at 74 — and the search index now reports exactly one comment on
  it. The count is trustworthy (`comments:0`, `comments:2` and `comments:5`
  return nothing for this author; `comments:1` and `comments:>0` both return
  #902), but the comment itself is not readable from here: the rendered comment
  section does not survive the fetch, and the API is refused. So the ledger row
  records a contradicted premise rather than a replacement for it, and its review
  moves from 2026-10-16 to 2026-09-07 — "re-ping or record as lapsed" is the
  wrong pair of options if somebody has already answered. Its other premise moved
  the same day: the SEP wave the offer was said to sit behind is the one row 3.11
  just showed has landed.

- **Neither official-suite pin can fall behind unnoticed any more.** Both
  versions this workspace pins are exact on purpose — a gate whose input moves
  underneath it is not a gate — but exactness only makes the input stable, it
  does not make an upstream release visible. The draft ratchet sat on
  `0.2.0-alpha.9` for six weeks while `alpha.10` and `alpha.11` shipped, and
  `alpha.11` added a `wire-schema-valid` check the ratchet had no way to see.
  The re-check that would have caught it existed as a dated line in the
  deferral ledger, which is a claim that something will be looked at.

  `cargo xtask suite-currency` asks npm what the `latest` and `alpha`
  dist-tags point at and fails when either differs from its pin, naming the
  constant to edit and the procedure for editing it. It runs in the weekly
  `claims-expire` job — an upstream release is a maintenance event, not a
  defect in whatever pull request is open — so a moved dist-tag now files a
  tracking issue within the week. Bumping a pin is unchanged: still a
  deliberate change with a scenario diff review, and still one where holding
  the pin is a legitimate outcome, recorded where the pin lives.

  Both pins were re-checked live while building this: npm serves `latest`
  `0.1.16` and `alpha` `0.2.0-alpha.11`, and the two pins are `0.1.16` and
  `0.2.0-alpha.11`. Current, with nothing to bump — which is the first time
  that sentence has been backed by something that will say so again next week
  without being asked. Ledger row `draft-suite-pin-currency` is deleted, built;
  `suite-0-2-0-stable-pin-bump` keeps its date and records the new detector as
  its standing enforcement.

- **A red claims-expiry run now files a tracking issue, and a green one closes
  it.** The weekly `claims-expire` job was correct and loud — it went red on the
  Monday runs and named every expired ledger row — but the only thing downstream
  of red was GitHub's default scheduled-failure email, so two rows sat expired
  for eight and three days and were found by hand. The gate now ends in a
  notification whose state is durable: a failing run opens an issue naming the
  expired row ids and their dates (or comments on the open one), and a passing
  run closes it. A missed email is gone; an open issue is still open.

  Two smaller defects fell out of building it. `spec-drift` runs in the same
  job and used to be *skipped* whenever the ledger step failed, so a week with
  an expired row measured the registry's 412 quotes not at all while still
  showing as one red job — it now runs unconditionally, and the issue tabulates
  both outcomes, because from outside the run log a transient spec fetch and an
  un-re-decided deferral looked identical. And the row ids in that issue come
  from `cargo xtask deferrals --expired`, a new machine-readable mode that
  prints `id review_by` per expired row on stdout, rather than from scraping a
  log whose format nothing pins. `deferrals` now also rejects an unrecognised
  flag instead of treating it as the default: `--chekc` used to list the ledger
  and exit zero, which reads exactly like a gate that ran and passed.

  The security surface is one job-scoped `issues: write`; the workflow default
  stays `contents: read`, and the deferral row's predicted "new pinned action
  dependency" turned out to be avoidable — `gh` ships on the runner and is
  already this repository's idiom for `GITHUB_TOKEN` work. The issue body is
  composed from the committed ledger and the two step outcomes only, so no
  fetched specification text is ever republished into an issue. Recorded as an
  amendment to
  [ADR-0010](docs/plan/decisions/0010-deferral-ledger-and-scheduled-reverification.md)
  and inventoried in the security model.

- **The security model's CI write-scope inventory is now a gate, not a table.**
  Writing that inventory created exactly the kind of claim this repository
  gates against everywhere else: a hand-kept list, true the day it was written,
  read afterwards as an inventory. `cargo xtask ci-permissions` checks it in
  both directions — every `GITHUB_TOKEN` write scope in `.github/workflows/` is
  granted on a job rather than workflow-wide, and the set of `(workflow, job,
  scope)` triples the workflows grant equals the set the table lists. It joins
  `cargo xtask gates`, so it runs on every push and pull request. Seven scopes
  across five workflows today; the two workflows that ever execute
  contributor-authored code hold none.

- **The `2026-07-28` registry is complete: all fifteen in-scope pages, 272
  entries, nothing aspirational.** Every page is entered by the same
  per-requirement method as `2025-11-25` — live fetch, verbatim quote, then a
  named check or an exclusion whose reason is specific to that clause — giving
  **272 entries: 125 judged, 0 unsupported, 147 excluded**, behind the
  off-by-default `draft-2026-07-28` feature. `spec-drift` verifies **412 quotes
  across both revisions**, and every judged clause has both a conforming and a
  violating trace behind it. The `2025-11-25` registry is untouched at 140
  entries, and a test asserts the byte-equality rather than assuming it.

  Seventy-one checks are new, all feature-gated, covering the revision's new
  machinery as well as its restatements: the stateless `_meta` envelope, the
  error-code partition, Streamable HTTP's header and rejection rules, stdio's
  notification-based cancellation, `server/discover`, version negotiation and
  extension identifiers, Multi Round-Trip Requests, `subscriptions/listen`,
  caching hints, per-request logging, and this revision's capability
  declarations. Judging Base64 sentinel values needed a decoder; it is ~25 lines
  beside the existing validator rather than a new dependency, so the judgment
  surface stays `serde`-only.

  Boundaries are the specification's, not ours: notification POSTs are unjudged
  because the revision states their header requirements are undefined, and the
  clauses needing a JSON Schema engine stay excluded. The 148 exclusions
  concentrate where a recording genuinely cannot reach — `requestState` is
  opaque by design, a cache hit puts nothing on the wire, elapsed time is not
  available to checks, host-OS actions are outside the trace vocabulary, and
  classifying whether a payload holds a credential or PII is not a structural
  question.

  Each check carries unit tests alongside its corpus pair, because the two
  answer different questions — "does this check ever fire?" and "does it fire on
  exactly the right thing?" — and only the second scales with the number of
  branches a check has.

- **The `2026-07-28` corpus is held to the shipped corpus's contract.** Its
  violation traces are now name-attributed (each must falsify the requirement it
  is named after) and byte-pinned against goldens in `corpus/golden/draft/`,
  matching `corpus/violations/`. Previously they were covered only by "some
  trace kills each check", which cannot see a finding that has drifted onto a
  neighbouring requirement.

- **The stdio capture drives the whole server surface, not just its tools.**
  `mcp-reference-host --sweep` walks what the server itself advertises —
  `resources/list`, `resources/templates/list`, a read of every resource named
  plus one substituted template URI, `prompts/list` and a `prompts/get` for
  each prompt with its declared arguments supplied, and
  `completion/complete` — and `--log-level` puts
  `io.modelcontextprotocol/logLevel` in each tool call's `_meta`, which is the
  client-side half of the mechanism that replaced `logging/setLevel`. The
  sweep is discovery-driven rather than scripted, so it is worth pointing at an
  implementation that is not ours.

  *Breaking (pre-1.0):* two changes to `mcp-reference-host`'s public surface.
  `RunPlan` gains `log_level: Option<LoggingLevel>`, and the struct has no
  `Default`, so a struct literal that compiled against 0.4.0 must name the new
  field — `None` reproduces the old behaviour exactly. And `run` now takes
  `&RunningService<RoleClient, S>` where it took `&Peer<RoleClient>`, gaining a
  generic parameter with it: the loop needs the service to reach per-request
  state, and a bare peer cannot supply it. Call it with the value you already
  hold from `serve_client`; `client.peer()` is what the function now does
  internally.

  One step is a deliberate miss: a read of a URI the catalog does not contain.
  Asking for something absent is conforming client behaviour, and the error it
  draws is the only way a recording can carry the error-shape and error-code
  clauses at all — which is how the `-32002` defect above was found on the
  first run.

  The committed stdio capture now evidences **81 of the 125 judgeable clauses,
  up from 56**, with no new findings: the error-code partition
  (`BASE-052`…`BASE-060`), logging (`LOG-007`/`008`/`009`), prompts
  (`PROM-012`/`013`/`016`/`018`/`020`), resources
  (`RES-012`/`013`/`018`/`022`/`023`) and `COMP-007` are judged on real traffic
  where they previously reported *not observed*.

- **A probe session: deliberately malformed requests, so the rejection clauses
  have traffic to judge.** Fifteen `2026-07-28` clauses say what a server owes
  a request it must *not* serve, and every one reported *not observed* on every
  recording, because a conforming client cannot exercise a rejection rule.
  `mcp-reference-host --probe` sends nine hand-built HTTP requests — an
  envelope missing a required field, an unimplemented protocol version and the
  retry after it, a header/body version mismatch, an unknown method, a log
  level outside RFC 5424's eight, a fabricated cursor, a tool needing an
  undeclared capability, and the removed `initialize` handshake — captured by
  the server's tap as `corpus/draft/captured/probe-2026-07-28-http.jsonl`.

  The probes are built outside rmcp deliberately: rmcp's client is what makes
  the other captures trustworthy — it builds the `_meta` envelope, mirrors the
  SEP-2243 headers, and will not emit an ill-formed request — so it is
  structurally incapable of being the probe.

  Its verdict is a ledger rather than a pass. The probe breaks client-side
  clauses by construction, so demanding a clean report would mean demanding a
  probe that probes nothing; instead every finding is listed in
  [`conformance/probe-baseline.json`](conformance/probe-baseline.json) with a
  hand-written reason, and the gate holds the set in both directions. It has
  since worked both ways: the two server defects it found went into the ledger,
  and when they were fixed the gate refused the change until their entries were
  retired. Across all five captures **114 of the 125 judgeable clauses are now
  evidenced**, up from 92, and all ten rejection clauses the probe exercises
  pass.

- **`draft-capture` records the same session over Streamable HTTP too, from
  the server's end.** `corpus/draft/captured/reference-host-2026-07-28-http.jsonl`
  is the identical sweep driven over HTTP and recorded by the server's tap
  rather than the host's transport wrapper — deliberately, because the host's
  recorder sits at rmcp's `Transport` seam and carries protocol messages only
  (redaction by construction), so a host-side HTTP recording would report the
  Streamable HTTP clauses *not observed* exactly like the stdio
  one. The tap sits above the transport and sees status lines and headers.

  At **92 of the 125 judgeable clauses, 0 fail** it is the best-covered capture
  in the corpus, and the pair is now genuinely complementary: same session,
  both ends, one file each, so every difference between the two reports is
  attributable to the transport. `corpus/README.md` records what each capture's
  remaining not-observed rows are and why.

- **`mcp-everything-server` serves the `2026-07-28` stateless surface, over
  both transports.** `--protocol-version 2026-07-28` selects it: no
  `initialize`, no sessions, `server/discover` for capability advertisement,
  per-request `_meta` required, and SEP-2549 caching hints on cacheable
  results. It now also rejects a log level outside RFC 5424's eight and a cursor
  it never issued — both were live `MUST`/`SHOULD` failures until the probe
  session asked for them. Both rules are enforced on **both transports through
  one implementation**: `server::stateless::rules` reads them off the request's
  JSON, the stdio envelope calls it, and an axum layer calls the same function
  before rmcp parses a POST body. That layer exists because
  `StreamableHttpService` takes an `S: ServerHandler` while an envelope must
  implement `Service` to see a request before dispatch, so the wrapper stdio
  uses cannot be installed on HTTP; writing the rule twice instead would have
  reintroduced exactly the divergence it fixes. The official suite's
  `2026-07-28` scenarios pass **23/23**
  against it, and this workspace's own registry reports **0 fail** on the
  conforming captured sessions over HTTP *and* over stdio — 59 clauses judged and passing on the HTTP
  capture, 56 on the stdio one, the rest *not observed* because those sessions
  never carried the traffic they bind to. (Those two counts read 124 apiece
  until the vacuous-pass fix below; the sessions have not changed, only what
  the report is willing to claim about them.)

  stdio needed the enforcement rmcp performs inside its HTTP tower layer and
  that a header-less transport has nobody to do: `StatelessEnvelope` supplies
  it, rejecting a request whose `_meta` lacks `protocolVersion` or
  `clientCapabilities` with `-32602` naming the field, and one naming a version
  this server does not serve with `-32022` carrying `data.supported`.

  **`subscriptions/listen`** is implemented too — the long-lived stream that
  replaced `resources/subscribe` and the HTTP GET endpoint. The server
  acknowledges the subset of the requested filter it can actually serve
  (narrowing resource URIs to ones it has), announces every accepted category
  on the stream with the subscription's id attached, and then ends the
  subscription itself, which is what emits the empty final result the graceful
  closure clauses describe. Ending it is a decision made against evidence
  rather than convenience: client cancellation does not produce that result
  (rmcp suppresses the response for a cancelled request, verified on the wire),
  so a stream that ends only when the client says so would leave both closure
  clauses unexercised by any recording. This server's catalogues are
  compile-time constants, so once the announcements are out there is nothing
  further it could send.

  Server-to-client requests go by **SEP-2322's MRTR pattern** at this revision:
  `elicitation/create` and `sampling/createMessage` are returned inside an
  `input_required` result and the client retries the original call with its
  answers, because the revision forbids sending them independently on either
  transport. `logging/setLevel` is gone with it — log notifications ride only
  requests whose `_meta` asked for them — and `test_url_elicitation` is not
  listed at all, its feature having been removed. The `2025-11-25` mechanisms
  are untouched and still score 40/40 on the pinned suite. The revision is chosen when the server is built (`ServedRevision`),
  so the `2025-11-25` surface has no new branch to take and is unchanged byte
  for byte — the `draft-readiness` baseline for that mode is identical to the
  one committed before this work.

  One piece was a correctness decision rather than configuration: `initialize`
  is **refused** with `-32022` carrying `data.supported`. rmcp's default
  negotiates an unsupported version down to the server's own and answers with a
  *result*, which would leave a legacy client believing it had connected to a
  server that then rejects every request it sends. The refusal is what VERS-001
  requires of a version refusal and the diagnostic VERS-008 asks a modern-only
  server to give.

  *Breaking (pre-1.0):* `http::router` and `http::router_tapped` take a
  `ServedRevision`. A conformance server's revision is the most important fact
  about it, so it is named at the call site rather than defaulted silently.

- **The `2026-07-28` corpus is no longer purely authored, and now has a
  control.** `corpus/draft/captured/` holds two real recordings — the official
  MCP conformance suite `0.2.0-alpha.9` driving its `2026-07-28` scenarios
  against both server modes, same client, same scenarios, same run — and the
  golden suite re-validates both on every run. An authored fixture can only
  confirm its author's reading of the specification; this is the cross-check
  that reading cannot provide, and the matched pair is what makes every
  difference between the two reports attributable to the one variable.

  The legacy server scores **60 pass, 1 fail** (CACH-001: no `ttlMs` on
  cacheable results, the correct answer for a server held to a revision it does
  not implement); the stateless server scores **61 pass, 0 fail**. Both leave
  64 clauses *not observed* — these scenarios exercise features, and the
  revision's rejection rules, subscriptions and MRTR rounds are not among them.
  The official runner scores both **23/23**: it cannot separate the two
  servers, which is exactly the gap a requirement registry fills.

  A third capture, `reference-host-2026-07-28-stdio.jsonl`, records the same
  server over stdio (`cargo xtask draft-capture`). Its provenance is weaker and
  labelled so — the official suite drives servers over `--url` only, so both
  ends are this workspace's — but it is the capture that earned its keep: the
  first recording of it found **six real defects** in the stateless server that
  no HTTP capture could reach, because the suite's `2026-07-28` scenarios
  exercise no interactive tool and no logging tool. Five were the pre-MRTR
  mechanism (TRAN-060/066/119/120, MRTR-001) and one was logging without being
  asked (LOG-008).

- **`cargo xtask draft-coverage`: what the captures evidence is now a
  projection, not prose.** ADR-0001 forbids hand-maintained counts, and the
  per-capture coverage numbers were the one place they had accumulated. The new
  task generates `corpus/README.md`'s per-capture table — judged, pass, fail,
  warn, not observed, plus the union and the clauses no capture reaches — from
  the committed golden reports, and `--check` (a step of `cargo xtask ci`)
  fails when the committed block has drifted.

  A table alone cannot stop a sentence in another file from disagreeing with
  it, which is how these numbers drifted in the first place, so the same task
  reads the prose too. Every "N of the M judgeable clauses" claim must name a
  real pair — the denominator the judgeable total, the numerator either the
  union or some capture's own judged count — and every quoted verdict
  (`58 pass, 1 fail, 0 warn, 65 not observed, 148 excluded`) must be a tuple
  some committed report actually produced. Verdicts are read per table cell, so
  a two-column comparison row is two claims, and fenced code blocks are skipped
  because sample CLI output illustrates a format rather than asserting
  anything. `CHANGELOG.md` is read only above its first released heading — a
  shipped release's numbers were true when written and are not rewritten to
  match today's corpus.

- **`tools/extract-clauses.py --verify`** runs `spec-drift`'s comparison offline
  over a committed registry directory — the fast inner loop while curating a
  page, reproducing the network gate exactly.

- **The book has a chapter on `2026-07-28`, and its numbers are gated like
  everything else's.** The mdBook said the toolkit judges "a specific spec
  revision (`2025-11-25` today)" and stopped there — while its own corpus
  chapter, embedded verbatim from `corpus/README.md`, described the second
  registry's captures at length. A reader met the `2026-07-28` work without
  ever being told it existed.

  [Two revisions at once](book/src/revisions.md) is the missing chapter: why a
  dated specification makes migration a measurement rather than an inventory,
  what the two registries hold, and one conforming `2025-11-25` handshake judged
  against both at once — `LIFE-001` reading `pass` then `absent` (a clause the
  migration removes), `DISC-001` `absent` then `not-observed` (one it adds that
  this session never exercised), `BASE-030` `absent` then `fail` (one it adds
  that this session breaks), and `BASE-045` `absent` then `pass` (the narrowed
  request-ID rule, which the trace satisfies). It also tabulates the four ways a
  clause is not a pass — the report shows all four at once, and they mean
  different things.

  The example is executed by `book_examples.rs` against the real validator on
  every `cargo test`, the sibling of the test that already pins the README's,
  and the book joins the `draft-coverage` living set, so its clause count and
  its readiness score are checked against the committed reports and the
  readiness baseline like any other document's.

### Fixed

- **The weekly full mutation sweep found two survivors, and both were the same
  untested code path.** 1726 mutants, 2 missed: deleting either `Titled` arm from
  the reference host's `default_of` fell through to the `_ => None` that exists
  for rmcp's `#[non_exhaustive]` future variants, so a titled enum's declared
  default silently vanished. SEP-1330's titled enum forms — the ones carrying a
  human label per choice, so they deserialize to a different variant than a plain
  `enum` array — had no test at all; the suite's scenario sends the untitled form,
  and the corpus followed it. A host that drops a declared default answers an
  elicitation without a field the server asked it to prefill, which is precisely
  what `AcceptWithDefaults` exists to avoid. Three tests now cover both titled
  forms and the no-default case; `cargo mutants` over that file reports 7 of 7
  caught.

- **A dependency floor went dishonest with no local change.**
  `mcp-reference-host` declared `sse-stream = ">=0.2, <0.3"`, which
  `-Z direct-minimal-versions` resolves to 0.2.0 — and rmcp 3.1.2 requires
  `^0.2.4`, so the two could not be satisfied together and the weekly floors gate
  went red. Raised to `>=0.2.4`, the minimum the tree actually resolves to. This
  is the failure mode that gate was built for: a floor that was honest when
  written and stopped being so when an upstream manifest moved.

- **The toolchain is pinned, and the pin is gated in both directions.** Every
  gate here runs at `-D warnings` under clippy's pedantic and nursery groups,
  which makes the compiler an *input* to the gate — and the rule this repository
  already applies to the official-suite pins applies to it: a gate whose input
  moves underneath it is not a gate. It was the one input still floating. CI
  installed `stable`; contributors ran whatever they had; and because a local
  `cargo xtask ci` structurally cannot see lints from a toolchain it does not
  have, the two diverged and stayed diverged for thirteen consecutive red runs.

  `rust-toolchain.toml` now pins it exactly. `rustup` honours the file for every
  plain `cargo` in the tree, so a checkout and CI compile with the same lints by
  construction — which is the half that closes the gap, not the workflow edit.
  Legs wanting a different toolchain say so where it outranks a directory
  override: `RUSTUP_TOOLCHAIN` for the MSRV matrices, `cargo +nightly` for the
  unstable-flag tasks. Fourteen `rustup default stable` invocations across five
  workflows became one `rustup show active-toolchain` each.

  Two gates hold it. `cargo xtask toolchain-pin` (offline, in `ci`) fails when a
  workflow gates on a version the pin does not name — the `matrix` context cannot
  read `env`, so the number is written out and checked, as the MSRV constant is
  checked against the manifest — or when one installs bare `stable` again. `cargo
  xtask toolchain-currency` (network, weekly) asks rust-lang.org what stable is
  and fails when the pin is not it; it joins the ledger, drift and suite-pin gates
  in the `claims-expire` job, so a Rust release now arrives as a tracking issue
  naming the bump procedure rather than as a red pull request nobody caused.
  Bumping stays a deliberate commit, and holding the pin stays a legitimate
  outcome recorded where the pin lives.

- **The two registries never compared their readings of a clause they both
  carry, and four had drifted.** Requirement ids are unique across the whole set
  rather than per revision, so a sentence the specification keeps unchanged is
  entered twice under two ids — `BASE-001` and `BASE-043` are one clause. That
  makes each pair two independent readings of the same sentence, written months
  apart, and nothing had ever put them side by side.

  `cargo xtask registry-continuity` does, over the 30 clauses both revisions
  carry. It compares level, actor, and whether the clause is judged or excluded
  — not the check *ids*, because a revision can need a different implementation
  of the same clause and five capability clauses legitimately do (`2026-07-28`
  reads declarations off `server/discover` where `2025-11-25` reads them off an
  `initialize` result). A level disagreement is always a defect, since the RFC
  2119 keyword is inside the quote and the quotes are identical; actor and
  verification are judgments, so they get a ledger with a reason rather than a
  silence. The ledger is empty, which is the point of it: all four
  disagreements were defects.

  It reports `PAGE-003`/`PAGE-011` in the words above, the gap that had to be
  found by reading. The other three were about which party a clause binds:
  `LOG-012` said `both` for a rule on log-message content, where every emission
  clause in the same registry says the server emits; `TOOL-017` said `both` for
  the human-in-the-loop rule whose own section-neighbour `TOOL-018` says
  `client`; and `TOOL-013` said `server` for "tool names SHOULD be considered
  case-sensitive", which unlike its siblings constrains how a name is *compared*
  rather than what a server names its tools — both ends compare. Nothing reads
  `actor`, which is exactly why nothing noticed.

- **rmcp 3.1.2 → 3.1.4, taken as its own measured change.** A patch bump inside
  the range the manifest already declares (`>=3.1.1, <4`), so
  [ADR-0011](docs/plan/decisions/0011-rmcp-pin-holds-at-1-7.md)'s pin decision —
  whose condition was met when the spec text and a stable `3.0.x` both landed —
  is not reopened by it.

  It was kept out of the dependency commit because two of its seven fixes touch
  **elicitation schemas**, and this workspace both sends them (the everything-
  server serves the three elicitation scenarios the suite checks) and reads them
  (the reference host derives defaults from them). Read from the published
  crates rather than a release note: `3.1.3` preserves elicitation property-order
  metadata, and `3.1.4` preserves the `requestedSchema` `$schema` dialect.

  Structurally that is not a small change. `ElicitationSchema` gains two public
  fields (`schema`, `property_order`) and now serialises through a wire type
  backed by an `IndexMap`, so **property order on the wire can move** — the sort
  of thing a green build hides completely. Measured rather than assumed: all six
  captured `requestedSchema` payloads were extracted from the committed traces,
  the sessions re-recorded on 3.1.4, and the two compared. Three distinct
  schemas, identical set, identical property order, no `$schema` key appearing.
  The reason is that this workspace builds its schemas from a `BTreeMap`, which
  leaves `property_order` at `None` and falls back to sorted order.

  `getrandom` looks like a downgrade in the lockfile diff and is not one: both
  0.3.4 and 0.4.3 were already in the tree, and only `tempfile`'s edge moved
  during re-resolution. `rmcp` gains `indexmap`; `rmcp-macros` gains `serde`.

  Six legs, all green: `ci`, the official suite (40/40 server over 30 sessions,
  the client leg's four scenarios, zero unexplained divergence either side),
  `draft-capture` (judged clean), `draft-readiness` (matches the committed
  baseline exactly), `minimal-versions` (the floors still resolve, build and
  pass — the declared floor stays 3.1.1, since nothing here needs 3.1.4), and
  the targeted wire diff above.

- **Dependabot's two open updates, verified and taken.** The actions group
  (#36: `Swatinem/rust-cache` 2.9.1 → 2.9.2, `actions/attest-build-provenance`
  4.1.1 → 4.2.2) conflicted with this branch and only because of it — the
  branch rewrote the very `rustup` lines its diff used as context. Both SHAs
  were resolved against the upstream repositories before being taken rather
  than trusted from the bot: `rust-cache`'s v2.9.2 is an annotated tag whose
  *commit* is the pinned `6323deb…` (the tag object is a different hash, and
  pinning that one would be a subtle mistake), and `attest-build-provenance`'s
  v4.2.2 is a lightweight tag pointing straight at `4d10147…`.

  The cargo group (#37: clap 4.6.6, schemars 1.2.2, http-body-util 0.1.5,
  futures 0.3.34, http 1.5.0) needed no rebase at all — it touches only
  `Cargo.lock`, which this branch does not, and GitHub reports it clean. Applied
  here it reproduces that PR's diffstat exactly, 35 insertions and 35 deletions
  in one file. Three of the five are more than cosmetic and sit in the wire
  path: `http` now enforces a maximum length in `PathAndQuery`, `futures`
  preserves cloned waker identity, and `http-body-util` moved a doc attribute.
  So they were put through the official suite rather than the unit tests alone:
  40/40 server checks over 30 tapped sessions, the client leg's four scenarios,
  and zero unexplained divergence on either side.

- **The licence header was a checklist box; it is a gate.** The pull-request
  template asked for "SPDX header on every new file" and nothing checked it. It
  was true — 281 of 281 eligible tracked files carried one when this was written
  — which is the argument for mechanizing it while the tree is clean rather than
  after the first file slips through a large change with the box ticked from
  memory. `cargo xtask spdx` reads `git ls-files`, so it judges what is committed
  rather than what happens to be in a working tree. JSON and JSONL are exempt
  (no comment syntax, and the registries, goldens and corpus are all JSON),
  along with lockfiles, `LICENSE` itself, and the fuzz corpus, whose inputs are
  valuable precisely for being byte-exact. Verified in both directions: it passes
  the committed tree and fails, naming the file, on a tracked file without one.

- **CI had been red for thirteen consecutive runs on three unrelated causes.**
  Two are lints that only exist in a newer clippy than any local check runs:
  1.98 added `unused_async_trait_impl`, which fires sixteen times across the
  rmcp handler and transport impls, and it now sees `.ok().is_some_and(..)` on a
  `Result` as `.is_ok_and(..)`. The `is_ok_and` reading is simply better and is
  taken. The async one is declined once in `[workspace.lints.clippy]` rather
  than at sixteen impl blocks: two of the sites are generated by rmcp's
  `#[tool_handler]` / `#[prompt_handler]` macros and cannot be written any other
  way here, so taking the advice everywhere it *can* be taken would leave the
  handlers inconsistent with themselves and still not clean.

  The third is a portability defect in this branch's own notification harness,
  and it is the interesting one. The harness puts a directory of stub `gh` and
  `cargo` executables first on `PATH` — joined with `:`, which is not the
  Windows separator. On the Windows runners the stub directory therefore never
  went on `PATH` at all and the script reached the runner's real `gh` and
  `cargo`: four tests failed, and the other four were asserting against those
  real binaries. The step under test is a `run:` block on an `ubuntu-latest`
  job, so the eight that execute it are now `cfg(unix)` — a POSIX shell is the
  environment the script has, not an implementation detail of the test. The four
  that read the workflow rather than running it stay platform-independent, which
  is what a Windows contributor can still break.

- **`PAGE-003`'s exclusion said a trace cannot judge the clause; the same
  clause is judged at the next revision, by a check that needs nothing new.**
  `2025-11-25` entered "Invalid cursors SHOULD result in an error with code
  -32602" with an exclusion: *"whether a cursor is invalid is server-internal
  knowledge; a trace cannot distinguish a server accepting a stale-but-valid
  cursor from one silently tolerating an invalid one."* True of the general
  case, and written as a verdict on the clause. `2026-07-28` entered the
  identical quote as PAGE-011 with a check, which finds the narrow case the
  sentence itself excludes: a cursor with **no issuance anywhere in the
  session**, which a recording decides on its own. Nothing went back.

  `corpus/violations/page-002-cursor-never-issued.jsonl` had been in the corpus
  the whole time — a fabricated cursor answered with a result — and the shipped
  revision reported nothing about the server half of it. The check moves out of
  the draft-gated module (where the 2025 registry could not reach it) beside the
  other pagination checks, PAGE-003 is judged, and a second trace evidences the
  pass path: the same fabricated cursor, answered with `-32602`. The client's
  clause is falsified and the server's is evidenced by one exchange, which is
  what two parties to one event looks like.

  `2025-11-25` now judges 55 of its 142 clauses, up from 54, with 87 exclusions
  rather than 88.

- **The corpus README argued the golden split with six numbers and all six were
  wrong.** It said 53 shipped goldens and 79 draft ones (57 and 80), 88 and 148
  ledger rows (87 and 147), 28 and 67 distinct not-observed sets (29 and 69) —
  drift from several changes, none of which had reason to look there. The
  README's own coverage block is generated and the book's table gained a gate
  the day before; this was the third document stating counts the data owns and
  the only one with nothing watching it. The numbers are now a table, and
  `xtask::coverage::corpus` verifies every cell against the corpus on each
  `cargo xtask ci`.

- **A test that waited on server output hung forever instead of failing.**
  Every read in the binary tests waits on a line the server is supposed to
  produce, and each was an unbounded `read_line`, so the moment the server
  stopped producing it the test stopped too. `cargo test` has no per-test
  timeout: the symptom is not a red test but a CI job that spends its whole
  budget blocked, with nothing in the log saying on what.

  The mutation gate surfaced it and could not name it. Flipping
  `HttpSecurityPolicy::validates_nothing` to `false` removes the startup
  warning, which
  `disabling_host_validation_warns_after_the_readiness_line` exists to assert;
  it should have failed in milliseconds. Measured, it blocked indefinitely
  (killed at 45s), and cargo-mutants could only report a 183-second `TIMEOUT` —
  the one outcome that says nothing about whether a test noticed.

  Reads are now bounded by a shared `tests/common` helper that reads on a worker
  thread, mirroring `xtask::conformance::await_readiness_line`, which had this
  right already. Same mutation, same 30-second bound as the conformance task:
  `no warning line within 30s`, naming the line that never came. Applied to all
  eleven pipe reads across `cli.rs` and `stateless_stdio.rs` — a stalled
  subscription or an unanswered request is exactly what those tests exist to
  catch — and the four raw HTTP exchanges now carry a read timeout for the same
  reason.

- **Seven capability clauses reported *pass* on sessions that could not have
  declared anything.** `support::server_capability` is a tri-state: the trace
  declared the capability, the trace withheld it, or the trace carries no
  `initialize` result and so has no declaration surface to read at all. Its own
  doc said the third case means "judgment must abstain". Eight of its nine
  callers discarded it — six wrote `!= Some(false)`, one `== Some(false)` —
  which reads a missing handshake as a declaration and reports a green row.

  `corpus/violations/life-001-first-message-not-initialize.jsonl` is two events
  long, answers `tools/list`, and never handshakes. TOOL-001 ("Servers that
  support tools MUST declare the `tools` capability") and LIFE-009 ("every
  capability-gated message must ride on a declared capability") both reported
  **pass** on it, and the committed golden had blessed both. Pointed at a real
  captured `2026-07-28` session under the default registry — a revision with no
  `initialize` at all — six such clauses passed at once.

  The tri-state is now an enum with a named `Unknowable` arm and, deliberately,
  no `PartialEq`: `!= Some(false)` no longer compiles, and reading a
  `Declaration` means answering all three arms. All seven checks abstain, so the
  rows are *not observed*. The area tests could not have caught this — they
  assert `findings.is_empty()`, and an abstention and a pass are alike in having
  no findings; `negotiation`'s `abstains_when_negotiation_is_invisible` asserted
  exactly that and passed throughout. The new tests assert the **subject count**,
  which is the only thing that tells the two apart, and they cover all seven
  checks across all three arms.

- **A server with `Host`/`Origin` validation turned off said nothing about
  it.** The security model's stated control for the DNS-rebinding class is that
  disabling validation "requires the self-describing `--dangerously-allow-any-host`
  flag". That name lives in the operator's command line and appeared in nothing
  the running process wrote: a server started that way logged one
  `listening on <addr>` line, exactly like a server with the protection on, so a
  log could not be audited for it and a deployment could not be told apart from
  a safe one after the fact.

  It now warns on stderr, naming the flag and the class it reopens — *after* the
  readiness line, never before, because `xtask::conformance` reads exactly one
  line and requires it to be `listening on <addr>`, and a warning that broke
  process startup would be a poor way to improve safety. The predicate is
  derived from the policy actually installed (`HttpSecurityPolicy::
  validates_nothing`) rather than from the flag, so the warning cannot describe a
  policy other than the one in force. Two binary tests pin both halves: the
  warning follows readiness when the flag is set, and the default server prints
  no warning at all — one that fired always would be one nobody reads.

- **The notification harness shared one temporary directory across concurrent
  test processes.** `cargo mutants` runs many `cargo test` processes at once,
  and the sandbox each notification test builds was named for the test alone —
  so every one of those processes used the same directory, and each sandbox's
  `remove_dir_all` deleted a sibling's stubs mid-run. The symptom was the
  mutation gate's *baseline* failing, four tests panicking inside the harness
  rather than a mutant surviving, which is a confusing place to start reading.
  The name now carries the process id and a counter. Introduced and caught
  within this release; recorded because "shared names are shared state" is the
  same lesson the tap's writer task exists for.

- **The reference host reported why it stopped in Rust's words, not a
  reader's.** A run that ended other than cleanly printed the `StopReason`
  variant with `{:?}` — `mcp-reference-host: ErrorBudgetExhausted after 10
  turn(s), 1 error(s)` — which names the condition and no remedy. The default
  plan tolerates zero errors, and this workspace's own everything-server
  publishes `test_error_handling`, a tool whose entire job is to return one, so
  pointing the host at the server it was built to exercise *always* ends that
  way. Correct, and unhelpful: the flag that changes it is `--error-budget`, and
  nothing said so.

  Each stop reason is now a sentence naming the flag and the number behind it —
  `1 error(s) exceeds the --error-budget of 0. Raise --error-budget to run past
  them …`. The match is exhaustive on purpose, so a new stop reason must be
  given words rather than falling into a wildcard that prints the variant name
  again. Exit codes are unchanged; the run really did not complete.

  Following that advice then reveals the next bound, which the same change makes
  legible: `stopped at the --turn-limit of 16 with calls still planned`. The
  generic plan's cap of 16 is sized for the suite's scenarios, which publish one
  tool each, while the everything-server publishes eighteen — `cargo xtask
  draft-capture` has always passed 32 for exactly this reason, with a comment
  saying so, but `--help` never mentioned the default or why a sweep needs more.
  It does now.

- **The registry's strongest claim had no gate, and was false in two places.**
  Rule 1 of §What enters the registry reads *"Every MUST / MUST NOT on an
  in-scope page enters … No exceptions: that is the SEP-2484 floor."*
  `spec-drift` verifies that every quote the registry holds is still present in
  the published text, and that the page list and the cited pages agree — neither
  of which can see a clause the registry never had. A page could gain a MUST and
  the run would stay green: every committed quote still verifies, the page set
  still agrees. The per-page fingerprint the gate prints would have shown the
  page changed, but it is printed and never compared.

  Checking the rule by hand found two clauses at `2025-11-25` with no entry, both
  restating an obligation the registry already held under another page's id and
  neither entered on its own page — the same shape as TRAN-049, which exists
  precisely because it restates TRAN-024:

  - **BASE-082**, `basic#schema-dialect`: *"Supported dialects: Implementations
    MUST support at least 2020-12 and SHOULD document which additional dialects
    they support"* — restating BASE-013 and BASE-016 as the section's third
    numbered rule, and unconditionally where BASE-013 scopes itself to schemas
    with no explicit `$schema`. Excluded for BASE-013's reason.
  - **LIFE-018**, `basic/lifecycle#version-negotiation`: the `<Note>` restating
    TRAN-017's `MCP-Protocol-Version` header rule. A trace can judge it, so it
    carries TRAN-017's check rather than an exclusion.

  `2025-11-25` is now 142 entries, 54 judged.

  **And the rule is a gate.** Each revision's `sources.json` gains a
  `must_census` — how many MUST-family keyword instances each page's prose
  carries — which `spec-drift` recounts against the published text. It is
  deliberately a count and not a clause matcher: segmenting prose into clauses is
  hard enough that `tools/extract-clauses.py` records two of its rules as
  "learned by the check failing first", and a completeness gate that cries wolf
  is worse than none. A count is coarse and exact. A reworded clause keeps it —
  the subscriptions reshuffle above would not have fired it — while a clause
  added or removed moves it, which is the event nobody was watching for. Red is
  a re-decide in the deferral ledger's sense: read the page, enter or retire the
  clause, update the number in the same commit.

- **The subscriptions page moved under two clauses, and the drift gate caught
  it on its first live run.** `SUBS-005` and `SUBS-006` quoted `2026-07-28`'s
  §Cancellation and §Graceful Closure as *"send the empty `subscriptions/listen`
  response"* and *"respond … with an empty result"*. Upstream now reads *"a
  successful response"* and *"a completion result"*, and has added the sentence
  that says what that means: *"The result carries no method-specific data beyond
  the standard result fields and subscription metadata."*

  Both quotes are refreshed, and the refresh was used as ADR-0010 intends — as
  the moment to ask whether the *requirement* moved or only the words. It did
  not. The check already permitted exactly `resultType` and `_meta` and flagged
  anything else, so the new prose states outright what "empty" had been left to
  imply. What the check deliberately does **not** now enforce is
  `resultType: "complete"`: that value appears only in the page's example, and a
  constraint shown in an example with no RFC 2119 keyword is not one this
  registry enters (03-conformance-strategy §What enters the registry, rule 3).
  The reasoning is recorded on the check rather than in a commit message,
  because the next person to read the clause will read the check.

  The check's own words followed the page: `graceful-close-result-empty` became
  `graceful-close-result-shape`, and a finding that read *"a graceful closure's
  result is empty"* now says what the specification says. Leaving a stable
  identifier and a user-facing sentence built on a word the spec has stopped
  using is the drift this gate exists to catch, one level in from the quote.

- **The claims-expiry notification had never run in anger, and would have
  failed silently if it were wrong.** ADR-0010's amendment ends the weekly gates
  in shell that opens, comments on, and closes a tracking issue. It was checked
  once by hand against a `gh` stub that was never committed — a claim that was
  true once with nothing re-reading it, which is the shape this ADR exists to
  kill. Worse, the steps run inside a job that is already red (`if: failure()`),
  so a wrong `gh` invocation would add one more red step to a run whose colour
  was never going to change, and the only symptom would be an issue that never
  appears. Nobody watches for the absence of a notification.

  `xtask::notification` now lifts each step's `run:` block out of
  `scheduled.yml` — read from the YAML, so it cannot drift from what CI runs —
  and executes it under stubbed `gh` and `cargo` over every branch: rows
  expired, a red ledger with no expired row, a drift failure, a moved pin, an
  issue that already exists, an unrelated open issue that must not absorb the
  notification, and the green close. Renaming a step fails the tests rather than
  leaving them passing over nothing. Four deliberate breakages of the workflow
  shell — a de-duplication query matching any title, the row loop dropping its
  ids, the drift section always emitted, `set -euo pipefail` removed — each
  turned it red.

  And each step now states what it did on `$GITHUB_STEP_SUMMARY`, so a
  notification that did not happen is visible on the run page instead of only in
  an issue tracker nobody is diffing.

  Whether the real `gh` accepts these exact flags is the one thing no test can
  settle, so the workflow gains a way to ask cheaply: `workflow_dispatch` takes
  an `only` input, and `claims` runs the claims-expire job by itself — skipping
  the mutation sweep, fuzzing, the cross-architecture matrix and the benchmarks.
  Minutes rather than hours, which is the difference between a check somebody
  can repeat and one nobody will. A test asserts every other job carries the
  guard, so a job added later cannot quietly put the full sweep back into it.

  **And then it was run, both halves.** A ledger row was expired on a branch and
  the job dispatched: red, and
  [#42](https://github.com/tomtom215/mcp-conformance/issues/42) was opened by
  `github-actions[bot]`, naming the expired row and its date, tabulating all
  three gate outcomes, and republishing none of the fetched specification text.
  The row was restored and the job dispatched again: green, and the same run
  closed #42. Thirty seconds each, nine jobs skipped. The notification is no
  longer a claim.

  **The rehearsal found a real drift, which is the better result** — see the
  subscriptions entry above. The red run's issue named *two* failing gates
  rather than the one that had been arranged, which is the `if: always()` half
  of this change working: before it, a red ledger skipped the drift gate
  entirely, so the moved quotes would have waited for a week when the ledger
  happened to be clean.

- **`--strict` exited 1 under a report whose last line said `pass-with-warnings`,
  and nothing connected the two.** The flag promotes SHOULD-level findings to
  failures, which is an invocation policy rather than a fact about the trace, so
  it deliberately does not rewrite the report's `verdict:` line — a golden report
  must not depend on how the CLI was called. What was missing was the sentence
  saying so, leaving a CI log that ends in a pass and a build that went red.
  There is now a note on stderr, printed only when `--strict` actually promoted
  something. stdout is unchanged in every case, which a test pins: it is the
  report, including the JSON and JUnit a machine reads.

- **The two commonest ways a first trace fails to parse said nothing a reader
  could act on.** A UTF-8 byte-order mark — what PowerShell's `Out-File` and
  `Set-Content` have both written by default — made line 1 fail with serde's
  `expected value at line 1 column 1`. That is true, and the three bytes it
  points at are invisible in every editor that wrote them; `jq` and
  `python -m json.tool` will both insist the file is fine. A pretty-printed
  document failed with `EOF while parsing an object at line 1 column 1`, which
  describes a fragment rather than the file, for what is really one sentence:
  this is JSON, and the reader wants JSON Lines.

  Both now name the problem and the fix — *strip those three bytes*, or
  `jq -c '.[]' <file>` for an array and `jq -c . <file>` for one object. The
  JSON-document check runs only after a line has already failed, so a valid
  trace never pays for it.

  It is narrow on purpose, and an existing test drew the line. One valid record
  followed by a stray newline also parses as a single JSON value, because JSON
  permits trailing whitespace — calling that "a JSON document, not JSON Lines"
  would trade a true diagnosis for a false one, so the check additionally
  requires the value to be an array or to span more than one line. A one-line
  object that simply is not a trace event keeps serde's message, which names
  the field it was missing.

  *Not breaking, though a tool says otherwise, and the reasoning is worth
  keeping.* The two diagnoses arrive as new `TraceParseError` variants —
  `ByteOrderMark` and `NotJsonLines` — inserted before `NonMonotonicSeq`, which
  moves that variant's implicit discriminant from 4 to 6.
  `cargo-semver-checks` flags this as a major break
  (`enum_no_repr_variant_discriminant_changed`), on the grounds that a
  downstream `as isize` cast would change value. No such cast can exist here:
  Rust permits `as` only on field-less enums, and every variant of this one but
  `ByteOrderMark` carries data. The enum is also `#[non_exhaustive]`, so adding
  variants was already permitted. Recorded rather than silently dismissed,
  because the next reader of that lint deserves the argument and not just the
  verdict.

- **A recording of one revision judged against another's registry produced
  confident, wrong findings and said nothing about why.** The default registry
  is `2025-11-25`. Point `validate` at a conforming `2026-07-28` stateless
  session without naming a revision and it fails `LIFE-001` — the session did
  not open with `initialize`, which `2026-07-28` removes (SEP-2575) — and
  `BASE-003`, for reusing request ids after their responses, which
  `2026-07-28` permits. Each finding quotes the spec verbatim, and each is a
  correct answer to a question nobody meant to ask. Every trace in
  `corpus/draft/` is that trace, and as `2026-07-28` becomes the revision people
  record, it becomes the first thing a new user sees.

  A trace states its own revision: the `initialize` handshake carries it from
  both ends, a stateless session carries it in every request's `_meta`, and the
  Streamable HTTP transport carries it in a header. The report now reads that
  and says so — above the rows and again under the verdict, because a note that
  scrolls past a hundred findings is a note nobody reads:

  ```text
    NOTE  this session declares protocol revision 2026-07-28, not 2025-11-25.
          Every outcome here judges it against rules it was not playing by;
          re-run with `--revision 2026-07-28` to judge it against its own.
  ```

  `Report.revision_mismatch` (and `MultiReport`'s, worded for a run that chose
  its own revisions) carries the same fact to JSON consumers, and is absent
  whenever there is nothing to say — so every committed golden is unchanged.

  **It is quiet on purpose, and the corpus is what taught it to be.** A session
  that proposed one revision and negotiated another has touched both, so judging
  it against either draws no note. A session that declares nothing draws none:
  warning from an absence is the vacuous reasoning this validator refuses
  everywhere else. A version the other end *refused* declares nothing either —
  the first draft of this flagged `tran-074`, whose client asks for
  `1900-01-01` and is told no, and `vers-008`, whose legacy `initialize` reaches
  a server that no longer has one; both are sessions of no revision at all, and
  `TRAN-074` and `VERS-008` are the clauses with something to say about them.
  And only revisions this build ships a registry for count, because
  *re-run with `--revision X`* is worthless advice when there is no `X`.

- **The book's per-revision table had gone stale, and nothing could have said
  so.** `book/src/revisions.md` still read `52 | 124` judged and `88 | 148`
  excluded after the change above moved two clauses out of exclusion. The
  README's equivalent could not drift — `cargo xtask coverage` generates it —
  and the `draft-coverage` gate reads verdict tuples and "N of the M judgeable
  clauses" claims, neither of which matches a table cell. So the one table in
  the repository stating the registries' shape in a human's own words was the
  one nothing checked. `cargo xtask coverage --check` now verifies all six of
  its numeric cells against the registries, naming each disagreement and its
  revision. It verifies rather than generates: the wording, the ordering and
  the prose rows stay the author's, and only the numbers are the registry's.

- **The `Accept` clauses were enforced against request forms they do not bind,
  and under-enforced against the one they do — because the recording did not
  say which HTTP method an exchange was.** Streamable HTTP gives a client three
  request forms with three different obligations: a `POST` MUST offer both
  `application/json` and `text/event-stream` (`TRAN-025`, and `TRAN-057` at
  `2026-07-28`), a `GET` opening a standalone stream MUST offer
  `text/event-stream` (`TRAN-039`), and a session-terminating `DELETE` owes an
  `Accept` header nothing at all — `basic/transports` §Session Management asks
  only that it name the session. A recorded `kind: http` event carried headers
  and status but not the verb, so one check enforced the *intersection* of the
  first two obligations across the *union* of all three forms.

  That is wrong in both directions at once, and both halves reproduce with this
  workspace's own components:

  - Point `mcp-reference-host` at `mcp-everything-server` over HTTP and validate
    the tap. The session ends the way rmcp's client ends every session — a
    `DELETE` carrying reqwest's default `Accept: */*` — and the report came back
    `verdict: fail` with **two MUST-level failures against a client that had
    violated nothing**. Neither clause binds a `DELETE`.
  - Hand a POST whose `Accept` reads `text/event-stream` and nothing else. That
    is the verbatim violation `TRAN-025` names, and it was reported **`pass`**,
    because the intersection could only demand what both clauses had in common.

  A false MUST failure against a conforming implementation and a vacuous pass
  over a real violation are the two ways a conformance verdict stops being worth
  anything, and one missing field produced both.

  `EventBody::Http` now carries the request `method` (optional, uppercase-
  normalized on read, omitted from serialization when absent — so response
  events and every trace written before this are byte-identical). The tap
  records it; it already had the value in hand and used it to detect teardown.
  *Breaking (pre-1.0):* a pattern that destructures `EventBody::Http` without a
  `..` rest no longer compiles. Trace documents are unaffected in both
  directions — a trace written before this parses unchanged, and one written
  after parses on an older build, which drops the field it does not know.
  The single check is replaced by two, each judging exactly the requests its
  clause binds, and **an exchange whose method the capture did not record is
  judged by neither** — a recording that cannot tell a POST from a DELETE can
  neither convict on a POST-only MUST nor be credited with passing one, so the
  clause reports *not observed*. That is the same rule this validator applies to
  every other subject a trace does not carry, and it is why
  `corpus/good/http-session.jsonl` now runs all three request forms: the
  teardown `DELETE` in it is a regression guard.

  **Six exclusions rested on "the request method is not captured", and two of
  them were only ever excluded for that reason.** `TRAN-049` and `TRAN-056` —
  *the client MUST use HTTP POST to send JSON-RPC messages*, in both revisions'
  words — are now judged by `transport.client-messages-use-post`, which reads
  the verb of the request each client message rode. The `2026-07-28` registry
  moves to **125 judged / 147 excluded**, and the five captures evidence 114 of
  them. The other four exclusions keep their outcome and lose the stale premise:
  `TRAN-024`/`TRAN-055` add that each message ride a *new* POST, which is
  connection framing a trace summarizes rather than reproduces, and
  `TRAN-046`/`TRAN-048` are conditional on client intent, which no recording
  shows.

  This is the third capture-fidelity defect on this surface — after the tap
  keying every exchange on a session id, and its header allowlist predating
  SEP-2243 — and `corpus/README.md` records it beside the other two rather than
  fixing it quietly. The class is worth naming as often as it appears: **a check
  is only as honest as the recording it reads, and a capture path that silently
  drops evidence manufactures findings against conforming implementations.**

- **The recording now carries a cancellation and a trace context, closing three
  clauses no capture reached.** `BASE-040`, `TRAN-123` and `TRAN-124` had
  nothing to judge in any committed session, because the reference host never
  cancelled anything and never propagated a trace context. Two new flags —
  `--cancel` and `--traceparent` — put both in the capture's definition, taking
  capture coverage from 110 clauses to 113. With the request-method fix below
  it stands at **114 of the 125 judgeable clauses**.

  *Breaking (pre-1.0):* `RunPlan` gains `trace_parent: Option<String>`, the
  second of the two fields this release adds to it. As with `log_level` above,
  there is no `Default` to fall back on, so a struct literal must name it;
  `None` sends no trace context, which is the 0.4.0 behaviour. The value is
  supplied rather than generated on purpose — a client propagates the trace
  context its caller handed it, and a host minting a fresh id per run would make
  every recording of the same session differ.

  The cancellation is the interesting half. Both clauses are MUST NOTs, and a
  MUST NOT is never witnessed by an absence: what the recording has to carry is
  a cancellation followed by a message the server was still *allowed* to send.
  The cancelled request is one the server has already answered, which is a
  choice rather than a convenience — a byte-pinned golden cannot contain a
  race, and cancelling an outstanding request is one, so the same session would
  record two different traces on two runs. A late cancel is real client
  behaviour, it names a real request, and it puts the server under exactly the
  obligation the clause states.

  **Three of the remaining eleven are now known to be unreachable this way, and
  saying so is the result.** `VERS-004` judges the shape of an extension
  identifier, so a capture would have to declare an extension this host does not
  implement — lighting up a check by claiming a capability is the vacuous
  evidence the corpus exists to avoid. `MRTR-024` is a server re-asking after a
  client's shortfall, and a retry omitting requested input is the client
  violation `MRTR-015` names: driving it would make the reference host
  non-conforming, which is the one thing this capture may not be. `TRAN-070`
  needs a response stream to close mid-session and the server's tap records no
  lifecycle events at all, so it is a recording gap rather than a session gap.
  All three are evidenced by authored traces instead, where the fault belongs.

- **The fuzz build left 71 of the validator's checks uncompiled, including the
  ones its newest target exists to reach.** `fuzz/Cargo.toml` took both engine
  crates without `draft-2026-07-28`, so every target fuzzed the `2025-11-25`
  surface only — and `registry_set_multi`, whose whole subject is
  multi-revision judgment, was fuzzing a build that answers `unsupported` for
  every clause of the larger registry. Compounding the previous entry: the
  target nothing ran would not have reached much had it run.

  Both crates now carry the feature (`default-features = false` on the
  validator still drops `cli`, which is what it was there for). Verified by
  running it: `capabilities.resources-declared` appears in the fuzzer's own
  recommended dictionary, which it could not have found before, and all four
  targets survive ~10 million runs between them with no crash. `fuzz/Cargo.lock`
  was still pinning the workspace crates at `0.3.0` and refreshes to `0.4.0`
  here.

- **The weekly drift gate verified 140 of the registry's 412 quotes and said it
  had covered both revisions.** `xtask`'s `draft-2026-07-28` feature was
  off by default, copying the library crates — where the opt-in is right,
  because a published build should not judge against a revision its consumers
  did not ask for. `xtask` publishes nothing, and every document spells the
  command `cargo xtask spec-drift`, which is exactly how the scheduled workflow
  runs it. So the `2026-07-28` registry — 272 entries, the larger and newer of
  the two — was skipped every week since it was extracted, and the job went
  green.

  Its summary line then rounded the gap away: `140 quote(s) across 2
  revision(s) verified`, having read one. It counted the revisions it *looped
  over*, not the ones it verified. A gate overstating its own coverage is the
  exact failure this gate exists to catch in other people's documents, so the
  line now counts what it verified and names what it did not — with the feature
  off it reads `140 quote(s) across 1 revision(s) … 1 NOT verified`.

  `cargo xtask draft-capture` was failing outright for the same reason, and
  failing late: it spawned the server, drove a full session, sent nine probes,
  and then refused to judge any of it because the build could not describe the
  revision. Exit 1, from the only command any document names.

  The `cargo xtask` alias carries the feature now, so every documented command
  gets it: `cargo xtask spec-drift` verifies 412 quotes across both revisions,
  0 drifted, and `cargo xtask draft-capture` records and judges. This is **not**
  the M5 item that drops the gate from the *shipped* crates — those keep their
  opt-in.

  The alias rather than a package default, and the difference is not cosmetic:
  `cargo test --workspace` unifies features across members, so making it an
  xtask default pulled the draft surface into the **default-features** test leg
  — 4 draft-gated golden tests running where they should not, and the
  three-mode matrix collapsed to two. That was the first attempt at this fix,
  caught by counting what the default leg actually ran. The alias reaches the
  tasks and nothing else.

- **`cargo xtask ci` compiled less strictly than the CI it reproduces.** `ci.yml`
  sets `RUSTFLAGS: -D warnings` for every job; the local task set it on the
  rustdoc steps only, so its clippy and test steps were the one place a rustc
  warning was not fatal. It cost three red runs on this branch: an `unused_mut`
  only default features could see was a warning under a local `cargo test` and a
  hard error in CI. Clippy's own `-D warnings` happened to catch that one
  because it walks `--all-targets`; a warning raised only while building tests
  would not have been caught at all. Both step groups now carry the flag.

- **`cargo xtask mutants` silently skipped untracked source files.** It scopes
  itself with `git diff origin/main`, which cannot see a file git has never
  been told about — so a new module written and not yet added was never
  mutated, and the gate reported green over code it had not tested. CI is
  unaffected: it runs on a checked-out branch where everything is committed,
  which is precisely what makes the local run the one that can quietly differ
  from the gate it claims to reproduce. It now names any untracked `.rs` file
  under `crates/` and says they will not be mutated. Found by using it: this
  branch's own `judgeable.rs` was skipped, and adding it took the run from 18
  mutants to 48.

- **Push and pull-request CI ran four of the offline gates, not all of them.**
  `ci.yml`'s `doc` job wrote out its own list — `coverage --check`,
  `file-sizes`, `docs-links`, `version-sync` — while `changelog-links` and
  `draft-coverage --check` ran only inside `cargo xtask ci`, which no push or
  pull-request workflow invokes. `xtask ci` runs at *release* time. So the gate
  whose entire purpose is stopping published numbers from drifting did not run
  on the change that publishes them; it would have caught the drift after it
  merged, at the tag.

  There is now one list and it lives in `xtask`: `cargo xtask gates` runs every
  gate that needs nothing but a stable toolchain and the checked-out tree, the
  workflow runs that one command, and `cargo xtask ci` calls the same function.
  `deferrals --check` stays deliberately off it —
  [ADR-0010](docs/plan/decisions/0010-deferral-ledger-and-scheduled-reverification.md)
  puts that on the schedule so an expiry pages a maintainer instead of blocking
  unrelated work.

- **A book chapter that `SUMMARY.md` does not list is silently never
  rendered.** mdBook builds it, exits 0, and publishes nothing; the file reads
  as shipped to everyone except its readers. `docs-links` now asks the converse
  of its usual question — not only "does every link resolve" but "is every
  chapter reached" — so a chapter written and forgotten fails the gate that
  already owns the documentation graph.

- **A registry area document that nobody adds to the embed list is silently
  dropped.** `include_str!` catches the other direction at compile time, but
  adding an area `.json` and forgetting the `const` makes the registry quietly
  *smaller*: the clauses are not judged, the generated coverage table
  regenerates to the lower number, and `spec-drift` only verifies quotes that
  are in the registry. Nothing downstream could tell an area that was never
  entered from one entered and dropped — the single hazard in extraction that
  understates the work rather than overstating it. A test now requires every
  document carrying a `requirements` member to be embedded, recognising an area
  by its shape so `sources.json` is excluded by what it is rather than by a
  second hand-kept list.

- **A fuzz target existed for three weeks and never ran.**
  `fuzz/fuzz_targets/registry_set_multi.rs` was written on 2026-07-27 to cover
  what its own commit called "the only engine path whose *shape* is
  attacker-influenced" — a `--registry-set` document decides how many revisions
  exist, which requirements apply to which, and therefore how the per-clause
  rows align — and it landed complete, with a `[[bin]]` entry and a seed corpus.
  The weekly job's target list was written out by hand as
  `trace_parse canonical_json registry_parse`, and nothing extended it. The job
  stayed green, and its display name enumerated the same three, so the omission
  read as a decision.

  This is the shape of the `cargo xtask bless` defect above, in a different
  place: a job doing a fraction of its job and reporting success. Both ends are
  now derived rather than written. The workflow takes its list from
  `cargo fuzz list` and fails loudly if that names nothing, so what is declared
  is what runs; `cargo xtask fuzz-targets` checks that every target source is
  declared as a `[[bin]]`, so what exists is what is declared. A target that
  exists is a target that runs, and neither half is a list anyone maintains.

- **An empty trace validated to `verdict: pass` and exit `0`.** Every number in
  that report was true — nothing was judged, so there were no findings — and
  the conclusion a CI job draws from it is false, because the overwhelmingly
  likely cause of an empty trace is that the capture step broke. This project
  has been bitten by precisely that: the server tap keyed on a session ID
  `2026-07-28` had removed and dropped every exchange, leaving "an empty trace
  directory, indistinguishable from a server nobody talked to".

  The CLI now declines, with exit `2` — asking for a verdict on a session that
  was never recorded is a mistake in the asking, and the library still answers
  for anyone who wants the empty report. The condition is *no clause judged*
  rather than *no bytes*, so a recording carrying only a transport opening and
  closing is caught too, and it cannot fire on a real session because any
  message at all judges the envelope clauses. Two other ways to judge nothing
  are deliberately excluded: a registry naming checks this build lacks reports
  `unsupported` and already exits non-zero saying which, and a registry of
  nothing but exclusions has no judgeable clause for any trace to reach. Both
  are properties of the registry, and blaming the recording for them would be a
  wrong diagnosis dressed as a helpful one — the existing CLI suite caught that
  false positive on the first draft of this guard.

- **`BASE-010` and `BASE-047` could report `fail` or `not observed` and never
  `pass`.** "Result responses MUST include a `result` field" is judged by
  `base.result-field`, which counted a message as a subject only when the
  classifier had already rejected it. A well-formed result response is
  classified `Result`, so it was skipped — and a session carrying dozens of them
  reported the clause *not observed*, whose stated meaning is "the session
  carried none of the traffic this clause binds to". That was plainly untrue,
  and it is the inverse of the usual failure: the tool understating what it had
  judged rather than overstating it.

  Result responses are subjects now. Error responses still are not, because the
  clause binds *result* responses and an error legitimately carries no `result`
  member, and no finding changed — only which rows can reach `pass`. Capture
  coverage rose by one clause, 109 to 110, without a trace being written, and 108 committed goldens flipped a row from `not-observed` to
  `pass`, every one of them `BASE-010` or `BASE-047` and nothing else.

- **Fourteen judged clauses had a trace that killed their check and none that
  passed it.** `golden.rs` already required every check to have a violation
  trace and to find subjects somewhere. A check that fires on *everything* it
  examines satisfies both: its violation trace kills it, its subject count is
  non-zero, and no conforming trace ever exercises it. Nothing proved such a
  check accepts a conforming session — which is what the corpus's shape makes
  likely, since at `2026-07-28` there are 72 authored violation traces against 2
  authored conforming ones. A violation trace is one message and one clause; a
  conforming trace has to carry a whole plausible session, so violations
  accumulate and passes do not.

  `pass_coverage.rs` measures it: every judged clause with no `pass` on any
  committed golden, against a ledger that says why, exact in both directions —
  a clause that loses its passing evidence must be added, one that gains it must
  be retired. It found `BASE-010`/`BASE-047` above on its first run.

  `stdio-feature-session.jsonl` then closed the shipped revision's whole debt:
  it now carries a well-formed `params._meta` key (`BASE-019`/`BASE-020`) and a
  `tools/call` returning an embedded resource against a declared `resources`
  capability (`TOOL-009`).

  The two conforming `2026-07-28` traces closed six of the eleven rows the
  measurement opened there. `streamable-http-session.jsonl` gained a correctly
  prefixed extension identifier (`VERS-004`), a paginated `tools/list` whose
  pages agree on `cacheScope` (`CACH-015`/`CACH-016`), and an `x-mcp-header`
  annotation on an integer property with a value inside the IEEE 754 safe range
  (`TOOL-034`); `stateless-session.jsonl` gained two calls in flight, a
  cancellation for one, and the server answering only the other (`TRAN-124`).

  The two MUST NOTs among them are the interesting ones, because a recording
  cannot show an absent message. `TRAN-070` and `TRAN-124` are only witnessed by
  a session that carries a *permitted* message where the forbidden one would be
  — which is why the HTTP trace now fetches its continuation page after a
  `transport-close` (ordinary on Streamable HTTP, where every POST gets its own
  stream) rather than ending there.

  The ledger is now **empty**: every judged clause at both revisions has a
  committed trace that passes it. Closing the last five turned up the shape
  worth remembering — for four of them the conforming case cannot be a
  conforming trace, so its evidence lives in a violation trace, which is not a
  compromise but the only place the clause's antecedent occurs:

  - `MRTR-024` (a server re-asking after a shortfall) needs a client that fell
    short, which is `mrtr-015`'s own violation. The trace now runs one message
    further, to the answer the clause is actually about.
  - `PROM-017` (audio encoding) rides on `prom-012`, where a server serves
    prompts it never declared — wrongly, but with well-formed content.
  - `DISC-002`/`TRAN-128` (a dual-era client that probes first) can only be
    witnessed against a server that refused the probe: that is `disc-001`, whose
    client now falls back to `initialize` after the refusal.
  - `TRAN-096` (a server rejecting an unencodable `Mcp-Param-{Name}`) needs a
    client that sent one, so `tran-077-param-header-value-rejected.jsonl` is the
    rejection counterpart of the accept-it violation — same fault, answered the
    way the rule requires.

  The empty list stays in place rather than being deleted. A row appearing again
  means a check was added without a conforming trace, or one lost the trace that
  proved it accepts conforming input.

- **`*differs` marked every row of a multi-revision report, and its doc comment
  called those "the rows a migration review wants to look at first".** With the
  registries extracted per revision rather than sharing entries — the reason
  `2025-11-25`'s BASE-003 (no reuse within a session) and `2026-07-28`'s
  BASE-045 (no reuse *while in flight*) are two clauses and not one — the ID
  spaces are disjoint, so all 412 rows are `absent` on one side and all 412
  differ. A marker that fires on everything points at nothing. The predicate is
  correct and unchanged; the documentation now says what it does and does not
  discriminate here, and what to read instead (`pass` then `absent` is a clause
  the migration removes; `absent` then `pass` one it adds). A test asserts the
  registries share no clause, so if that ever stops being true the marker
  becomes meaningful again and the docs get revisited.

- **The multi-revision summary line named six of the seven outcomes, so it
  reported more conformance than it had measured.** `validate --revision`
  printed `23 pass, 0 fail, 0 warn, 88 excluded, 0 unsupported, 14 not
  applicable` and stopped — `not observed` was missing. The counts therefore
  accounted for 125 of the `2025-11-25` registry's 140 clauses, and the same
  run's JSON reported `"not_observed": 15` for the same trace: two output
  formats of one tool disagreeing about what had been judged, with the human
  one overstating it. The `2026-07-28` registry is where it bit hardest,
  because `--revision` is the only CLI path to that revision: every draft
  report read `77 pass, 0 fail … 0 not applicable` while 47 clauses had carried
  no subject matter at all. That is precisely the vacuous accounting
  [ADR-0012](docs/plan/decisions/0012-not-observed-outcome.md) added the
  outcome to prevent, reappearing in the one renderer the fix did not reach.

  The single-revision line carried a comment claiming "every outcome is named,
  so the counts sum to the registry's size", and that claim was load-bearing —
  but it was enforced by a reader doing the arithmetic, and the second renderer
  was written without it. Both lines are now formatted from one
  `Display for Totals` whose counts come from an **exhaustive destructuring** of
  the struct: a field added to `Totals` fails to compile until it is labelled,
  and both summary lines pick it up at once. A test reads the counts back out
  of the rendered text — not off the struct the renderer was handed — and
  asserts they sum to the rows printed, on each renderer; reintroducing the old
  hand-written line fails it.

- **The claim gate read seven documents and the first verdict in each cell, so
  the numbers it did not reach drifted and some it did reach went unread.** Two
  gaps, one cause — a gate that reports "every prose claim agrees" while
  covering less than a reader assumes:

  - **Scope.** `CLAIM_FILES` listed the READMEs and the `Unreleased` changelog.
    The planning documents state the same counts and were outside it, so the
    2026-08-17 sweep that corrected the pre-ADR-0012 vacuous-pass arithmetic
    stopped exactly at the gate's edge and the inflated pair survived in three
    of them — found only when a `CHANGELOG` entry quoted one and the gate
    rejected the quote. The boundary is now **living versus dated**, stated
    where the list is: living documents are checked (the READMEs,
    `CONTRIBUTING`, `Unreleased`, and `docs/plan/*.md` — 18 in all, named in the
    success line), dated ones are not, because `docs/reports/`, the ADRs under
    `docs/plan/decisions/`, and released changelog sections record what was true
    when they were written. A test walks each covered directory and fails naming
    any living document missing from the list, so the next one added cannot fall
    outside it silently.
  - **Depth.** The verdict parser took the first `pass` and the first `fail` in
    a table cell and stopped, so a cell holding two verdicts had its second one
    unchecked while the row counted as covered — and register row 1.5i states
    both servers' scores in a single sentence. It now reads every verdict in a
    cell, left to right, attaching each trailing `warn` / `not observed` /
    `excluded` to the verdict it follows.

  Widening a gate over documents that deliberately quote superseded numbers
  needs a way to say "this is history, not a claim", and the gate already had
  the idea: fenced blocks were skipped because sample CLI output is a specimen
  of the tool's format rather than an assertion about this corpus. That rule now
  applies to inline code too — **code is a specimen, prose is a claim** — which
  is why row 1.5i's record of what it used to say survives the widening intact
  instead of being edited out of the document to satisfy a checker.

- **The root README reported the draft-readiness score the suite superseded six
  weeks earlier.** It said the `2026-07-28` scenarios "pass 23/23" — the
  `alpha.9` figure. The 2026-08-18 pin bump to `alpha.11` separated the legs
  (**41 passing / 0 failing** stateless, 37 passing / 4 failing legacy) and the
  planning documents were updated; the most-read file in the repository was
  not, and nothing could tell, because `draft-readiness` ratchets the *baseline
  file* while every document quoting it kept the number by hand.

  So the readiness scores are now a checked shape too: `draft-coverage` parses
  "N passing / M failing" (and the informational count when a sentence gives
  one) and requires it to be a score `conformance/draft-readiness.json` records
  — either leg's or the whole run's. Same backtick rule as the other shapes, and
  it earns its keep immediately: the roadmap's first measurement and the
  register's superseded `alpha.9` result are *quotes*, and stay in the documents
  as quotes rather than being swept out to satisfy a checker. A superseded
  finding that gets deleted is a project that cannot show its work.

- **`cargo xtask bless` regenerated 53 of the 132 golden reports and exited 0.**
  It ran `cargo test -p mcp-trace-validator --test golden` with default
  features, but all three `draft::` golden tests are gated on
  `draft-2026-07-28`, which is not a default feature. Blessing therefore ran six
  tests, refreshed the shipped goldens, left all 79 draft ones stale, and
  reported success — a vacuous pass in the command whose whole job is
  regenerating goldens. CI's own all-features test leg did catch the resulting
  staleness, so nothing wrong shipped; what it caught was a failure `bless`
  could not fix. The task now passes `--all-features`, so all three `draft::`
  golden tests run.

- **Two deferral rows sat expired, and three published claims had rotted behind
  them.** `cargo xtask deferrals --check` is a weekly scheduled gate, not a PR
  gate (ADR-0010, deliberately — an expiry should not block unrelated work), and
  nobody acted on it: `rust-sdk-902-offer-clock` passed review-by on 2026-08-10
  and `suite-0-2-0-stable-pin-bump` on 2026-08-15. Both are re-decided against
  re-fetched evidence rather than re-dated blind, and the corrected claims are:

  - The ledger and [register row 2.4](docs/plan/01-ecosystem-context.md) said the
    npm `alpha` dist-tag "has been quiet since 2026-07-01". It was not: `alpha.10`
    published **2026-07-27, the day after that row was written**. This is
    [ADR-0010](docs/plan/decisions/0010-deferral-ledger-and-scheduled-reverification.md)'s
    own founding example recurring verbatim, so the row now states its
    observation window instead of predicting upstream quiet.
  - [07-ecosystem-engagement.md](docs/plan/07-ecosystem-engagement.md) called the
    `enumNames` fix ([rust-sdk#905](https://github.com/modelcontextprotocol/rust-sdk/pull/905))
    "maintainer-authored". GitHub shows the author carrying the **Contributor**
    badge, approved and merged by a **Member**. The engagement was still
    successful; the distinction is precisely the one risk R9 measures.
  - **R9 has not fired.** Its trigger is *two* substantive offers unanswered for
    60+ days. [rust-sdk#902](https://github.com/modelcontextprotocol/rust-sdk/issues/902)
    is unanswered at 68 days — open, zero comments, no assignee, no linked PR —
    but the same day's [#903](https://github.com/modelcontextprotocol/rust-sdk/issues/903)
    was answered and fixed in nine days. The count stands at one, so M4's DoD
    does not re-scope. Recorded in the risk register with the evidence.

- **The vacuous-pass arithmetic survived in the plan docs, because the gate that
  swept it does not reach them.** The 2026-08-17 correction fixed `123 and 124
  passes where the reports say 58 pass, 1 fail and 59 pass, 0 fail` in the
  CLAIM_FILES `cargo xtask draft-coverage --check` parses. It stopped exactly
  there: [register row 1.5i](docs/plan/01-ecosystem-context.md),
  [03-conformance-strategy.md](docs/plan/03-conformance-strategy.md) and
  [06-roadmap.md](docs/plan/06-roadmap.md) are outside that set and still carried
  the inflated pair — `pass + not-observed`, the very accounting
  [ADR-0012](docs/plan/decisions/0012-not-observed-outcome.md) removed. All three
  corrected, with the register row recording what it used to say and why.

  It was found the right way: a CHANGELOG entry here quoted register row 1.5i,
  and the claim gate rejected the verdict as one no committed report produced.
  The lesson is the gate's boundary, not the arithmetic — a hand-kept number
  outside the checked set drifts silently, and the checked set is currently seven
  Markdown files.

  Two new rows open for what this exposed: `draft-suite-pin-currency` (the
  ratchet's input is pre-release and needs dated re-checking, since the weekly
  alpha job runs at the *registry's* revision and cannot see draft scenario
  churn) and `expired-deferral-notification` (a red weekly job currently reaches
  a human only by an easily-missed email; making it durable needs `issues: write`
  on a `contents: read` workflow, so it gets its own reviewed change).


- **The reference server answered a missing resource with a code
  `2026-07-28` withdrew.** `resources/read` for a URI it does not serve drew
  `-32002`, which `basic/index#error-codes` lists under "Implementations of
  this protocol version **MUST NOT** emit these codes" and replaces with
  `-32602`. The code is now chosen by served revision: `-32602` at
  `2026-07-28`, `-32002` at `2025-11-25`, where it remains correct and is what
  the official suite's `resources-read-*` scenarios expect. Nothing had ever
  caught it because no captured session had ever asked for a resource that
  does not exist.

- **The reference host recorded a reply ahead of the request that drew it.**
  `RecordingTransport` assigned `seq` when the inner transport's *send future*
  completed, and that future is `'static` — rmcp may hold, spawn, or poll it
  late, so a reply could be received and recorded while the request's send was
  still pending. `seq` is a trace's only ordering authority, so every
  correlation check read the pair as the server answering an id nobody asked:
  a phantom `BASE-046` MUST failure on roughly one capture in three. Outbound
  messages are now recorded as they are handed to the transport. The cost is
  stated rather than hidden — a message whose send then fails is in the trace
  although it never reached the wire, which happens only when the transport is
  dying and misrepresents one message instead of reordering every concurrent
  exchange.

- **The capture harness truncated its own recordings.** It killed the tapped
  server the moment the client exited — but the server answers a request and
  *then* taps it, so the last line raced the kill. The probe capture lost its
  final response, and with it `TRAN-074`'s outcome; the HTTP capture lost a
  clause too, and both moved between runs. The harness now waits for the
  recording to stop growing before killing, which made three consecutive runs
  byte-identical where they had disagreed.

- **`TRAN-074` was judged more broadly than the clause it quotes**, and the
  truncation above had been hiding it. The clause is stated under
  `#protocol-version-header` and its antecedent is a version requested *in that
  header*, which the removed `initialize` handshake cannot carry — a
  `2025-11-25` client has no such header to send. `basic/versioning` already
  leaves the error *code* for a legacy `initialize` implementation-defined, so
  mandating one chosen code's HTTP status there is incoherent; what that client
  is owed is `VERS-008`, judged separately. The check now exempts it, by the
  same carve-out the registry documents for `BASE-031`.

- **`BASE-032` was judged more broadly than the clause it quotes.** "On HTTP,
  the response status **MUST** be `400 Bad Request`" binds the answer to *a
  request missing a required `_meta` field*, and the check flagged any `-32602`
  whose status was not 400. That is not the same set at this revision: the spec
  replaced `-32002` with `-32602`, so a conforming server now answers
  resource-not-found with the same code, and the clause says nothing about
  *that* answer's status. Judged broadly, the check would report a conforming
  implementation for a clause that does not bind it. It now narrows to the
  errors answering a malformed request, which is the set `BASE-031` already
  computed. Nothing in the corpus could have caught this before: every
  `-32602` in every recording *was* a malformed envelope until the enriched
  HTTP capture carried one that was not.

- **Nine coverage counts in shipped documentation were wrong, every one of
  them overstating.** Three were the vacuous-pass accounting surviving in prose
  after the report itself was fixed: `crates/mcp-everything-server/README.md`
  reported the *judgeable total* as a pass count — "124 clauses pass, 0 fail"
  where the conforming captures evidence 91 — and this file scored the two
  official-suite captures at 123 and 124 passes where the reports then said
  `58 pass, 1 fail` and `59 pass, 0 fail`, with 65 clauses not observed on each.

  The rest were arithmetic. `corpus/README.md` wrote the HTTP capture up at 90
  pass and 34 not observed where the report says 89 and 35 — twice, once in the
  verdict row and once in the prose beneath it; called 23 Streamable HTTP
  clauses "twenty-four"; called six surface-limited clauses "Four" and then
  listed six; and split the fifteen unevidenced clauses "Seven … Eight" where
  the split is 8 and 7, with `PAGE-010` listed among them although the probe
  session judges it. `README.md` and this file attributed the 109-clause union
  to three captures when it takes all five — the official runner's two are what
  reach `TOOL-022`.

  All nine are corrected against the reports, and `cargo xtask draft-coverage
  --check` is why they cannot recur: it fails on every one of them, which is
  how the last three were found.

- **A clause a session never came near was reported as a `pass`.** This was the
  single largest correctness defect in the report. A check that ran, found
  nothing to look at, and returned no findings was classified exactly like one
  that examined real traffic and found it conforming — so a trace that opened a
  connection and stopped scored a hundred-odd passes, and the difference
  between "this server complied" and "this session never tested it" was
  invisible. ADR-0006 had already refused this accounting for capability-gated
  clauses; it applied everywhere else too, and did not.

  Every check now counts the *subjects* it considered — trace elements that,
  with different content, could have produced a finding — counted after the
  filters that define the clause's scope and before the condition that makes an
  element a violation. A requirement whose checks found no subject and reported
  no finding is `not-observed`, rendered `NOBS` in text, `not-observed` in JSON
  and the multi-revision table, and `<skipped>` in JUnit with its own reason.
  `totals:` now names every outcome, so the counts visibly sum to the
  registry's size.

  **Verdicts do not move.** Across all 130 golden reports the only outcome
  transition is `pass` → `not-observed`: no finding appeared, disappeared, or
  changed requirement. What changed is the arithmetic every claim rested on —
  the conforming `2025-11-25` sessions report 15–35 passes where they reported
  38–52, and the `2026-07-28` captures 56–59 where they reported 124. Those
  earlier numbers were not measurements of conformance; they were counts of
  checks that had nothing to say.

  Two accounting defects fell out of the same change and are fixed with it:
  JUnit's `skipped=` attribute and `tests=` count omitted the new outcome while
  the body rendered it, and the human `totals:` line omitted it entirely, so
  neither summed to the registry's size. `checks_count_their_subjects` in the
  golden suite now holds the line: every registered check must examine at least
  one subject on at least one committed trace, which is the other half of
  `corpus_falsifies_every_check` — that one proves a check can fail, this one
  proves its pass can mean something.

  Reviewing the golden diff caught one more: `LIFE-004` and `LIFE-005` state
  the same rule about the same window from the two sides, and were reported
  differently on 52 traces where both held — an accident of who happened to
  send a request in that window. A prohibition on an element *existing* inside
  a window counts the window, not the element, because sending nothing through
  it is what compliance looks like there. The distinction is recorded on the
  counting rule; every other prohibition in the tree is property-shaped and was
  already counting correctly.

  The decision, its alternatives, and the shape of the outcome are recorded in
  [ADR-0012](docs/plan/decisions/0012-not-observed-outcome.md), which extends
  ADR-0006's argument past the capability gate it had been implemented for.

- **The session trace tap could not record protocol revision `2026-07-28` at
  all, and said nothing.** It keyed every exchange on `Mcp-Session-Id` and
  returned early without one — and that revision removes the session concept
  outright (SEP-2575), so every exchange of it took that branch. The failure was
  silent: an empty trace directory, indistinguishable from a server nobody
  talked to. `cargo xtask draft-readiness` had been driving the official suite's
  `2026-07-28` scenarios against a tapped server and discarding every byte.
  Sessionless exchanges are now recorded to a per-run `stateless` trace; this
  also recovers `2025-11-25` exchanges that never formed a session (a rejected
  `initialize`, a request refused before one existed), which were being lost the
  same way.

- **`meta.missing-capability-error` demanded a shape the schema does not
  define.** BASE-035's quote says a `-32021` carries `data.requiredCapabilities`
  that "lists the missing capabilities", and the check read "lists" as a JSON
  array. The `2026-07-28` schema types the field as `ClientCapabilities` — the
  same nested object a client sends in its `_meta` — so a conforming server was
  reported for using it, which is the worst failure mode a conformance check
  has. Corrected against the schema; the array shape is now itself a violation
  fixture.

- **Three interactive tools resolved client capabilities through the
  handshake.** They read `peer.peer_info()`, which is `None` for every request
  on a stateless stdio server, so a client that declared `elicitation` in the
  `_meta` envelope the server was reading would have been refused anyway. They
  now read `RequestContext::client_capabilities`, which resolves the request
  first and falls back to session state only when a session exists — one call
  site, correct at both revisions. At `2026-07-28` the refusal is SEP-2021's
  `-32021` carrying `data.requiredCapabilities`; the `2025-11-25` refusal is
  unchanged.

- **The tap dropped the headers four `2026-07-28` clauses are judged by, and
  the validator reported the clauses they prove.** Its recording allowlist held
  seven header names, chosen when `2025-11-25` was the only revision it
  recorded, and did not include SEP-2243's `Mcp-Method`, `Mcp-Name` and
  `Mcp-Param-*` or SEP-2570's `X-Accel-Buffering`. Both sides of the recorded
  exchange were conforming and both were reported: rmcp's transport *rejects* a
  `2026-07-28` request that arrives without `Mcp-Method`, and rmcp sets
  `X-Accel-Buffering: no` on every SSE response it builds. TRAN-058 and
  TRAN-068 were findings about the recording, not about any implementation —
  and one of them had been written up in `corpus/README.md` as a defect in the
  official suite's client. The allowlist now carries those names plus a
  `mcp-param-` prefix arm, since those header names are chosen by a tool's
  `x-mcp-header` annotation and cannot be enumerated. Recording them widens
  nothing: every value is a copy of an argument already recorded verbatim in
  the body, and the prefix cannot match `authorization` or `cookie`.

- **Five capability checks would have reported vacuous passes at `2026-07-28`.**
  Every feature page states "Servers that support X MUST declare the X
  capability", and the `2025-11-25` checks for it resolve declarations through a
  helper that abstains unless the trace carries an `initialize` **result** — a
  message this revision does not have. Reused as-is, each would have inspected
  nothing and reported `pass`. `checks/draft/capabilities.rs` reads this
  revision's declaration surface, the `server/discover` result, instead.

- **`transport.unsupported-version-error` bundled an HTTP status into a rule
  stated without one.** TRAN-074 requires "400 Bad Request *and* an
  `UnsupportedProtocolVersionError` listing its supported versions", while
  `basic/versioning` states the same rule with no status; one check covering
  both would have reported a wrong status against a clause that never mentions
  statuses, since the engine attributes a finding to every requirement naming
  the check. Split into `transport.unsupported-version-{error,status}` — which
  exposed that the HTTP-400 half had never been falsified by any trace on its
  own, and now is. Its obligation side also read the requested version out of
  the POST rather than the request's own `_meta`, making the rule invisible on
  stdio, where `basic/versioning` states it just as plainly.

- **`meta.missing-required-field-rejected` reported a conforming server.** It
  requires `-32602` for a request missing `_meta` fields, and a legacy
  `initialize` reaching a modern server is missing them by definition — but
  `basic/versioning`'s compatibility matrix states that for exactly that
  exchange "the exact code is implementation-defined". Every cross-era capture
  would have carried a MUST failure the specification has waived. `initialize`
  is now outside that rule, by method; the client's own defect is still
  reported.

- **`transport.client-no-responses` filtered on Streamable HTTP**, so it would
  have been inert for the stdio clause stating the same rule. The revision
  removed server-initiated requests, so there is nothing on any binding for a
  client response to answer, and the filter is gone.

- **`meta.missing-required-field-http-status` and
  `meta.missing-capability-http-status` could not fail on a real capture.**
  Both ask whether a JSON-RPC error carried HTTP 400, and the helper they share
  searched *forward* from the error message for the next recorded status — but
  the tap records a response's `http` event **before** the message it framed,
  as every captured trace in `corpus/good/` shows. On a live recording the
  helper read the following exchange's status, or none at all, so both clauses
  reported a vacuous pass. It now scans backwards to the nearest server-sent
  status, which also handles SSE correctly: every frame of one response rides
  one status event.

- **A reused check would have reported a vacuous pass for TRAN-071.** The
  `2026-07-28` clause "every POST request MUST include an
  `MCP-Protocol-Version` header" was pointed at the `2025-11-25` check of the
  same purpose, which returns early unless it finds the version negotiated in
  an `initialize` result — the handshake this revision removes. It would have
  inspected nothing and passed, which is worse than the `unsupported` it
  replaced: an absent check is visible in the totals, a vacuous one is not.
  Caught before shipping; the clause now names a check written against the POST
  itself.

- **A header value shaped like the Base64 sentinel was treated as encoded even
  when its payload was not.** `=?base64?café?=` matched the sentinel pattern and
  was skipped, but it is not an encoded value — it is a header that still cannot
  be transmitted, which is exactly what the Value Encoding clauses forbid. Only
  a *miscased* sentinel is now deferred (to the marker-case clause); everything
  else is judged on the bytes it actually carries.

- **Five clauses were judged by checks that bundled their neighbours' rules.**
  The engine attributes a check's finding to every requirement naming it, so a
  trace carrying an unencoded non-ASCII header value reported the *marker-case*
  clause as failed. The two bundling checks are split into six along the rules
  they state; requirements now share a check only where they state one rule
  across several sections.

### Changed

- **Golden reports pin trace facts and registry facts separately, and the
  corpus loses 79.8% of its bytes without losing a single assertion.** Every
  golden pinned the full registry, so the `excluded` rows — whose outcome and
  prose come from the registry alone, identically for every trace — were written
  out once per trace: 88 rows in each of 53 shipped goldens, 148 in each of 79
  draft ones, one distinct set per revision. That was 98,136 of the corpus's
  165,145 lines, 59%, all copies, growing as traces × registry entries.

  A golden now holds what the trace decided (the revision, the whole `totals`,
  and every judged, not-observed, not-applicable and unsupported row, byte for
  byte as before); `corpus/golden/exclusions/<revision>.json` holds what the
  registry decided, once. Nothing stopped being pinned:
  `assert_reconstructs_the_full_report` splices the two back together in
  registry order on every trace, on every run, and asserts the result is the
  live report — and reconstructing all 132 pre-change goldens from the new pair
  reproduces each one byte for byte, so the only change to any golden is the
  removal of rows no trace decided. `totals.excluded` stays in every file, so a
  clause entering or leaving the excluded set still moves all 132.

  Only `excluded` collapses. `not-observed` and `not-applicable` are per-trace
  evidence — the shipped goldens carry 28 distinct not-observed sets and the
  draft ones 67 — and `unsupported` is left in place deliberately: it means the
  build is missing a check the registry names, which should scream from every
  report rather than be tidied into a shared file. 165,145 lines become 68,199;
  6.55 MB become 1.32 MB. See
  [ADR-0013](docs/plan/decisions/0013-golden-report-format.md).

- **The draft-readiness ratchet moves to suite `0.2.0-alpha.11`, and the runner
  can now tell the two servers apart — agreeing with this workspace's registry
  on the clause it found first.** `DRAFT_SUITE_VERSION` had sat on
  `0.2.0-alpha.9` (2026-07-01) for six weeks while `alpha.10` (2026-07-27) and
  `alpha.11` (2026-08-07) shipped. Re-measured with `BLESS=1`: **no pre-existing
  check changed status**, and the entire delta is 36 new `wire-schema-valid`
  checks, which validate every message against the negotiated revision's JSON
  schema. Thirty-two pass. The four that fail are all on the `2025-11-25` leg —
  `resources-{list,read-text,read-binary,templates-read}`, each for `must have
  required property 'cacheScope'` and `'ttlMs'`.

  That is **CACH-001**, the single clause the registry here had already flagged
  against the legacy server — the two captures read 60 pass, 1 fail and
  61 pass, 0 fail, with 64 clauses not observed on each — while the official
  runner scored both servers an indistinguishable 23/23. The runner has now found it
  independently, six weeks later. The standing finding "the runner cannot
  distinguish the two servers" is superseded rather than deleted, in
  [register row 1.5i](docs/plan/01-ecosystem-context.md) and
  [06-roadmap.md](docs/plan/06-roadmap.md): a negative result about an
  instrument expires when the instrument improves. Legs now score 37 passing /
  4 failing (legacy) and 41 / 0 (stateless).

  The asymmetry is instructive and is recorded: `tools/list` and `prompts/list`
  pass because rmcp's `#[tool_handler]`/`#[prompt_handler]` expansions attach
  caching hints unconditionally, while `resources/*` go through this workspace's
  revision-aware `cached()`, which correctly withholds them at `2025-11-25`. The
  honest implementation is the one the new check fails.

- **The two suite pins are no longer coupled.**
  [03-conformance-strategy.md](docs/plan/03-conformance-strategy.md) said both
  move when the `0.2.0` line stabilizes. They have different triggers:
  `SUITE_VERSION` gates the *released* revision and waits for a stable release
  to exist (`0.1.16`, unchanged since 2026-03-30, is still the only one);
  `DRAFT_SUITE_VERSION` measures readiness against a scenario set that is itself
  pre-release and moving, so holding it back does not keep the measurement
  stable — it makes it describe an older question. Six weeks on `alpha.9` cost
  exactly that.

- **Breaking (pre-1.0):** `mcp_everything_server::http::router` and
  `http::router_tapped` take a `ServedRevision`. Pass
  `ServedRevision::default()` (or `ServedRevision::V2025_11_25`) for the
  behaviour these functions had. The revision is named at the call site rather
  than defaulted silently because it is the single most important fact about a
  conformance server, and a reader of `router(policy)` could not tell which one
  was being served.

- **M2.5 Phase 0: the registry can describe two revisions, and the `2025-11-25`
  surface provably did not move.** All 140 embedded entries are now bounded
  `applies: {removed: "2026-07-28"}`, and `RegistrySet::builtin()` describes the
  new revision behind a new off-by-default `draft-2026-07-28` feature on
  `mcp-conformance-core`.

  The bound is the point. An absent `applies` range means *every* revision, so
  describing a second one without it would have silently applied all 140
  entries — every quote citing a `2025-11-25` page — to `2026-07-28`, making an
  unextracted revision read as fully covered. Two tests stand guard: the
  `2025-11-25` projection still reconstructs `Registry::builtin_2025_11_25()`
  byte-for-byte at 140 entries, and no embedded requirement applies at
  `2026-07-28`. Both run in each feature mode.

  With the feature on, `registry("2026-07-28")` answers with an **empty but
  real** registry — a state `RegistrySet::registry`'s contract already
  distinguished from `None`. It is off by default precisely because an empty
  registry judges nothing and therefore fails nothing; a default build must not
  be able to read that silence as conformance.

  No verdicts change: 40/40 server and 4/4 client conformance stay green with
  zero unexplained divergence, and `spec-drift` still verifies every quote.

- **Correction: the registry is 140 entries, not 130.** Several figures
  published earlier this session were computed by scripts that skipped
  `resources.json`, because `"resources.json".endswith("sources.json")` is true
  and the loops filtered the page manifest that way. The extractor's calibration
  claim survives re-checking at the true total — **140/140** quotes verify — but
  the counts in `tools/extract-clauses.py` and the extraction inventory are
  corrected, and the trap is documented in the tool. The true split as the registry then stood, 52
  checked / 88 excluded, matches what v0.4.0's changelog already stated.

- **The SDK moved from `rmcp 1.7.0` to `3.1.2`, and a before/after wire diff
  says what that changed.** ADR-0011 held the pin until both the `2026-07-28`
  text shipped and rmcp cut a stable `3.0.x`; both are now true, so the hold
  expired by its own terms. The 40/40 server and 4/4 client conformance gates
  stayed green with both expected-failure lists still empty, and the agreement
  check still reports zero unexplained divergence.

  The diff was calibrated before it was trusted: two consecutive runs at 1.7.0
  produced zero differences across all 34 sessions, so anything the upgrade
  moved is signal. Exactly three effects account for every difference — five
  `inputSchema`s and one `outputSchema` no longer carry the schemars-derived
  top-level `title`/`description` (rustdoc artifacts that were leaking onto the
  wire); `clientInfo.version` follows the SDK version, which is register 3.9's
  `from_build_env` bug re-observed rather than anything new; and the
  concurrent-multi-stream session became nondeterministic in its response
  interleaving, proven by diffing two 3.1.2 runs against each other. Normalize
  the first two away and 29/30 server sessions and 4/4 client sessions are
  byte-identical, the sole exception being the session shown to be
  nondeterministic. Register 3.16.

- **Tool-argument validation now reports the error class the spec asks for.**
  Arguments that fail a tool's own `inputSchema` are returned as a tool
  execution result with `isError: true`, not as an MCP protocol error. This is
  a **behaviour change, and a correction**: the `2025-11-25` tools page places
  "Input validation errors" under tool execution errors and reserves protocol
  errors for unknown tools, malformed `CallToolRequest`s, and server errors.
  rmcp changed this in 1.8.0 and this workspace pinned the old, non-conformant
  behaviour until now. Unknown tools stay `-32602`, and missing *prompt*
  arguments stay protocol errors because `GetPromptResult` has no `isError`
  channel. Three tests were inverted deliberately. Register 3.17.

- **URL-mode elicitation is preserved rather than dropped.** rmcp 3.x deleted
  `notifications/elicitation/complete` along with the `2026-07-28` removal of
  the feature, but the notification is still part of `2025-11-25`, which this
  server implements and rmcp still lists as supported. It is now sent and
  received through `ServerNotification::CustomNotification`, keeping the
  capability the crate advertises. The host deliberately matches the literal
  method name: rmcp 3.x's `ElicitationResponseNotificationMethod` constant is
  `notifications/elicitation/response`, a *different* notification, and binding
  to it would have left the host silently deaf — caught by the round-trip test.

- **Readiness for `2026-07-28` jumped from `1 passing / 20 failing / 1
  informational` to `23 passing / 0 failing / 0 informational`.** The single
  blocker was the removed handshake: rmcp 1.7.0's server rejected every
  scenario with HTTP 422 before any handler ran. On rmcp 3.x the everything
  server passes the official runner's whole `2026-07-28` scenario set.
  This remains **not** a conformance claim about that revision — the
  requirement registry still does not describe it and the validator is not
  involved — but the lifecycle blocker is gone. Baseline re-blessed.

- **SEP-2577 deprecation allows are module-scoped, never crate-wide.** Roots,
  Sampling and Logging are deprecated forward but remain required on the
  `2025-11-25` surface the suite grades, so rmcp 3.x's attributes fire on
  correct code. Each of the six library modules and two test modules carries
  its own `#![allow(deprecated)]` with a comment naming the feature. The honest
  cost, stated in each: an unrelated future deprecation in those modules would
  also be silenced.

- **`cargo-deny` gets a documented `base64` duplicate skip, because the rmcp
  upgrade created one.** rmcp 3.1.2 requires base64 0.23 while hyper-util
  0.1.20 (reached via both axum and reqwest) still requires 0.22, and `bans` is
  `deny`. This is stated in the skip as costing more than the neighbouring
  `syn` skip: syn is build-time only, whereas both base64 copies are compiled
  into the binaries. Accepted because neither version is ours to pin, with an
  exact pin so it re-fires when either moves. Found by CI, not locally —
  cargo-deny is now installed in the dev loop so `cargo xtask ci` reports
  "every local gate ran and passed" instead of skipping it.

- **`rmcp-macros` ceiling shim moved to `>=3.1.1, <3.2.0`.** Register 3.13 is
  still unfixed upstream — rmcp 3.1.2 caret-pins its own macro crate — so the
  shim keeps doing real work.

- **The `2026-07-28` specification shipped on its scheduled date, and the
  repository's claims about it are corrected to match.** v0.4.0 was cut one day
  ahead of the text and said so throughout; those statements are now false and
  a reader cannot tell which are history and which are current. Recorded as
  register row 1.5h with four independent confirmations of a real cut — the
  site default redirects to `/specification/2026-07-28`, the version dropdown
  marks it `(latest)`, upstream's `draft/changelog.mdx` was reset to its
  post-release stub, and `schema/2026-07-28/schema.ts` is on `main`. The
  shipped changelog carries **exactly the planned inventory** (nine Major,
  twelve Minor, four Deprecated, unchanged since 1.5d/1.5e), so roadmap M2.5's
  extraction checklist needs no re-scoping. Documentation only: no crate's
  behaviour, API, or verdicts change.
- **`spec-drift` resolves its pages per revision instead of hardcoding one.**
  Both the sources path and the raw base URL are now derived from a revision,
  so `2026-07-28` registry entries will be verified against the `2026-07-28`
  text rather than silently checked against `2025-11-25` pages. With one
  published revision this was a distinction without a difference; with two it
  is a correctness bug waiting for the next entry. The live gate still
  verifies all 140 quotes.
- **ADR-0011 amended (2026-07-28), decision unchanged.** Its first condition
  is met and its second is not: rmcp's newest is `3.0.0-beta.4` while
  `max_stable_version` is still `2.2.0`, so the pin holds at 1.7.0 and the
  `rmcp-macros` ceiling shim stays in force. The amendment also retires a
  supporting argument that expired with the release, and records that the
  Decision's bundling of the SDK upgrade with M2.5's extraction scopes *when
  the upgrade lands*, not when extraction may start.
- **`draft-readiness` prose corrected:** "draft" now describes the pre-release
  suite scenarios (`0.2.0-alpha`), not the specification. The task, its
  committed baseline filename, and the report path keep their names — those
  are load-bearing across CI — and the rename is deferred to the suite pin
  bump, where the pins move anyway. The committed `_policy` string matches the
  generator byte-for-byte, so `BLESS=1` produces no spurious diff.

## [0.4.0] - 2026-07-27

**Verdicts change in this release.** `PROM-008` moves from *excluded* to
*judged*, so a trace that previously reported no finding for it can now report
one, and every report's totals shift (52 checked / 88 excluded, was 51 / 89).
Pre-1.0 minor releases may do this and the README says so; this note is the
"explicitly" that promise refers to. Re-baseline any committed golden reports.

**The API grows, and nothing is removed.** `RegistrySet`, `AppliesRange`,
`Requirement::applies_to`, the `multi` module with `validate_revisions` /
`MultiReport`, the CLI's `--revision` and `--registry-set`, and the
off-by-default `draft-2026-07-28` feature are all additive; the single-revision
`Registry` and `engine::validate` are untouched. Code written against 0.3.0
compiles unchanged against 0.4.0.

**Why now, one day before the `2026-07-28` specification ships:** multi-revision
validation is the feature whose value peaks across the migration window, and it
is more useful in a published crate the day the text lands than in a repository
a week later. The registry content for the new revision is deliberately *not*
here — it is extracted from the final text, which had not shipped when this was
cut (`docs/plan/01-ecosystem-context.md` row 1.5f).

### Added

- **The release pipeline now proves the published crate is installable**
  (`verify-install` job in `release.yml`). `RELEASING.md` step 5 used to read
  "install path works on a clean machine" and leave it to a human, which is the
  one shape of claim this project otherwise refuses to leave un-gated. The job
  runs `cargo install mcp-trace-validator` — the exact command the README gives
  users — on an uncached runner on both stable and MSRV the moment `publish`
  finishes, then runs the installed binary and checks it reports the published
  version, and separately re-installs `--locked` to prove the lockfile shipped
  inside the crate still resolves. It is deliberately a **detector, not a
  gate**: by the time it can run, the version is immutable on crates.io. That
  is not a flaw in the design but a property of the problem — the bug it exists
  for is a packaging one, a file missing from the `.crate` that every
  pre-publish gate passes because the workspace still has it on disk, and it
  cannot run earlier because `mcp-trace-validator` depends on
  `mcp-conformance-core`, so installing it from the registry is impossible
  until the sibling is published. Finding that from CI in minutes beats finding
  it from a user's bug report.
- **A requirement moved from excluded to judged, by auditing the exclusions**
  (`PROM-008`; registry now **52 judged by 48 checks, 88 exclusions**). The first two
  registry audits re-read the *spec text* looking for clauses with no entry. This one
  re-read the 89 *exclusions* — the entries that claim a recorded trace cannot judge
  them — against what a trace actually carries. 88 held. `PROM-008` ("Servers SHOULD
  validate prompt arguments before processing") did not: it was excluded because
  "validation thoroughness is implementation-internal", which is true of thoroughness
  and false of failure. A server that answers `prompts/get` with a successful result,
  when the request omits an argument that same server published as `required` in its
  own `prompts/list`, demonstrably processed input it had declared invalid — and both
  halves of that comparison are recorded messages, needing no server-side knowledge.
  That is the same defect the second audit found in `TRAN-026`: an exclusion whose
  stated reason was simply untrue. The new `prompts.arguments-validated` check is
  deliberately narrow, because a verdict is only worth its soundness — it judges only
  prompts whose required arguments were observed being declared, and only when the
  server returned a *result*, since an error response means the server did reject the
  call. `PROM-007` stays excluded on purpose: two of its three enumerated failure cases
  (invalid prompt name, internal error) genuinely are server-side ground truth.
- **A measured readiness score for the next revision** (`cargo xtask draft-readiness`;
  scheduled `draft-readiness` CI job). The `2026-07-28` change inventory says *what*
  changes; it cannot say how large the migration is. This drives the official runner's
  **draft scenario set** against the current `2025-11-25` everything server and ratchets
  every check's status against a committed baseline
  (`conformance/draft-readiness.json`) — the gate fails when a passing check is lost
  (a migration regression) *and* when one is gained or the suite's check set moves
  (`BLESS=1` re-records), so the figure quoted in the roadmap cannot drift in either
  direction. Both the suite version and the spec revision are exact pins: a ratchet whose
  input floats is not a ratchet, which is also why this is a separate job from the
  alpha-tracking one whose whole purpose is to float. Statuses are recorded verbatim per
  check rather than folded into a passed/total ratio, because the runner's `INFO` outcome
  is neither a pass nor a failure and a denominator that absorbs it is how a conformance
  number becomes a lie — the same reason ADR-0006 reports capability-gated requirements as
  not-applicable. Deliberately separate from `cargo xtask conformance`: the runner here
  speaks a revision the registry does not describe, so there is nothing to reconcile the
  validator against, and the failures are findings rather than build breakage.
  **First measurement (2026-07-26): 1 passing, 20 failing, 1 informational across 20
  scenarios** — and every failure is the same failure, an HTTP 422 at the removed
  `initialize` handshake, so the migration is one piece of work (the stateless lifecycle)
  rather than twenty. The single pass is the DNS-rebinding rejection, which is
  revision-independent because the `Host`/`Origin` policy runs in middleware ahead of any
  protocol handling. Written up in
  `docs/reports/draft-2026-07-28-readiness-2026-07-26.md`.
- **Stateless `2026-07-28` lifecycle variant** (roadmap M2.5; behind a new, off-by-default
  `draft-2026-07-28` feature on `mcp-trace-validator`). A second session state-machine
  variant — `context::draft` — alongside the `2025-11-25` one, modelling SEP-2575's
  stateless rework: with the `initialize`/`initialized` handshake removed, a session is
  operational from its first message (no `BeforeInitialize`/`Ready` gate), and the only
  remaining handshake-like exchange is the optional one-shot `server/discover` probe
  (`Active` ⇄ `AwaitingDiscoverResult`, with its error edge). Every transition and the
  error edge are unit-tested, with a property test over arbitrary interleavings. Scoped to
  the lifecycle and built alongside — not wired into judgment — pending the final spec
  text; it tracks the draft SEPs (register 1.5a–1.5b) and must be reconciled against the
  `2026-07-28` text when it ships. Carries no new runtime dependencies.
- **Multi-revision trace validation** (roadmap M2.5 infrastructure). The registry format
  gains an `applies` revision range — the half-open `[introduced, removed)` interval
  ADR-0006 deferred until a second revision landed — exposed as `AppliesRange` and
  `Requirement::applies_to(revision)` (an absent range means "every revision", so every
  existing entry is unchanged). A new `RegistrySet` carries the union of requirements
  across revisions and projects to a single-revision `Registry` for any revision it
  describes, sharing one definition of "well-formed" with the single-revision loader.
  `mcp-trace-validator` gains `multi::validate_revisions`, which judges one trace against
  several revisions in a single pass and aligns the results into a `MultiReport`: one row
  per clause with its outcome under each revision, a clause *absent* from a revision (its
  `applies` range excludes it) kept distinct from ADR-0006's capability `not-applicable`.
  Exposed on the CLI as `validate --revision <YYYY-MM-DD>` (repeatable) with an optional
  `--registry-set`, in human and JSON form. The machinery is built and tested against the
  shipped `2025-11-25` as the sole built-in revision plus synthetic multi-revision data, so
  the `2026-07-28` entries drop in as data behind the planned `draft-2026-07-28` feature
  the day the final spec text ships. Additive: the single-revision `Registry`,
  `engine::validate`, and the report/golden artifacts are unchanged.
- **A dependency-floor honesty gate** (`cargo xtask minimal-versions`; scheduled
  `minimal-versions` CI job): the workspace's declared dependency floors
  (`Cargo.toml` `>=x.y.z`) are now the oldest versions it actually resolves to and
  builds/tests against, not assertions. `-Z direct-minimal-versions` pins every
  direct dependency to its floor, builds the whole workspace, and runs the engine
  suites there. Building this surfaced six floors sitting *below* the workspace's
  resolvable minimum — `serde` (→ 1.0.220), `serde_json` (→ 1.0.127), `tower`
  (→ 0.5.2), `tokio-util` (→ 0.7.9), and, in the host crate, `http` (→ 1.1) and
  `futures` (→ 0.3.30, whose old floor 0.3.0 is yanked) — each forced higher by the
  M2 server stack's transitive requirements and raised to the minimum the tree
  resolves to. Nightly-only (the flag is unstable), so a loud skip without it, and
  scheduled rather than per-PR since upstream churn can make a floor newly
  dishonest with no local change. Recorded as a new lens in the testing pyramid
  (`docs/plan/04-engineering-standards.md`).
- **A cross-architecture byte-identity check** (`cargo xtask cross-arch`;
  scheduled `cross-arch` CI matrix): the two engine crates (`mcp-conformance-core`,
  `mcp-trace-validator`) build and run their suites on every corner of the
  **(endianness × pointer-width)** square CI's own hosts leave untested, proving
  M1's "byte-identical reports across platforms" guarantee. Every CI host is
  64-bit little-endian (`x86-64`/`aarch64` Linux/macOS/Windows), so the canonical
  JSON form, the JSON/JUnit reports, and the golden corpus had only ever been
  pinned 64-bit little-endian. The three added corners (`cargo xtask cross-arch`:
  "3 architectures pass"):
  - `s390x` (64-bit **big-endian**) and `powerpc` (32-bit **big-endian**) under
    `qemu-user` — core 58 + validator lib 88 + golden 5 + readme 2 + pathological
    3, byte-identical, with the native frame-budget proof and the subprocess `cli`
    suite out of scope (an emulated stack / a cross-built child cannot exec
    without `binfmt`);
  - `i686` (32-bit **little-endian**) run **natively** via multilib — the *whole*
    suite, `cli` and the deep-stack proof included, byte-identical on 32-bit.

  Each arch runs on its own CI runner (the 32-bit `gcc-multilib` and the
  big-endian cross-gccs hard-conflict at the dpkg level); a target whose toolchain
  is absent skips loudly. Recorded as a new lens in the testing pyramid
  (`docs/plan/04-engineering-standards.md`).
- **A `changelog-links` gate** (`cargo xtask changelog-links`, in the per-PR
  `cargo xtask ci` set): every `## [X.Y.Z]` version heading in this file must
  carry a matching `[X.Y.Z]: <url>` reference definition, and `[Unreleased]:`
  must compare against the most recent released version. The sibling of
  `version-sync` for the other doc the release checklist forgets — see the
  Fixed entry below for the v0.3.0 defect that motivated it. `docs-links` could
  not catch it: that gate checks the definitions it *finds* resolve, not that a
  shortcut reference *has* one, and the `[Unreleased]:` target is an absolute
  URL it skips by design. RELEASING.md's prepare step now names the
  link-reference update.

### Changed

- **Dependabot no longer groups the rmcp SDK with routine dependency drift.** An rmcp
  bump is a deliberate upgrade requiring conformance re-validation (deferral
  `adopt-rmcp-enumnames-fix`), so bundling it with everything else made the whole PR
  unmergeable — [#28](https://github.com/tomtom215/mcp-conformance/pull/28) carried
  `rmcp 1.7 -> 2.2` (~70 compile errors) together with six harmless bumps, holding the six
  hostage to the one. `rmcp` and `rmcp-macros` now get their own group, so the SDK upgrade
  stays *visible* as milestone input while routine drift stays mergeable. The routine
  bumps #28 proposed are applied here directly (`serde_json` 1.0.151, `clap` 4.6.4,
  `tokio` 1.53.1, `http-body-util` 0.1.4, `futures` 0.3.33, `sse-stream` 0.2.5, and the
  transitive drift behind them); `rmcp` stays at 1.7.0, held there by the new
  `rmcp-macros` ceiling — which turns out to be a second job the shim does for free:
  rmcp 1.8.0 requires `rmcp-macros ^1.8.0`, so the bound keeps `cargo update` from
  silently performing the upgrade the deferral says must be deliberate. Why the pin
  holds rather than moving to `2.2.0` or the `3.0.0-beta` line that implements the next
  revision is now a recorded decision with a date and revisit conditions —
  [ADR-0011](docs/plan/decisions/0011-rmcp-pin-holds-at-1-7.md).
  The update moved the duplicate-version landscape, so `deny.toml`'s skip list moved
  with it: the `wit-bindgen` 0.51/0.57 split **collapsed** (its skip is retired, with a
  note saying why rather than a silent deletion — a skip that vanishes unexplained reads
  like a loosened policy), and `syn` 2/3 appeared in its place. That one is the ecosystem
  mid-migration: `serde_derive`, `clap_derive`, `async-trait`, `thiserror-impl` and
  `ref-cast-impl` have moved to syn 3 while seventeen other derive crates have not.
  Both are build-time-only proc-macro dependencies, so the cost is compile time rather
  than shipped surface, and holding our own derive crates back to force agreement would
  trade a real upgrade for a cosmetic graph. Skipped with the roots named and pinned
  exactly, so it re-fires the moment either version moves.

### Fixed

- **The scheduled dependency-floors gate, red since 2026-07-06** — a broken
  dependency pair upstream resolution actively prefers. `rmcp` declares its own
  proc-macro crate as `rmcp-macros = "^N.M.P"`, but the two are lockstep-coupled
  (the macro expands to calls into `rmcp`'s internals), so Cargo happily resolves
  `rmcp 1.7.0` with `rmcp-macros 1.8.0` — a pair that does not compile: 1.8.0's
  `#[tool]` expansion calls `rmcp::handler::server::common::schema_for_input`,
  which 1.7.0 does not export (added in 1.8.0), giving `E0425` at all five
  `#[tool]` sites in `mcp-everything-server`. The committed `Cargo.lock` hid it;
  the floors gate regenerates the lock, so it broke the first Monday after
  `rmcp-macros 1.8.0` was published (2026-06-23) and stayed broken for three
  scheduled runs. Repaired here with a documented **ceiling shim**
  (`rmcp-macros = ">=1.7.0, <1.8.0"`) beside the existing floor shims — it must
  move with the `rmcp` pin at the M2.5 upgrade, and fails loudly rather than
  silently if it does not. No runtime change: `rmcp-macros` was already in the
  tree as `rmcp`'s own dependency at exactly this version, and `Cargo.lock` gains
  only the new dependency edge. Reported as register row 3.13 and queued upstream
  as a one-line `=N.M.P` pin (engagement backlog item 11); the caret declaration
  is still present at `rmcp 3.0.0-beta.2`.
- **The CHANGELOG's link-reference definitions, stale since v0.3.0**: `[0.3.0]`
  had no `[0.3.0]: …` definition, so on GitHub it rendered as the literal text
  `[0.3.0]` instead of a release link; and `[Unreleased]` compared against
  `v0.2.0` rather than `v0.3.0`. Both corrected, and the new `changelog-links`
  gate above keeps the next release honest.

## [0.3.0] - 2026-06-14

> **Version-class call** (RELEASING.md: pre-1.0 minors may break, and the
> changelog says so explicitly): the next release is **0.3.0**, not 0.2.1.
> Two changes below are breaking — `TraceContext::new` (and therefore
> `engine::validate`) now panics on hand-built event slices whose `seq` is
> not strictly increasing, where 0.2.0 judged them silently wrong; and the
> newly judged TRAN-026 changes verdicts, so a trace containing a
> client-POSTed batch body that previously failed only generic message
> checks now also fails `transport.http-post-single-message`.

### Added

- **A project mdBook** (`book/`): a curated reader's guide — Introduction,
  Architecture, the trace format, the trace corpus, and conformance results —
  built and gated on every push by a `book` CI job (`mdbook build book`). The
  trace-format and corpus chapters embed the README's worked example and
  `corpus/README.md` verbatim via `{{#include}}`, so the book cannot drift from
  its sources; docs.rs completeness stays enforced by `missing_docs = "deny"`
  and the `--all-features` rustdoc gate. "Live" GitHub Pages deployment is the
  one owner-gated piece left.
- **Two more standing gates, and the release pipeline grows a third.**
  `cargo xtask version-sync` ties the README's stated crates.io version to
  `[workspace.package].version` (the README update the release checklist used
  to forget — the stale "0.1.0" a prior audit found, now a CI failure); a
  weekly `cargo-careful` job runs the engine crates' suites against a std with
  debug assertions and extra const-UB checks (a UB / integer-overflow
  regression a release build folds is now caught); and the release `verify`
  job runs `cargo xtask semver` (cargo-semver-checks vs the crates.io
  baseline), so an undeclared API break cannot ride a release alongside the
  declared behavioral ones.

- **Claims expire** (ADR-0010): three rounds of auditing found every
  falsehood in claims that were true once and never re-checked — so the
  repository now re-checks them itself. The deferral ledger
  (`docs/plan/deferrals.json`) gives every consciously deferred piece of
  work a review-by date; `cargo xtask deferrals --check` (weekly scheduled
  CI) fails once a row expires un-re-decided. First rows: the suite's
  `auth/*` client scenarios, the rmcp SSE-resumption upstream filing, the
  rust-sdk#902 offer clock, the register's 90-day sweep, and the suite
  0.2.0 pin bump. And the registry's verbatim quotes — verified in round
  two by a `/tmp` script that died with its session — are now re-verified
  weekly by `cargo xtask spec-drift` against the published spec text, under
  the normalization `SourceRef::quote` documents (italics/links/escapes
  unwrapped; list fragments verified verbatim per the `"; "` convention);
  first live run: 140/140 quotes verified. The registry's in-scope page set
  is finally explicit data (`registry/2025-11-25/sources.json`: the nine
  in-scope pages mapped to their published sources, plus every out-of-scope
  page of the revision with a verified reason — the gate keeps the list and
  the registry's citations identical in both directions).
- `cargo xtask ci` now runs the MSRV clippy leg CI runs (loud skip when the
  1.88 toolchain is absent), and `cargo xtask mutants` is the exact
  diff-scoped mutation gate from the PR workflow, computed against
  `origin/main` — the local-vs-CI gate skew that bit round two, mechanized
  away.
- Scheduled CI now accumulates evidence weekly instead of discarding it:
  grown fuzz corpora and criterion bench results upload as 90-day artifacts
  (the round-two "corpora seed-only" / "no bench history" deferrals,
  liquidated — benches/README.md records the posture). The tap's `loom`
  question is re-decided and recorded at the code it judges: nothing
  lock-free to model, uniqueness-only ordinal, real-parallelism stress test
  as the standing evidence.
- **The client gate is standing** (`cargo xtask conformance`, same CI job as
  the server leg): a child-process stdio smoke — the host binary spawning
  the everything-server binary over a real pipe, the one place two sibling
  executables can meet — then the four `2025-11-25` client scenarios run
  sequentially (client runs fail on WARNINGs and the `sse-retry` timing
  window is load-bearing, so parallel suite mode is deliberately not used),
  then the client-side agreement replay: every host-captured trace through
  `mcp-trace-validator` against `conformance/client-agreement-divergences.json`
  (same triage contract and both-directions staleness discipline as the
  server baseline; empty and live on first run — 4 sessions, zero
  unexplained divergence).
- **`mcp-reference-host`: the suite's client scenarios pass — all four, at
  the pin** (`initialize`; `tools_call` 1/1;
  `elicitation-sep1034-client-defaults` 5/5; `sse-retry` 3/3, inside the
  −50/+200 ms retry window with `Last-Event-ID` offered). What landed: the
  two real transports from rmcp's official client features (`proc` =
  child-process stdio, `http` = streamable HTTP over reqwest); the binary
  (`cli`) honoring the runner's contract (URL as final argument,
  `MCP_CONFORMANCE_SCENARIO` dispatch through the one `scenario.rs` table)
  with a hard `--deadline-secs` watchdog (the runner's 30 s kill reaches
  only its `sh -c` wrapper — an orphaned host would wedge the runner
  forever, measured); host-side trace capture (`capture`) as a `Transport`
  wrapper — redaction by construction, the message seam never sees headers
  — whose output is pinned against the validator's real reader and engine;
  and the spec's SSE-resumption dance (`resume`) on rmcp's public
  `StreamableHttpClient` seam, honoring the server-named `retry` through
  `RetryPolicy::delay_honoring_retry_after` (the load-bearing use ADR-0009
  predicted). rmcp 1.7's own transport cannot pass `sse-retry` — POST
  response streams reconnect-never and the in-flight call is lost; measured
  at source and on the wire (−53 ms "too early", no `Last-Event-ID`) —
  recorded as register row 3.12 and ADR-0009 §Amendment, upstream filing in
  the M4 backlog. `reqwest`/`futures`/`sse-stream` enter as direct
  dependencies of the `http` feature, version-mirroring rmcp's own tree.
- `mcp-everything-server`: `test_url_elicitation` — the URL-mode elicitation
  round trip (register 2.10 parity), closing the last interactive
  TypeScript-surface delta: a `mode: "url"` `elicitation/create` and, on
  consent, `notifications/elicitation/complete` for the issued id. The
  host↔server loop — consent recorded, id spent exactly once, by name;
  decline produces no completion — is pinned end to end in the host's
  `agent_loop` tests. The README's "needs a URL-capable client" deferral is
  closed, not restated.
- `mcp-trace-validator`: `transport.http-post-single-message` — TRAN-026
  ("The body of the POST request MUST be a single JSON-RPC request,
  notification, or response.") is now judged, with a killer trace
  (`tran-026-http-post-batch.jsonl`). Its previous exclusion claimed a
  multi-message body "cannot be represented in a trace" — untrue (the payload
  is an arbitrary JSON value, and a batch was only caught generically under
  BASE-008, never attributed to TRAN-026). Registry: 140 entries, 51 judged
  by 47 checks, 89 documented exclusions.
- Registry `TRAN-049`: the transports page states the client POST obligation
  twice (an intro sentence and a numbered step three lines apart); only one
  sentence was an entry. "Every MUST on an in-scope page enters — no
  exceptions" now holds for both, the restatement excluded with prose naming
  its twin.
- `mcp-everything-server`: two tests the registry's exclusions claimed
  existed but did not — `unsupported_protocol_version_is_rejected_with_400`
  (TRAN-020: pins rmcp 1.7's in-session 400; the initialize exchange itself
  never consults the header, measured) and `default_bind_is_loopback`
  (TRAN-008: every other test passes `--bind` explicitly and would never
  notice a widened default).
- **`mcp-reference-host`: the host exists** (M3 opens; ADR-0009). Three
  transport-agnostic pieces, tested in-process against the real
  `mcp-everything-server`: `script` (every model/user behavior as data —
  sampling reply, SEP-1034-defaults/fixed/decline/cancel elicitation
  policies, URL-mode consent, roots; zero model-provider network use by
  construction), `handler` (the `rmcp::ClientHandler` answering from a
  script, with an event log and a pending-id set enforcing the URL-mode
  client MUST — unknown or already-completed `elicitationId` completions
  are observably ignored), and `run` (the bounded loop: scripted calls or
  discover-and-call-once with schema-derived arguments — local `$ref`s
  resolved, enum-as-`oneOf`/`const` sampled — under the stop-condition
  lattice cancellation > turn limit > error budget > completion, every
  variant a tested stop reason, in-band `isError` results counting against
  the budget like protocol errors). The SEP-1034 path round-trips against
  the same `test_elicitation_sep1034_defaults` tool the server-side suite
  run exercises, with the wire content pinned byte-for-byte. The client-SUT
  contract was decoded from the pinned suite 0.1.16 bundle (URL appended as
  the command's final argument, `MCP_CONFORMANCE_SCENARIO`/`_CONTEXT` env,
  30 s budget; four protocol scenarios + fourteen deferred `auth/*` ones)
  and recorded in ADR-0009. Binary, transports, and suite wiring are the
  next slice; the crate README states exactly what is and is not here.
- `mcp-everything-server`: `get-structured-content` — the TypeScript
  everything server's structured-output tool, mirrored exactly (the zod city
  enum, the weather fixtures, derived `outputSchema`, `structuredContent`
  plus the backward-compatible JSON text block). The M2 line claimed "parity
  with the TypeScript everything server's surface" while the server had no
  `outputSchema` tool at all — the suite never exercises one, so nothing
  noticed. The roundtrip test pins the TOOL-010/TOOL-011 pairing the spec
  requires of any server declaring an output schema. The two remaining
  TypeScript-surface deltas (URL-mode elicitation, async sampling) are now
  documented decisions with reasons in the crate README, not silences.
- `mcp-trace-validator`: pathological-input boundedness tests — 100k-event
  sessions validate with correct verdicts, 20k-fold request-id reuse stays
  linear and is flagged, and hostile deep nesting is rejected at parse with
  the offending line named (never a stack overflow, never judged anyway).
  benches/README.md records the re-affirmed no-timing-gate decision: still
  no measurement history, but complexity is now gated by these tests.
- Concurrency and crash-durability proofs for the session tap, replacing
  reasoning with evidence: 16 sessions recording through one writer at real
  parallelism (per-file `seq` contiguous from 0, every file parses through
  the real reader, zero cross-session bleed), and a SIGKILL mid-burst
  integration test pinning the documented durability shape — every persisted
  line parses, at most the final line may be torn.
- `TraceContext::new` (and so `engine::validate`) now *enforces* the
  strictly-increasing-`seq` contract with a documented panic instead of
  judging a contract-violating hand-built slice silently wrong; the
  session-id mutants exclusion's "one event owns one seq" justification now
  names this enforcement rather than assuming the reader is the only path.

### Changed

- Third-audit census closures: the readiness line (`listening on `) is
  single-sourced as `mcp_everything_server::READINESS_LINE_PREFIX` — the
  cross-process contract orchestration waits on — with the binary tests
  pinning the literal independently and xtask's copy carrying the pointer;
  the corpus README states the violation-trace naming contract the golden
  harness enforces (`area-nnn-…` must falsify `AREA-NNN` by name); the
  pathological-input tests document their honest limit (a quadratic-but-
  correct mutant passes unless it blows the mutation timeout — verdicts and
  hangs are the caught classes, by design); and the core README's "every
  in-scope normative clause" claim now names its universe
  (`sources.json` + the spec-drift gate) instead of leaving "in-scope" to
  judgment.
- Two gates can no longer be fooled the way this audit's own tooling was:
  `docs-links` now also checks reference-style definitions (`[label]:
  target` — previously the gate's one false-negative path; today's are all
  external, but a relative one would have passed unchecked), and
  `file-sizes` fails when its scan finds implausibly few files instead of
  reporting a vacuous green over an empty walk.
- `mcp-everything-server`: session-id entropy is pinned, not assumed —
  `session_ids_are_version_4_uuids_and_distinct` asserts the v4-UUID
  version/variant nibbles and distinctness on real initialize responses,
  and TRAN-010's exclusion now cites it (TRAN-011's visible-ASCII check
  would never notice a regression to sequential ids).
- The tap tells the truth about its failure modes, loudly: a non-UTF-8 SSE
  chunk now stops recording that stream (the doc always said "abort"; the
  code cleared the buffer and kept parsing — resuming after a dropped chunk
  can mis-frame everything that follows), and a non-empty request body that
  is not JSON is reported to stderr instead of leaving a silent hole a trace
  reader would misread as "no body". Module docs now state the real
  durability contract: flushed records survive a kill, queued records die
  with the process, the final line may tear.

### Fixed

- **A fuzz harness that contradicted its own unit test** (third audit, found by the
  first real CI run of the weekly fuzz job — dispatched precisely because a
  never-run gate is not a gate). The `canonical_json` fuzz target asserted
  `parse(canonical(v)) == v` over `serde_json::Value` and called it "round-trip
  exact" — but canonicalization deliberately folds representations (RFC 8785 maps
  `-0.0` → `0`, `2.0` → `2`), so that claim is false by design, and the
  `canonical_form_is_a_parse_fixpoint` unit test had always (correctly) asserted
  the *idempotence* property instead. The two disagreed; only the fuzzer, on its
  first generated `-0.0`, could expose it. The canonicalizer was always correct
  (its `-0.0 → 0` fold is RFC 8785 Appendix B, already unit-tested). Fixed: the
  fuzz target now asserts the same idempotence
  (`canonical(parse(canonical(v))) == canonical(v)`); the crashing input is pinned
  as the corpus seed `seed-negative-zero-fold` and as a `cargo test` regression
  (`negative_zero_fold_is_idempotent_not_representation_preserving`); and all three
  fuzz targets were re-run clean (canonical_json 3.5M execs, registry_parse 3.9M,
  trace_parse 12.8M). The census this round was scoped to read `fuzz_targets/*.rs`
  and missed the contradiction — recorded so the next round's census cross-checks
  paired tests of one function, not each in isolation.
- The round's closing verification ran as its floor and its new dimension:
  the full `--all-features` mutation sweep — now **857 mutants** (the round
  added ~109 mutable sites): 741 caught, 116 unviable, **0 missed**, 42
  minutes — and, for the first time, **miri over `mcp-conformance-core`**
  (63 tests, 0 findings; isolation disabled for proptest's cwd persistence,
  and the 50k-deep canonicalization proof runs at depth 500 under
  `cfg(miri)` — the interpreter checks the walker for UB there, not for
  native frame budget, which stays a native-only proof). `cargo audit`:
  233 dependencies, no advisories. `cargo package --workspace --exclude
  xtask --locked`: green. Both conformance legs re-confirmed on the final
  tree: server 40/40 with 30-session agreement, client smoke + 4 scenarios
  with 4-session agreement — zero unexplained divergence everywhere.
- `conformance/expected-failures.yaml` used a `failures:` key the pinned
  runner has never read: the 0.1.16 loader consumes exactly `server:` and
  `client:` keys and silently ignores everything else, so the committed
  baseline was a no-op that happened to coincide with reality (zero expected
  failures). The file now uses the real schema, documents the silent-ignore
  hazard, and carries the (empty) `client:` section the client gate reads.
- The full `--all-features` mutation sweep (748 mutants, 31 minutes) ran as
  the audit's closing verification: 641 caught, 105 unviable, 0 timeouts,
  and exactly 2 missed — both in the tap's non-JSON-body note, code this
  same audit had added hours earlier (its guard had no observer). The note
  is now session-scoped (it can never claim a recording that did not
  happen) and counted against the real binary's stderr; both mutants were
  re-applied by hand and die against the counting test.
- Error-path tests now pin *which* error, not just that one occurred —
  six sites asserted only `is_err()`, and one of them proved able to hide a
  deleted security gate: with the sampling capability gate removed, the old
  assertion stayed green (the doomed `sampling/createMessage` failed
  downstream as `-32603` — after an illegal request had already gone out on
  the wire) while the strengthened test fails (demonstrated by neutering the
  gate). Pinned: the gate's `-32600` and message, resource-not-found's
  `-32002` (the repo's only deliberate use of it), and `-32602` at the four
  parameter-boundary sites whose comments claimed the code the assertions
  never checked.
- The golden corpus now enforces attribution by name: a violation trace
  `area-nnn-…` must produce a Fail/Warn row with findings for exactly
  requirement `AREA-NNN` — previously a defect re-routed to the wrong
  requirement could re-bless silently, guarded only by global check-ID
  set-equality and human diff review. Also: every golden must belong to a
  living trace (orphan sweep), and blessing requires `BLESS=1` exactly,
  matching the coverage manifest's convention (`BLESS=0` no longer blesses).
- The tap's every-platform validator round-trip now fails on *any*
  MUST-level finding, not only `LIFE-*` — a tap serialization regression
  that manufactures transport or base findings (wrong header recording,
  broken `seq`, mangled payloads: precisely what the tap exists to get
  right) was previously visible only in the npx-gated conformance job.
- Five registry exclusions said things the code disproves, found by tracing
  every "enforced instead" pointer to its target: TOOL-012 cited "policy
  tests" for four duties of which two (rate limiting, output sanitization)
  are implemented nowhere; RES-005 cited the wrong test file; TRAN-003
  claimed non-UTF-8 bytes "surface as capture-time read failures" while the
  tap silently skips them; TRAN-008 named the wrong enforcement site;
  LOG-002 called heuristic verdicts "non-deterministic" when the defect is
  unsoundness. Each now states what is actually enforced, where, and by
  which named test.

- The trusted-publishing record was false everywhere it appeared: RELEASING.md,
  ADR-0007's amendment, `release.yml`'s comments and run summary, and the
  v0.2.0 changelog entry all asserted "Trusted Publishing Only" enforced on all
  four crates as of 2026-06-10 — disproven by the v0.2.0 publish itself, whose
  first attempt failed with crates.io's `400: No Trusted Publishing config
  found for repository tomtom215/mcp-conformance`. Every site now states
  exactly what the evidence supports: the config was added 2026-06-11 and is
  proven by the OIDC publish of all four crates; the "Trusted Publishing Only"
  toggle, the bootstrap secret's deletion, and the token's revocation are
  owner-visible only — the owner confirmed on 2026-06-11, after the
  correction landed, that trusted publishing is working as intended
  (ADR-0007 §Correction records the confirmation and its weight).

## [0.2.0] - 2026-06-11

### Added

- **Registry completeness audit (2026-06-11)**: clause-by-clause re-extraction
  of the `2025-11-25` spec found 68 in-scope normative clauses missing from
  the registry; all are now entries (71 → 139), every quote verified verbatim
  against the published text. Four are mechanically checkable and gained
  checks plus killer traces: `lifecycle.initialize-result-shape` (LIFE-010 —
  the initialize result must carry `capabilities` and `serverInfo`),
  `transport.client-accept-header` (TRAN-025/TRAN-039 — every client request
  must list `text/event-stream` in `Accept`), `transport.success-content-type`
  (TRAN-029/TRAN-040 — HTTP 200s must answer `application/json` or
  `text/event-stream`), and `base.meta-key-format` (BASE-019/BASE-020 — the
  `_meta` key prefix/name grammar, scoped to the `params`/`result` envelope
  positions where user data cannot collide). The other 61 carry documented
  exclusions naming exactly why a recorded trace cannot judge them (stream
  identity, request methods, timing, and server-internal ground truth are
  not in the capture vocabulary). The agreement check over the suite's 30
  tapped sessions runs the new checks at zero unexplained divergence.

- **The agreement check is live** (docs/plan/03-conformance-strategy.md
  §Calibration): `mcp-everything-server` gains a session trace tap (feature
  `tap`, `--tap-dir`, HTTP transport) recording every admitted suite session
  as a validator-ready JSON Lines trace — allowlisted headers only, so
  credential-bearing headers are never captured; the writer assigns `seq`
  per file so the schema's strictly-increasing rule holds even when POST
  exchanges and SSE streams record concurrently. `cargo xtask conformance`
  now replays every tapped session through `mcp-trace-validator` and fails
  on any MUST-level finding not explained in
  `conformance/agreement-divergences.json` (triage class `our-bug` |
  `suite-bug` | `spec-ambiguity` plus an upstream link required; unknown
  fields rejected), writing the full reconciliation to
  `target/conformance/agreement.json`. First run: 30 sessions, zero
  unexplained divergence — and one real catch each way: a MUST divergence
  triaged suite-bug (#7: the runner's dns-rebinding client skips
  `notifications/initialized`) and an informational SHOULD warning on the
  suite's deliberate version-compat probe (TRAN-018).
- **Coverage manifest** (`conformance/coverage-manifest.json`): generated
  from the tapped sessions and checked on every conformance run (`BLESS=1`
  regenerates) — the server's declared capabilities, all eight server-party
  registry capability gates (each must be declared: the gate caught the
  missing `listChanged` declarations on first run), and the 18 wire methods
  the suite exercises.
- `mcp-everything-server`: `test-list-changed` tool emits the three
  `notifications/*/list_changed` messages, and the server now declares
  `listChanged` for tools, resources, and prompts — declared because
  exercisable, per the capability-honesty rule.
- `mcp-conformance-core`: `TraceEvent::new` — the constructor capture
  tooling needs (`TraceEvent` is `#[non_exhaustive]`, so out-of-crate
  literals don't compile).
- `mcp-everything-server`: `tap::RECORDED_HEADERS` is now public — the
  recording allowlist is worth inspecting, and the doc gate (now run with
  `--all-features`) caught a private-intra-doc link that made it so.
- `mcp-everything-server`: streamable HTTP serving (`--transport http`)
  behind the default-secure `Host`/`Origin` policy — 403 before any MCP
  processing, loopback-only by default, `--allowed-host` /
  `--dangerously-allow-any-host` to widen. The full official-suite server
  surface is implemented (suite-defined `test_*` tools incl. sampling and
  the three elicitation scenarios, resources + template + subscriptions,
  four prompts, completion, logging level filtering): **100% pass on
  @modelcontextprotocol/conformance 0.1.16's active `2025-11-25` server
  scenarios** (40 checks), verified against the real runner.
- `mcp-everything-server`: the M2 build-out begins on rmcp 1.7 — the
  `EverythingServer` handler (protocol `2025-11-25`, capabilities advertised
  only once implemented), the tool module (`echo`, `add`, TypeScript
  everything-server phrasing), and a stdio binary
  (`mcp-everything-server --transport stdio`). In-process duplex round-trip
  tests drive a real rmcp client against the server with no sockets.

### Changed

- **MSRV raised from 1.85 to 1.88** — rmcp's measured compilation floor
  (let-chains in its library source; undeclared upstream). Per policy
  (ADR-0004/ADR-0008) this makes the next release **0.2.0**.
  *(Corrected 2026-06-27: the floor is **not** let-chains in rmcp's own source —
  a later empirical re-test (2026-06-15; toolchains 1.85.0/1.87.0/1.88.0,
  `--locked`; no `&&`-joined let-chains in `crates/rmcp{,-macros}/src`) disproved
  that — but the transitive `darling 0.23.0` (`rust-version = 1.88.0`), pulled in
  by `rmcp-macros`, which cargo enforces with a clear named pre-check rather than
  an opaque `E0658`. Our own workspace independently uses let-chains, an additional
  reason for the floor. See ADR-0008 §Correction and register 3.5. The v0.2.0
  GitHub Release body carries the original wording.)*
- Release pipeline is OIDC-only: the one-time bootstrap conditional is removed
  from `release.yml`; the publish job authenticates exclusively via trusted
  publishing (ADR-0007). *(Corrected 2026-06-11: this entry originally asserted
  "Trusted Publishing Only" enforcement and token revocation as fact — neither
  was verifiable from this repository, and the enforcement claim was false when
  written; see ADR-0007 §Correction. The v0.2.0 GitHub Release body carries the
  original wording.)*

### Fixed

- `mcp-conformance-core`: `to_canonical_string` walks nesting with an explicit
  heap work-stack instead of recursion — a deeply nested hostile value can no
  longer overflow the call stack (an uncatchable abort). Output is
  byte-identical.
- `mcp-conformance-core`: `EventBody::Http` normalizes header field names to
  lowercase on deserialization (HTTP names are case-insensitive, RFC 9110
  §5.1). Previously a trace recording on-the-wire casing (`Mcp-Session-Id`,
  `Mcp-Protocol-Version`) slipped past the case-sensitive transport checks,
  hiding a bad session id or protocol version behind its capitalization.
- `mcp-trace-validator`: BASE-004/BASE-009 now flag a request answered by
  *both* a result and an error (each check formerly tracked only its own
  response flavor and saw a clean one-to-one).
- `mcp-trace-validator`: JUnit XML escaping substitutes the C0 control
  characters XML 1.0 forbids entirely (other than tab/LF/CR), so a report can
  never be an ill-formed document a strict CI parser rejects.
- `mcp-everything-server`: the session tap's SSE splitter now stops
  recording a stream whose un-delimited frame outgrows the recording budget
  (the same 4 MiB bound the JSON path already had) instead of buffering it
  without limit — recording is diagnostics and must never be what takes the
  server down. The stream itself still flows to the client untouched.
- `mcp-everything-server`: the tap records repeated HTTP header field lines as
  their comma-joined value (RFC 9110 §5.3), so a split `Accept` header is
  captured faithfully rather than truncated to its first line.
- Release packaging excludes `xtask` (`publish = false`, but
  `cargo package --workspace` still packaged it; v0.1.0's GitHub Release
  carries the stray — harmless — crate file).

### Security

- `mcp-everything-server`: the `Host`/`Origin` 403 gate now fails closed on
  duplicate `Host` or `Origin` headers (a smuggling shape — it previously
  judged only the first value while a downstream consumer could key off a
  later one). A well-formed request carries exactly one of each.
- `mcp-everything-server`: the per-session `resources/subscribe` set is
  capped, so a hostile client cannot grow its bookkeeping without bound.

## [0.1.0] - 2026-06-10

First release: the `2025-11-25` requirement registry and the offline trace
validator, at the gates documented in [docs/plan/04-engineering-standards.md](docs/plan/04-engineering-standards.md).

### Added

- `mcp-conformance-core`: requirement registry model (RFC 2119 levels, verbatim
  spec quotes, SEP-2484-shaped check-or-exclusion traceability, ADR-0006
  capability gates) covering the `2025-11-25` core protocol surface — base
  protocol, lifecycle, transport security, tools, resources, prompts, logging,
  completion, and pagination, stored as per-area registry files; JSON Lines trace
  event schema; JSON-RPC message classification; canonical JSON serialization with
  RFC 8785 object-key ordering and ECMAScript number formatting validated against
  the RFC's Appendix B vectors.
- `mcp-trace-validator`: deterministic validation engine spanning every registry
  area, with request/response exchange pairing and not-applicable accounting for
  capability-gated requirements; human/JSON reports with
  pass/fail/warn/excluded/unsupported/not-applicable accounting; CLI with
  documented exit codes (0 pass, 1 findings, 2 invocation problem, 3 malformed
  trace); golden-corpus test harness with falsifiability enforcement (every check
  killed by a committed violation trace) and a provenance-ledger invariant;
  criterion benchmarks (unmonitored by CI — see `benches/README.md`).
- `mcp-everything-server`: default-secure HTTP transport policy — loopback-only
  `Host`/`Origin` allowlisting, fail-closed parsing, explicit
  `dangerously_allow_any_host` opt-out.
- `cargo xtask coverage`: generates the README's per-area requirement-coverage
  table from the registry; CI verifies it never drifts.
- CI: informational `-Zminimal-versions` job proving the workspace dependency
  floors build and pass tests.
- Release pipeline (`release.yml`, ADR-0007): tag-triggered, rehearsable via
  `workflow_dispatch`; full gates + cross-OS tests, SLSA build-provenance
  attestation with a byte-identity check between attested and published
  packages, idempotent GitHub Releases, resumable dependency-order publishing,
  and OIDC trusted publishing after a one-time bootstrapped token release.
- `mcp-reference-host`: deterministic retry/backoff policy with caller-supplied
  jitter and capped `Retry-After` honoring.
- Workspace tooling: `cargo xtask ci` (all local gates) and `cargo xtask bless`
  (golden regeneration); CI with format/clippy/test matrices (stable + MSRV 1.85 ×
  Linux/macOS/Windows × three feature modes), docs, `cargo-deny`, package
  validation, diff-scoped mutation gate on PRs, and scheduled RustSec audit + full
  mutation sweep.

[Unreleased]: https://github.com/tomtom215/mcp-conformance/compare/v0.7.1...HEAD
[0.7.1]: https://github.com/tomtom215/mcp-conformance/releases/tag/v0.7.1
[0.7.0]: https://github.com/tomtom215/mcp-conformance/releases/tag/v0.7.0
[0.6.0]: https://github.com/tomtom215/mcp-conformance/releases/tag/v0.6.0
[0.5.1]: https://github.com/tomtom215/mcp-conformance/releases/tag/v0.5.1
[0.5.0]: https://github.com/tomtom215/mcp-conformance/releases/tag/v0.5.0
[0.4.0]: https://github.com/tomtom215/mcp-conformance/releases/tag/v0.4.0
[0.3.0]: https://github.com/tomtom215/mcp-conformance/releases/tag/v0.3.0
[0.2.0]: https://github.com/tomtom215/mcp-conformance/releases/tag/v0.2.0
[0.1.0]: https://github.com/tomtom215/mcp-conformance/releases/tag/v0.1.0
