# RUN-03: Cancel local tasks and confirm process-tree termination

## Outcome

A user can cancel one task with truthful termination acknowledgment while unrelated work continues.

## Context

Long-running parallel work must remain controllable without disrupting unrelated tasks.

Epic: [RUN](../epics/RUN/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change. This feature contributes by delivering: a user can stop work and recover the application without orphaning or misreporting agent execution.

## Scope

- Implement idempotent cancellation request, escalation, and process-tree cleanup
- Distinguish requested, acknowledged, and verified termination using owned process identity

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Cancelling one task leaves another running and records the actual stop outcome
- [ ] **AC-02:** Repeated cancellation does not terminate unrelated processes or duplicate cleanup

### Edge cases / unhappy paths

- [ ] **AC-03:** Unresponsive children escalate through documented supported termination behavior
- [ ] **AC-04:** PID reuse cannot target an unrelated process
- [ ] **AC-05:** A disconnected harness remains stopping/unknown until termination is verified

### Cross-cutting requirements

- [ ] **AC-06:** Cancellation observes current authority and records actual effects without implying rollback
- [ ] **AC-07:** Partial cleanup preserves user-modified files and reports remaining owned resources

## Delivery boundary

**Inputs:** Accepted, versioned outputs of RUN-02.

**Outputs:** A user can cancel one task with truthful termination acknowledgment while unrelated work continues.

**Ownership:** Own cancellation and actual process termination. RUN-05 owns restart; RUN-06 owns scheduling limits.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/RUN/README.md
- docs/alpha/features/RUN-03.md
- CONTRIBUTING.md
- src/README.md
- crates/mythic-workspace/README.md
- crates/mythic-workspace/src/lib.rs
- crates/mythic-workspace/tests/isolation.rs
- crates/mythic-runtime/README.md
- crates/mythic-enforcement/README.md
- docs/spec/mythic-execution/v0/README.md

### Readiness review

RUN-02 supplies job identity and guarded workspace removal. RUN-01 simulates cancellation. This ticket must demonstrate actual termination of a bounded tree of owned test processes on both platforms. RUN-05 cannot authorize a signal.

### Owned deliverables

- Create `crates/mythic-cancellation/Cargo.toml` with a local `[workspace]`, Rust 1.100.1 and root-equivalent lints. Include a Cargo-generated lockfile and a local `/target/` ignore rule.
- Implement live cancellation, escalation and termination evidence in `src/lib.rs` and internal modules. Keep synthetic inputs in `fixtures/`, integration cases in `tests/termination.rs` and limits, recovery and AC evidence in `README.md` within that crate.

### Startup steps

- Claim RUN-03 on current main containing this handoff. Record HEAD and check for drift from planning revision `b35e14dfebc7ccb09a68eaf29688b8a50481437d`. Run the prerequisite checks before implementation.
- Use the authenticated host's RUN-02 `Job` with its complete `binding` and exact `operation` revision. Distinguish each launch of the same job. A PID, path, branch or stored claim alone cannot identify a live process. Keep process evidence internal to this crate. Neither runtime ticket requires the other's proposed API.
- On a blocking worker, supervise only trusted test helpers in private disposable directories. Pin ownership from launch through exit. Bound descendants, runtime, output and inherited resources. Use fixed executables and arguments with a clean environment. Arrange independent teardown even on fixture failure.
- Record request, acknowledgment, escalation, observed exit and cleanup separately. Make repeated cancellation idempotent. Recheck current host authority and exclusive ownership after waits and before each effect. Do not act on a numeric identifier that could have been reassigned.
- Confirm the whole owned tree has stopped and reap owned children. Keep unverified descendants, lost custody or unsupported platform guarantees explicit. Preserve earlier effects. Report stopping or unknown when the harness disconnects without proof.
- Only after confirmed quiescence and explicit disposition may the host call `Project::cleanup`. Check both `Effect::Remove` approvals independently. Preserve changed work and report `remaining()` on partial failure.

### Behavior examples

- Cancel one of two active trees twice. Only the selected tree stops. A late duplicate changes neither the surviving task nor cleanup history.
- A parent acknowledges and exits but a child ignores the request. Escalate within the authorized bound and require independent confirmation of child exit. A timeout alone leaves termination unknown.
- Substitute process identity or revoke approval at a barrier before escalation. Issue no signal against the replacement. Preserve a user edit made before removal.

### Verification commands and procedures

- Run `git rev-parse HEAD:crates/mythic-workspace`. Match the accepted tree below and stop on drift. Run `cargo test --manifest-path crates/mythic-workspace/Cargo.toml --locked --all-features`. Expect two unit and 24 integration cases to pass with local Git.
- After creating the crate, run `cargo fmt --manifest-path crates/mythic-cancellation/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-cancellation/Cargo.toml --locked --all-features --all-targets -- -D warnings`, `cargo build --manifest-path crates/mythic-cancellation/Cargo.toml --locked --all-features` and `cargo test --manifest-path crates/mythic-cancellation/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux. Record both environments.
- Run `cargo test --manifest-path crates/mythic-cancellation/Cargo.toml --locked --test termination` in the implementation. Use a bounded test-only Rust helper under `src/bin/` or `tests/` with explicit readiness barriers. Independently observe live and stopped descendants and an unrelated survivor. Exercise disconnect, duplicate requests, parent-first exit, escalation, revoked authority, cleanup interruption and deterministic PID reuse without targeting unrelated OS processes. Record real platform evidence separately from simulations.

### Prerequisite artifacts

- RUN-02 received [user acceptance](conductor://workspace?id=ccb28adb-3729-4d7f-a39a-c3a6ce4314d7&session=3f1e9eea-43bb-4222-ac30-a616d4137f9b) at `5fa18694fa7473d1e6e09fcadf5a44e64f16ffdb` for the [managed workspace library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/0cc2e9a61a40546f69245337814e61fb37163f40). See the [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/6b78b0d5e73eab022d6196bf6ab06b6de14dec62) and [host and recovery rules](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/3e830a9a6e7ea7e72bd23798beb86dc3b7473b41). Match the original `Job` and confirm quiescence independently before authorizing both `Effect::Remove` checks. `Project::cleanup` refuses changed files or lost retention. Inspect `remaining()` after failure. Paths alone do not establish ownership. Run `cargo test --manifest-path crates/mythic-workspace/Cargo.toml --locked --all-features` for [24 integration cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/65ba97eb5f4113c738369cbcd2d72011bc6004d9) and [two fault tests](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/fbe71f234e1139c9a3c6ccd09664f858712c6fa3).

### Decision authority

Choose internal types, native ownership mechanisms and bounded escalation timing. Document the supported process topology and gaps. No general command launcher, repository execution, provider access, policy changes, restart, scheduling, rollback or UI. Leave predecessors unchanged.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give CDX-02 and CLD-02 the cancellation and disconnect evidence, ACT-03 and ACT-06 the cleanup rules, CFG-02 the escalation limits, ACT-05 the boundary between stopping and compensation, and SEC-05 the authority rechecks and revocation cases. Include accepted revisions, commands and remaining blockers for each. Reserve `handoffs` before editing shared metadata. Keep successors blocked for separate review.

Direct successors: CDX-02, CLD-02, ACT-03, CFG-02, ACT-05, ACT-06, SEC-05

## Verification

- Cancel cooperative and unresponsive process-tree fixtures and verify actual liveness
- Inject duplicate requests, disconnected harnesses, PID reuse, and cleanup failures
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Restart reconciliation (RUN-05), concurrency/resource scheduling (RUN-06), or reversing completed side effects.

## Linked dependencies

- [RUN-02](RUN-02.md) — must satisfy its relevant contract before this feature is Ready.
