<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright 2026 Tom F. (https://github.com/tomtom215) -->

# Session handoff — 2026-12-29

A working record for the next session, not a plan document: it is dated, it is exempt from the
living-document gates, and [the roadmap](../plan/06-roadmap.md) still owns milestone status. Delete
it when its items are done or moved there. It replaces the 2026-11-19 handoff (last rewritten
2026-11-22, for the `0.7.1` release), whose open items are either done below or carried into
"Not done".

Branch: `claude/wizardly-darwin-39p2yp`, on `origin`, from `main` after `0.7.1`. One session,
three commits, on 2026-12-29: the work, then two fixes CI asked for (the rustls floor; the
semver declaration, twenty screenshot baselines and one stale falsifier). The request: audit what the project is and claims, bring dependencies,
toolchain and the official suite to their state as of 2026-12-28, and complete what that
exposes, with every figure traced to a command.

## Do this first

1. **CI is green on the branch head (`1a3aa7f9`): 34 of 34 checks, read from the API on
   2026-12-29.** That covers the Windows and macOS clippy and test legs, the floors job
   (which failed on the first push below `rustls 0.23.48`, where the `deprecated`
   expectation in `connect.rs` is unfulfilled; the floor moved), semver, visual, the
   conformance job and the rest. The cross-architecture job is on the schedule, not on push,
   and was not run. Manifests changed this session: `http >= 1.2` (reference host, now
   feature `http` rather than `oauth`), `nix >= 0.32`, `jsonschema >= 0.60.1, < 0.68`,
   `rmcp >= 3.17.0, < 4`, `rustls >= 0.23.48`.
2. **The `2026-07-28` ratchet reads 119 passing / 0 failing / 0 warnings over 37
   scenarios** (`conformance/draft-readiness.json`, re-recorded with `BLESS=1`), up from
   95 / 14 / 2 earlier the same day. The fourteen were the SEP-2322 and SEP-2575 diagnostic
   tools `0.2.0` expects; they exist now (`crates/mcp-everything-server/src/interactive/
   diagnostics.rs`, listed only at `2026-07-28`), on a reworked MRTR seam
   (`interactive/mrtr.rs`: `Session::gather` asks for several keys, validates each answer
   against rmcp's result type, re-asks only the missing ones; `mrtr/state.rs` signs the
   `requestState` with HMAC-SHA-256 under a per-process key, so a tampered one is `-32602`).
   The contracts they were built to are in [register row 2.15](../plan/01-ecosystem-context.md).
   Four crates entered the server's manifest for it (`hmac`, `sha2`, `getrandom`,
   `base64`; only `hmac` is new to the lock). The same lock change moves `errno`,
   `tempfile` and `winapi-util` from `windows-sys` 0.52.0 to the 0.61.2 already locked:
   adding `hmac` made cargo re-resolve, each of the three admits both versions, and the
   resolver took the highest locked one. Verified by applying the manifest diff alone to
   the parent commit and running `cargo metadata --offline`, which reproduces the move;
   nothing new was fetched, and `ring` 0.17.14 still uses 0.52.0, so both versions stay.
   The three draft captures were re-recorded
   (`corpus/draft/captured/*2026-07-28*`) and the goldens re-blessed. Should a later change
   move the ratchet again, re-record with `BLESS=1 cargo xtask draft-readiness` in the same
   commit.
3. **rmcp 3.17.0 was taken inside the seven-day cooldown by hours** (published
   2026-12-22 13:53 UTC; the lock was written 2026-12-29 ~06:00 UTC). It is outside from
   2026-12-29 13:53 UTC. Nothing to do unless a yank or advisory appears; `cargo audit` runs
   on schedule. rustix 1.1.7 (2026-12-22 00:41 UTC) was outside when checked. Every other
   crate in the three lockfiles was checked against crates.io's `created_at`
   (`Cargo.lock`: 307 packages; `interop/rust/Cargo.lock`: the 57 that differ from the root
   lock, 18 of them pinned back; `fuzz/Cargo.lock` earlier in the session).

## Done and verified

Figures are from the commands named; the gate logs are not committed.

- **Official suite `0.2.0`** (`latest` since 2026-12-17; `alpha` still `0.2.0-alpha.12`) for
  both pins. `cargo xtask conformance`: exit 0 — server leg 33 scenarios, 92 checks, 0
  failing; wire-schema agreement 34/34 sessions, 0 divergences; requirement agreement with
  the one `LIFE-003` entry re-explained (its probe moved from `dns-rebinding-protection`,
  fixed upstream in `0.2.0`, to `server-initialize`); client leg: stdio smoke, 5 protocol
  scenarios (`json-schema-2020-12-preservation` is new, 9/9), 28 `auth/*` scenarios, 930
  checks, 0 failing; client agreement 5/5 sessions; capture, exerciser and product legs
  green. `conformance/expected-failures.yaml` is empty.
