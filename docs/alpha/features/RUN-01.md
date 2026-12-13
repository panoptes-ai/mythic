# RUN-01: Implement task lifecycle and capability-aware dispatch

## Outcome

The local runtime dispatches work through a common lifecycle with attributable state transitions.

## Context

Provider-specific processes need a shared execution model without pretending identical semantics.

Epic: [RUN](../epics/RUN/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change. This feature contributes by delivering: the local runtime dispatches work through a common lifecycle with attributable state transitions.

## Scope

- Implement task IDs, state machine, dispatch, cancellation requests, terminal states, and idempotent commands
- Validate policy and adapter capability before starting

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A fake adapter completes a contract and records ordered lifecycle events
- [ ] **AC-02:** Repeated dispatch/cancel commands do not start duplicate work

### Edge cases / unhappy paths

- [ ] **AC-03:** Invalid transitions are rejected and retained for diagnosis
- [ ] **AC-04:** A provider disconnect yields unknown/interrupted state rather than a false success

### Cross-cutting requirements

- [ ] **AC-05:** Each transition has a task ID, contract version, and event identity so retries cannot produce unattributable execution.
- [ ] **AC-06:** Policy rejection occurs before process launch and terminal failure cannot be overwritten by a late success event.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-02, SEC-02, SEC-03.

**Outputs:** The local runtime dispatches work through a common lifecycle with attributable state transitions.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/RUN/README.md
- docs/alpha/features/RUN-01.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- FMT-02 v0 accepted by the workspace user at `ad2821465d94cd31c8dca3b56280ba43f8b312d6` ([acceptance](conductor://workspace?id=a23428b7-5f34-4858-bf35-9425b4b7f58e&session=9a2aafe0-89d8-4139-b7ea-199308e76c54)). Consume the [request and offer schemas, semantics and decisions](https://api.github.com/repos/panoptes-ai/mythic/git/trees/5a240e5913c8bc65954e5299c78d915856d4fd52), [conformance traces](https://api.github.com/repos/panoptes-ai/mythic/git/trees/f9eba708bb690642b80ecd6f3748227485521883) and [Rust checker](https://api.github.com/repos/panoptes-ai/mythic/git/trees/fc185373914f5205ca7df1aeae437bb448fc8d54). Bind dispatch and replay to one operation revision and retain unknown completion after disconnect.
- SEC-02 [accepted by the workspace user](conductor://workspace?id=41ff7093-6d23-4e26-b453-a0acd88abbac&session=a84a559e-3584-4c70-8649-f288808fb86b) at `851027493512a979948b7f101f41d6f32f3a1f84` for the fixed offline marker only. The [crate, AC evidence and failure fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/36f0993e92eb5af8c78f615afe738dd5122ee730) cover Debian 13 arm64 in a disposable container and macOS 27.2.1 arm64 with an explicit exception for local disposable directories. General native commands remain blocked. Use `src/lib.rs` to check a validated exchange against current host policy. `Decision` records operation and policy revisions, scope and enforcement limits. A preview cannot dispatch. Deduplicate across jobs and retain unknown outcomes. Ready review remains pending.
- SEC-03 received [user acceptance](conductor://workspace?id=1da0763b-2c1a-4cfd-ad8d-7858570c62d3&session=c1f58391-9038-4fe9-aff8-5cd6d933ab85) at `c907b0342bf339be795a84b562c1ddc4b07f1041`. In [`crates/mythic-audit`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/87cbc334d6ee5f73d9ae72a7e03067d6abf30af0), `Writer::append` returns a checkpoint the host must retain independently. `History::verify` covers only the anchored prefix, `recover` trims only a torn tail and `export` returns up to 256 covered entries. A complete unanchored frame blocks writes. See `src/lib.rs` and run `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history` for provenance, integrity and recovery cases. Bind the actor, contract, operation and evidence revisions. Retain denials and keep a disconnected process unknown even if the provider claims success. SEC-02’s changing `policy_revision` is distinct from `Entry::policy_version` (v0). The host still needs to link that revision to each event.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: RUN-02, RUN-04, RUN-06

## Verification

- Run state-machine tests with reordered, duplicate, and missing events
- Verify no process launches when policy or capabilities fail
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Cloud execution, provider-specific auth, or automatic agent quality scoring.

## Linked dependencies

- [FMT-02](FMT-02.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-02](SEC-02.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-03](SEC-03.md) — must satisfy its relevant contract before this feature is Ready.
