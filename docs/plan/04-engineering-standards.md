<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright 2026 Tom F. (https://github.com/tomtom215) -->

# Engineering Standards

**Status:** Active
**Last reviewed:** 2026-10-13

---

The bar is [a2a-rust](https://github.com/tomtom215/a2a-rust): every standard below is either
lifted from it verbatim or strengthened. Nothing here is aspirational — each item is a CI
gate or a PR-review check from the first commit of code. "We'll add it later" is how
later never arrives.

## Source standards

| Standard | Rule |
|----------|------|
| License headers | SPDX header (`MIT`) + copyright line on **every** file whose format carries comments: Rust, TOML, YAML, Markdown, shell, proptest regressions. Comment-incapable formats (JSON, lockfiles, `.cff`, binary fuzz seeds) are exempt — they cannot carry one. Third-party texts keep their own license header (`CODE_OF_CONDUCT.md` is CC-BY-4.0 Contributor Covenant). |
| Unsafe code | `#![forbid(unsafe_code)]` at every library crate root — a compile-time guarantee, not a lint. |
| File size | ≤ 500 lines per non-test source file (`src/` trees) and per embedded registry document, enforced by `cargo xtask file-sizes` in CI. Integration tests and benches are exempt (they live outside `src/`) but should stay navigable. Thin `mod.rs` files (re-exports and docs only). |
| Panics | No `unwrap()`/`expect()`/`panic!()` reachable from untrusted input. Malformed traces, hostile JSON, and broken transports produce typed errors and documented exit codes. |
| Public API docs | rustdoc on every public item, with runnable examples on entry points. `RUSTDOCFLAGS="-D warnings"`. |
| Comments | Explain *why* and constraints — never narrate the next line. Config values carry their justification (the a2a-rust `mutants.toml` discipline). |

## Lints

- `clippy::pedantic` + `clippy::nursery` (plus `unwrap_used` / `expect_used`), configured
  once in `[workspace.lints]` so every crate inherits the policy from one table; analyzer
  thresholds and the MSRV hint live in `clippy.toml` ([ADR-0004](decisions/0004-toolchain-and-msrv.md)).
- `RUSTFLAGS="-D warnings"` and `cargo fmt --check` in CI; no warning ever merges. Test
  modules may `#[allow(clippy::unwrap_used)]` — locally and visibly, never crate-wide.
- Thresholds carried from a2a-rust: cognitive-complexity 25, function length 60,
  max 7 arguments — deviations require a comment at the override site.

## Toolchain policy

- **MSRV pinned** in `[workspace.package] rust-version`: 1.85 at M0, raised to **1.88** at
  M2 when rmcp's measured floor forced it ([ADR-0008](decisions/0008-msrv-1.88.md),
  [register 3.5](01-ecosystem-context.md)),
  tested in CI on every platform, bumped only in minor releases with a changelog entry.
- **Edition:** latest stable edition compatible with the chosen MSRV, fixed at M0.
- The pinned stable toolchain for all gates (CI gate 0 below). Nightly runs a non-blocking
  informational test job, and is required where a tool needs it: cargo-fuzz (the per-PR
  fuzz smoke and the weekly fuzz job), cargo-careful and the minimal-versions resolver.

## Testing pyramid

Zero network to model providers or external services in any test; zero API credits ever.
Package registries are reachable only at dependency-install time, under lockfiles.

| Layer | Tool | Minimum |
|-------|------|---------|
| Unit | `#[test]` / `#[tokio::test]` | Every public function; every state-machine transition, including every error edge |
| Property | `proptest` | Round-trips for all serialized types (trace events, registry records, reports); state-machine invariants under generated event sequences |
| Golden corpus | trace fixtures + golden reports | 100% on known-good traces; every check killed by at least one injected-violation trace ([03-conformance-strategy.md](03-conformance-strategy.md)) |
| Integration | `tests/`, real processes over stdio/HTTP on loopback | Host ↔ everything-server round trips per transport |
| Mutation | `cargo-mutants` | Zero surviving mutants in every shipped crate (xtask excluded); diff-scoped gate (`--in-diff`) on PRs, full workspace sweep scheduled |
| Fuzz | `cargo-fuzz` | Targets: trace parsing, JSON canonicalization, registry deserialization (single-revision and the multi-revision *set*, whose document shapes the judgment). Every target runs 60 s per PR from its committed seeds (`fuzz-smoke`, which is also what proves every target builds) and five minutes weekly from a corpus that accumulates across weeks in the Actions cache; a crash's input is uploaded. The jobs take their list from `cargo fuzz list` rather than naming targets, and `cargo xtask fuzz-targets` checks that every target source is declared as a `[[bin]]` — between them, a target that exists is a target that runs. Written-out lists are why `registry_set_multi` sat unrun for three weeks after it was added. Every build compiles both revisions' checks, so the fuzz build needs no feature to judge `2026-07-28` |
| Sanitization | `cargo-careful` | The engine crates (`mcp-conformance-core`, `mcp-trace-validator`) run their suites against a std built with debug assertions and extra const-UB checks; a UB or integer-overflow regression a release build folds is a failure. Scheduled (nightly toolchain) |
| Cross-architecture | `s390x` + `powerpc` (qemu) + `i686` (native) | The engine crates' suites run on every corner of the (endianness × pointer-width) square CI's hosts leave untested — `s390x` (64-bit big-endian) and `powerpc` (32-bit big-endian) under qemu, `i686` (32-bit little-endian) native — via `cargo xtask cross-arch`: the canonical form, the JSON/`JUnit` reports, and the golden corpus must be byte-identical where every CI host is 64-bit little-endian (`x86-64`/`aarch64`). A byte-for-byte divergence is a failure. Scheduled (`cross-arch` matrix) |
| Dependency floors | `-Z direct-minimal-versions` | Each declared floor (`Cargo.toml` `>=x.y.z`) is the oldest version the workspace resolves to and builds/tests against, not an assertion: `cargo xtask minimal-versions` pins every direct dependency to its floor, builds the workspace, and runs the engine suites there. A floor below the resolvable minimum (a transitive crate forces higher), or below an API the code uses, is a failure. Scheduled (`minimal-versions` job, nightly) |
| Conformance | official runner via `xtask` | Agreement check green — requirement rows, and the wire schema message by message wherever the runner reports `wire-schema-valid` (`conformance/wire-schema-divergences.json`); M2 onward: 100% server-scenario pass as a hard gate |
| Draft readiness | official runner's next-revision scenarios via `xtask` | The migration to the next revision is a **measured number, ratcheted**, not an estimate: `cargo xtask draft-readiness` drives the runner's `2026-07-28` draft scenarios against the current server — once per revision the server can serve, with baseline keys prefixed by the revision — and compares every check's status to the committed `conformance/draft-readiness.json`. Each leg's session is also captured to `corpus/draft/captured/`, where the golden suite replays it through the `2026-07-28` registry; that is where the two servers' scores actually diverge, because the runner's scenarios do not distinguish them. `cargo xtask draft-capture` does the same for stdio, which has no runner at all, and *gates* on a clean verdict — both ends of that session are ours, so a finding in it is a defect here rather than news about another implementation. Any change fails — a lost pass is a regression, a gained one is progress that gets recorded in the commit that earned it (`BLESS=1`). Both pins exact. Statuses are kept verbatim per check rather than folded into a ratio: the runner's `INFO` is neither a pass nor a failure, and a denominator that absorbs it repeats exactly the vacuous accounting [ADR-0006](decisions/0006-capability-gated-applicability.md) refuses. Scheduled (`draft-readiness` job) |
| Benchmarks | `criterion` | Validator throughput (events/sec), canonicalization, state-machine stepping — measured, not gated: no baseline history exists yet, and an invented threshold would be folklore (decision recorded in `crates/mcp-trace-validator/benches/README.md`; revisit with M2's production-shaped workload) |

## CI gates (every PR, in order of cost)

0. **The toolchain is pinned**, exactly, in `rust-toolchain.toml`. Every gate
   below runs at `-D warnings` under clippy's pedantic and nursery groups, which
   makes the compiler an *input* to the gate — and the rule this document already
   applies to the official-suite pins applies here: a gate whose input moves
   underneath it is not a gate. `rustup` honours the file for every plain `cargo`
   in the tree, so a checkout and CI compile with the same lints by construction;
   the MSRV legs override it with `RUSTUP_TOOLCHAIN`, and nightly-only tasks with
   `cargo +nightly`. `cargo xtask toolchain-pin` fails when a workflow gates on a
   different version or installs bare `stable`; `cargo xtask toolchain-currency`
   (weekly) fails when a newer stable has shipped, so the pin cannot fall behind
   unnoticed. Bumping is a deliberate commit — raise `channel`, run the gates, fix
   or record what the new lints say — and holding the pin is a legitimate outcome.
1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings` — repeated per feature
   combination: default, `--no-default-features`, and `--all-features`; and
   `cargo hack check --each-feature --no-dev-deps` builds every crate with each
   feature on its own, where workspace feature unification cannot hide a
   missing gate
3. `cargo test` matrix: {stable, MSRV} × {Linux, macOS, Windows} × feature combinations
4. `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` — twice: default
   features and `--all-features` (feature-gated modules carry rustdoc the default
   build never sees)
5. Structural gates: README coverage table in sync with the registry
   (`cargo xtask coverage --check`, which also verifies the book's per-revision
   table and the corpus README's accounting table against the data they
   describe), the two registries agreeing about every clause they both carry
   (`cargo xtask registry-continuity`), the pinned toolchain matching every
   workflow (`cargo xtask toolchain-pin`), the ≤ 500-line file cap
   (`cargo xtask file-sizes`), a licence header on every comment-carrying tracked
   file (`cargo xtask spdx`), the licence text in every published crate
   (`cargo xtask license-files`), and every relative documentation link resolving
   (`cargo xtask docs-links`)
6. `cargo deny check` (license allowlist, advisories, sources); `cargo audit` runs
   in the weekly scheduled job
7. `cargo package --workspace --exclude xtask --locked` validation (publishability
   of every release crate; xtask is `publish = false` yet `--workspace` would
   package it), with the release's CycloneDX SBOM generated for every crate as a
   dry run (`cargo xtask sbom`); `cargo xtask semver --unreleased` checks the Rust
   API against crates.io as the changelog's `[Unreleased]` section declares it — an
   API break fails the PR while that section declares none, and is listed for the
   reviewer once it carries a breaking-changes table; line and
   region coverage is measured (`cargo llvm-cov`) and reported, and fails the
   build below 95% of lines
8. Mutation gate (diff-scoped), golden-corpus run, agreement check, fuzz smoke
   (every target, 60 s); the weekly scheduled job fuzzes five minutes per target
9. Nightly toolchain (per-push, informational) + official-suite `0.2.0-alpha`
   tracking as a scheduled, non-blocking job

Workflow hygiene: GitHub Actions pinned by commit SHA; concurrency cancellation for
superseded pushes (never for `main`); least-privilege workflow permissions.

## Dependency policy

- Every dependency is a liability; the burden of proof is on adding it.
  `mcp-conformance-core` carries serde-family only ([02-architecture.md](02-architecture.md));
  the protocol's JSON Schemas it ships are data, and the engine that reads them lives in
  `mcp-trace-validator` ([ADR-0020](decisions/0020-wire-schema-validation.md)).
- Workspace-level version ranges with upper bounds (`>=x.y, <next-major`), the a2a-rust
  convention; `deny.toml` enforces the license allowlist, denies wildcards, and denies a new
  duplicate version of any crate: each accepted duplicate is skipped by exact version with
  its reason, so it re-fires when either version moves and warns when it collapses. The floors are not aspirational: `cargo xtask minimal-versions`
  (scheduled, nightly) pins every direct dependency to its declared floor and builds and
  tests there, so a floor below the version the workspace actually resolves to — or below
  an API the code uses — fails CI.
- `Cargo.lock` committed (workspace contains binaries and a CLI; reproducible CI outweighs
  library-lockfile purism).

Per-dependency justification (direct runtime dependencies only; dev/bench
dependencies are justified where they are declared):

| Dependency | Crates | Why it clears the bar |
|------------|--------|----------------------|
| `serde`, `serde_json` | all | The protocol is JSON; `float_roundtrip` is correctness (canonical fixpoint) |
| `jsonschema` | trace-validator | Wire-schema validation ([ADR-0020](decisions/0020-wire-schema-validation.md)): the 2020-12 engine that judges every message against the revision's vendored schema. No default features — no remote `$ref` resolution, so no network and no HTTP stack. Costs 4.8 MB of release binary (measured in the ADR); the alternative, a hand-written 2020-12 evaluator, is a correctness liability this project would have to prove |
| `clap` | binaries, behind `cli` features | [ADR-0005](decisions/0005-cli-argument-parsing.md): library consumers never pay for it |
| `clap_complete` | trace-validator, behind `cli` | Shell completions generated from the one clap definition, so they cannot drift from the flags; the clap project's own crate, released in lockstep with clap. Library consumers never pay for it (ADR-0005) |
| `rmcp` | everything-server, reference-host | The point of M2: parity proven *on the official SDK*, not beside it. Feature-minimal (`server`, `macros`, `transport-io`, `transport-streamable-http-server`); MSRV consequence in [ADR-0008](decisions/0008-msrv-1.88.md) |
| `tokio` | everything-server (`cli`), reference-host (M3) | rmcp's runtime, not re-litigated; no default features, per-crate feature grants |
| `schemars` | everything-server | Tool/prompt parameter schemas for rmcp's `#[tool]`; already in rmcp's `server` feature tree |
| `tokio-util` | reference-host; everything-server (floor shim) | Direct in the host: `CancellationToken` is the bounded loop's cooperative stop condition (ADR-0009), already in the tree as rmcp's own dependency. In the everything-server only as a documented minimal-versions floor repair |
| `tokio-stream` | everything-server | Direct under the `tap` feature (`StreamExt::then` drives the SSE recording pass-through) *and* a documented floor repair for rmcp's under-specified requirement — the manifest comment carries both facts |
| `rmcp-macros` | everything-server (ceiling shim) | Not used directly and never named in code: a documented *upper* bound on rmcp's lockstep-coupled proc-macro crate (register 3.13). Until rmcp 3.15.0 it repaired rmcp's own caret requirement, under which Cargo could resolve an older `rmcp` against a newer `rmcp-macros`, which does not compile (demonstrated at 1.7.0 + 1.8.0); rmcp now requires the macro crate exactly (`=3.17.0` at 3.17.0), so the shim's remaining job is to keep each SDK upgrade deliberate — `cargo update` cannot move rmcp to a new minor without a manifest edit |
| `hmac`, `sha2`, `getrandom`, `base64` | everything-server | SEP-2322's `requestState` is integrity-protected (MRTR-008): HMAC-SHA-256 (FIPS 198-1 over FIPS 180-4, the RustCrypto `hmac`/`sha2` pair on the `digest` 0.10 line) under a per-process key from the OS CSPRNG (`getrandom`), the payload base64url (`base64`), in `interactive/mrtr/state.rs`. No primitive of our own, and nothing invented: a keyed standard MAC over bytes this server emitted. `sha2`, `getrandom` 0.4 and `base64` were already in the lock (oauth2, rmcp's tree, mcp-conformance-cli); `hmac` 0.12.1 is the one crate added, and `deny.toml` is unchanged |
| `http-body-util`, `tracing` | everything-server (floor shims) | Not used directly: documented minimal-versions floor repairs for under-specified third-party requirements (each names its culprit in the manifest; removable when upstream fixes) |
| `axum`, `hyper`, `hyper-util`, `futures` | trace-capture | The HTTP recording proxy ([ADR-0019](decisions/0019-a-recording-tap-is-not-a-gateway.md)): axum listens, hyper's legacy client forwards so bodies stream through as the endpoints sent them, `futures` splices a recorded prefix back onto a stream. All four were already in the tree (axum for the everything server; hyper and futures under axum and reqwest) |
| `tokio` | trace-capture | Child-process stdio, the listener, and signal relay; per-crate feature grant (`process`, `io-util`, `io-std`, `net`, `sync`, `signal`) |
| `hyper-rustls`, `rustls` | trace-capture (`tls` feature, default) | `https://` upstreams, `ring` provider, native roots. Chosen over reqwest's TLS features, which Cargo feature unification spread to the reference host and made it panic in workspace builds (ADR-0019 §4); `ring` brings the two duplicate versions `deny.toml` skips with its reason |
| `ring` | conformance-cli (`cli` feature) | `watch --otlp`'s trace and span ids, from the OS CSPRNG (`ring::rand::SystemRandom`). Already in the tree at the same version, as rustls's provider under trace-capture's `tls` feature, which this crate enables: no new crate, `deny.toml` unchanged. The OTLP export itself adds nothing: it is trace-capture's own hyper client (`http::client`), not the `opentelemetry` crates ([ADR-0021](decisions/0021-a-workbench-people-keep-open.md)) |
| `axum`, `futures`, `tokio`, `ring` | mcp-conformance-cli (`cli` feature) | `test`'s stdio bridge and `serve`'s workbench listen with axum; `ring` gives the workbench its per-launch secrets (`SystemRandom`) and each trace's SHA-256 (the verdict cache's key). All four were already in this binary's tree: `ring` as the recorder's TLS provider (rustls), at the same version, so no crate was added to `Cargo.lock`. Its archive (`tar.rs`), its dates (`clock.rs`) and its percent-decoding are a few dozen lines each and written in the crate rather than taken as dependencies |
| `reqwest`, `futures`, `sse-stream` | reference-host (`http` feature) | The SSE-resumption dance drives rmcp's **public** `StreamableHttpClient` seam (ADR-0009 §Amendment): `reqwest::Client` is the trait's only shipped implementation, and the seam's vocabulary is `futures` streams of `sse_stream::Sse` frames. All three version-mirror rmcp's own requirements and were already in the tree as its dependencies |

