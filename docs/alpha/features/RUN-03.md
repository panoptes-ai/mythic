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

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- RUN-02: pending accepted artifact, interface, and revision; issue closure is insufficient.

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
