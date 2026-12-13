# SEC-03: Record auditable operations and verify integrity boundaries

## Outcome

Intent, authorization, execution, and evidence are linked in an inspectable operation history.

## Context

A Git commit or agent assertion alone does not prove an authorized or verified action.

Epic: [SEC](../epics/SEC/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: intent, authorization, execution, and evidence are linked in an inspectable operation history.

## Scope

- Implement ordered append records with content integrity and separate observed/provider-claimed evidence
- Provide verification and export
- Document trusted anchors, retention, and limitations against truncation or owner tampering

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An operation traces to its initiating actor, contract, effective authority, revision, and evidence
- [ ] **AC-02:** History verification detects altered records relative to a retained trusted checkpoint

### Edge cases / unhappy paths

- [ ] **AC-03:** Incomplete writes recover without fabricating successful completion
- [ ] **AC-04:** Missing checkpoints or truncated history are reported as unverifiable rather than tamper-proof

### Cross-cutting requirements

- [ ] **AC-05:** Audit verification reports its trusted checkpoint and its inability to prove history before an untrusted or missing anchor.
- [ ] **AC-06:** Agent-authored success claims remain distinct from locally observed process results and independently executed checks.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-03, SEC-01.

**Outputs:** Intent, authorization, execution, and evidence are linked in an inspectable operation history.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-03.md
- CONTRIBUTING.md
- src/README.md
- docs/spec/mythic-authority/v0/README.md
- docs/spec/mythic-authority/v0/policy.json
- fixtures/mythic-authority/v0/cases.json
- docs/spec/mythic-execution/v0/README.md
- fixtures/mythic-execution/v0/traces.json
- docs/spec/mythic-format/v0/README.md
- tools/mythic-inspect/README.md
- tools/mythic-inspect/tests/cli.rs

### Owned deliverables

- Own only `crates/mythic-audit/`. Create a Rust 1.100.1 library with a local `[workspace]`, the root package and lint settings declared locally, a Cargo-generated lockfile, `/target/` in its own `.gitignore` and a README with AC evidence. Leave the application workspace and other crates unchanged.
- Expose ordered append, verification against a caller-retained checkpoint, recovery and bounded export in `src/lib.rs`. Keep synthetic histories and interruption tests in `tests/`. Document checkpoint custody, retention and unverifiable intervals.

### Startup steps

- Claim SEC-03 from current main containing this packet (planning baseline ebf562f6d0fdac66d0ca03a2b0211f1b025cae69). Record HEAD and compare the pinned inputs below before editing. The SEC-01 trees include the acceptance annotations. Treat the examples as data only.
- Trace a v0 operation through authority resolution and evidence. Retain actor, contract, operation and evidence revisions, resolved authority or its absence, effective scope, class and reason. Separate provider claims, local observations and independent checks.
- Use a disposable local store and an independently retained checkpoint. Define ordering, concurrent append and interruption behavior. Keep audit integrity metadata separate from portable v0 records. Use the inspector only for the portable portion.

### Behavior examples

- `secret-use` records the denied operation, resolved revision 1, empty scope and `outside-grant` without raw inputs. An unresolved authority retains the requested reference and no resolved revision. A reported success alone cannot establish verification.
- Against a retained checkpoint, altering, reordering or deleting a covered entry must prevent verification. Without a trusted anchor report unverifiable history. An interrupted append cannot manufacture success.

### Verification commands and procedures

- From the repository root run `cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --` and expect 13 passing traces. These exercise only the simulated contract.
- Once the crate exists, run `cargo fmt --manifest-path crates/mythic-audit/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-audit/Cargo.toml --locked --all-features --all-targets -- -D warnings`, `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --all-features`. Expect exit 0 for each.
- Run `cargo test --manifest-path tools/mythic-inspect/Cargo.toml --locked --test cli exact_replay_and_conflicts_in_both_orders` and expect one passing test. For exported v0 arrays run `cargo run --manifest-path tools/mythic-inspect/Cargo.toml --locked -- inspect --json -` with the array on stdin. Expect exit 0 for valid partial exports and exit 1 for conflicting revisions.
- In the new `tests/history.rs` race two writers at a barrier, interrupt and reopen at each persistence boundary, then verify original and altered copies with and without the external checkpoint. Compare order, covered range and provenance. Scan store, exports and errors for synthetic sensitive markers. Require zero disclosures.

### Prerequisite artifacts

- FMT-03 v0 [inspector tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac01f396b49bdfafcef9322b73d6587ddfc6addd) at `58d49635ac308aafb9dc6efcd4abd8de5f824adc` received [user acceptance](conductor://workspace?id=bf26eecc-35fb-44f8-8606-0bdec04e8067&session=fb542b50-e0ce-42cf-9f18-04389ae9f05d) on 2026-12-12. Use `mythic-inspect inspect --json -` for a record array or `request` and `offer` for one envelope each. See the [CLI codes](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b9515cb0567bc75860cbaf8ee7ca13c63b090ed4) and [JSON and text goldens](https://api.github.com/repos/panoptes-ai/mythic/git/trees/24f08b1bcd58cf2b2838b3beca6f8305a552a2eb). Exit 0 includes partial exports, 1 rejects input and 2 signals a usage or operational failure. Reject `revision_conflict` in either input order. Structural validation cannot establish audit integrity or detect omitted history.
- SEC-01 v0 received [user acceptance](conductor://workspace?id=1a3f4eec-544e-4b8d-b6a5-7f86c757a40f&session=75ef229c-7e59-47c3-a940-6fd91068467f) at `66f93e53d9ba428ec6c6cdd971c312f0b4fa7017`. Use the [policy and decision table](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac24d8375613c1368113a26830fad6fe147a6402) and [denial fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/c106b67d437ac15f8d49003ab5e358060a8d4bf9). Native enforcement remains unproven on macOS and Linux. Record the operation, resolved authority revision, scope, class and reason even on denial. Exclude raw paths, commands and secrets.

### Decision authority

Choose internal storage and integrity primitives. Document trust in the checkpoint holder and limits against owner tampering. No changes to portable schemas, repository layout, inspector, runtime or authority. Audit data cannot grant access.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give all six direct successors the accepted append, recovery, verification and export interfaces, checkpoint assumptions, provenance examples, failure fixtures and residual limitations.

Direct successors: RUN-01, MAP-02, REL-02, MAP-04, SEC-05, RUN-05

## Verification

- Tamper, reorder, remove, and truncate fixture records and inspect verifier output
- Verify audit writes do not expose secrets and failed operations remain represented
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Absolute tamper-proof guarantees or enterprise compliance certification.

## Linked dependencies

- [FMT-03](FMT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-01](SEC-01.md) — must satisfy its relevant contract before this feature is Ready.