## Releases

- SemVer 2.0.0. All publishable crates share one version and release together
  (a2a-rust model). `#[non_exhaustive]` on protocol-facing types.
- Tag-triggered release workflow: version/CHANGELOG validation → full CI → packaging with
  SLSA build-provenance attestation → publish dry-run → GitHub Release with notes →
  crates.io publish in dependency order with index-propagation waits.
- **Trusted publishing (OIDC) only** to crates.io — no long-lived registry token exists to
  fall back to. a2a-rust also publishes via OIDC, but keeps a `CARGO_REGISTRY_TOKEN`
  fallback (its `release.yml`, verified 2026-09-24).
- `CHANGELOG.md` per Keep-a-Changelog for *code* releases. Plan documents carry no
  changelogs ([ADR-0001](decisions/0001-plan-documentation-model.md)).
- Deprecations in our public API follow the spirit of MCP's own lifecycle policy
  ([register 1.4](01-ecosystem-context.md)): a deprecated item documents its replacement and
  survives at least one minor release before removal; post-1.0, at least twelve months.

## Commits and PRs

- Conventional Commits with scopes (`feat(validator): …`, `ci(mutants): …`,
  `docs(plan): …`); imperative mood; bodies explain *why*.
- Every PR: standards checklist (headers, file caps, docs, tests, mutation gate), and an ADR
  added or updated when an architectural decision was made or revised.
- No PR merges red. No exceptions, including "it's just docs" — docs build with
  `-D warnings` too.

## Repository governance files

Created at M0, modeled on a2a-rust: `CONTRIBUTING.md` (gates, checklist, commit format),
`SECURITY.md` ([05-security-model.md](05-security-model.md)), `GOVERNANCE.md` (roles),
`RELEASING.md` (the process above), `CITATION.cff`, issue/PR templates.
