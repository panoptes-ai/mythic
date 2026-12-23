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

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/RUN/README.md
- docs/alpha/features/RUN-03.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Review native process identity, confirmed termination, escalation, revocation and partial cleanup. RUN-02 supplies no process control. A separate factory scope is required.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- RUN-02 received [user acceptance](conductor://workspace?id=ccb28adb-3729-4d7f-a39a-c3a6ce4314d7&session=3f1e9eea-43bb-4222-ac30-a616d4137f9b) at `5fa18694fa7473d1e6e09fcadf5a44e64f16ffdb` for the [managed workspace library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/0cc2e9a61a40546f69245337814e61fb37163f40). See the [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/6b78b0d5e73eab022d6196bf6ab06b6de14dec62) and [host and recovery rules](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/3e830a9a6e7ea7e72bd23798beb86dc3b7473b41). Match the original `Job` and confirm quiescence independently before authorizing both `Effect::Remove` checks. `Project::cleanup` refuses changed files or lost retention. Inspect `remaining()` after failure. Paths alone do not establish ownership. Run `cargo test --manifest-path crates/mythic-workspace/Cargo.toml --locked --all-features` for [24 integration cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/65ba97eb5f4113c738369cbcd2d72011bc6004d9) and [two fault tests](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/fbe71f234e1139c9a3c6ccd09664f858712c6fa3).

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: CDX-02, CLD-02, ACT-03, CFG-02, ACT-05, ACT-06, SEC-05

## Verification

- Cancel cooperative and unresponsive process-tree fixtures and verify actual liveness
- Inject duplicate requests, disconnected harnesses, PID reuse, and cleanup failures
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Restart reconciliation (RUN-05), concurrency/resource scheduling (RUN-06), or reversing completed side effects.

## Linked dependencies

- [RUN-02](RUN-02.md) — must satisfy its relevant contract before this feature is Ready.