- **The auth leg had a hole.** At `--spec-version 2025-11-25` the `0.2.0` runner skips a
  scenario outside its window with exit 0 and no `checks.json`; 14 of the 28 read as passed
  for one run. The gate now passes `--force` and fails on a missing `checks.json`
  (`xtask/src/conformance/client.rs`). Forced, all 14 pass (each measured by hand first).
  At `--spec-version 2026-07-28` the same scenarios' MCP side is stateless and the host
  cannot start a session (`-32020`, "Missing MCP-Protocol-Version header", after all twelve
  authorization checks of `iss-supported` passed): the `2026-07-28` client lifecycle is a
  gap, recorded in `suite.rs`.
- **Reference host fix** (`resume.rs`): `MCP-Protocol-Version` on every request after
  `initialize` in the SSE-resumption dance. Found by the validator (`LIFE-018`, `TRAN-017`)
  once the `0.2.0` `sse-retry` fixture negotiated `2025-11-25`. Scripted-seam test asserts it.
- **Draft ratchet re-recorded** at 37 scenarios / 95 / 14 / 2 (the runner's own total says
  "97 passed, 14 failed", counting warnings as passes). Five `validator-only` wire-schema
  divergences, all the runner's deliberate invalid probes, recorded under the new ledger
  class `deliberate-probe` with links to the `v0.2.0` sources.
- **Rust 1.101.0** pinned; MSRV 1.88 kept; clippy clean on both, three legs each, with
  documented `allow(clippy::significant_drop_tightening)` at the sites rmcp 3.17.0's
  `Peer` (now holding a `std::sync::Mutex`) made the lint fire.
- **Dependencies** per CHANGELOG `Unreleased`. `cargo deny --all-features check`: advisories,
  bans, licenses, sources all ok, no warnings. RUSTSEC-2026-0592/0649/0650/0659 and four
  yanked releases left the lock.
- **Registry**: `cargo xtask spec-drift` exit 0 (363 MUST / 196 SHOULD / 100 MAY across 25
  pages at `2026-07-28`); `PROG-020` added; three quotes refreshed; vendored `2026-07-28`
  schema at spec commit `b01915d4`; censuses corrected.
- **Register**: `cargo xtask register-currency --check` — all 82 rows within 90 days. Rows
  re-verified this session from primary sources: 1.5a/b/c (the changelog grew to 10 Major,
  18 Minor), 1.5i, 2.3, 2.4, 2.13, 2.15, 2.18, 3.1, 3.6, 3.10, 3.11, 3.13, 4.9.
- **Cross-SDK matrix** regenerated for the new pins (`cargo xtask sdk-matrix`); verdict
  columns unchanged, only versions moved.
- **Docs**: CHANGELOG `Unreleased`; `03-conformance-strategy` §version policy and
  §wire-schema; `04-engineering-standards` (`rmcp-macros` row); `06-roadmap` draft-readiness
  row; READMEs (root, four crates); book `revisions.md`, `testing.md`; `deferrals.json`
  (`suite-0-2-0-stable-pin-bump` removed as done, `chrono-unmaintained` re-stated,
  `mcp-events-extension` added).

## Not done

- **The `2026-07-28` client lifecycle in the reference host** (stateless `server/discover`,
  per-request `_meta`), which would let the eleven `2026-07-28` `auth/*` scenarios run at
  their own revision and open a client-side draft ratchet. Not started.
- **The cross-architecture job.** Scheduled, not run on push; the QEMU binary names were
  changed from the Debian package's file list, not from a run.
- Carried from the 2026-11-19 handoff, still open: `check`'s end-to-end tests on Windows
  (`#[cfg(unix)]`); the truth pass over ADR-0009/0011 and the charter's five-artifact
  description; `prober` and the stale exclusion rationales; `reuse lint` as a CI job.
- Register rows for the chrono advisory and the `0.2.0` runner's `--force` semantics were
  not added; the facts live in `deny.toml`, `deferrals.json` and `suite.rs`.

## Observations

- **The runner's silent skip is the kind of failure this project exists to catch**, and the
  gate missed it for one run because it trusted an exit code. The fix is a count of the
  artifacts a run must leave, not a parse of its output. The same shape would serve the
  server leg if the runner ever skips there.
- **A pin bump is a measurement, not a version edit.** Of the five changes `0.2.0` forced
  (auth skip, `sse-retry` header, `json-schema` plan, the moved `LIFE-003` probe, the
  deliberate probes), four were found by running the gate and reading its artifacts, none by
  reading the release notes.
- **The cooldown needs a clock, not a date.** Two crates sat within hours of the boundary;
  compare timestamps to "now minus seven days", and write the timestamp down.
