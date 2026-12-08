# RUN-05: Reconcile durable task state after restart

## Outcome

Restart distinguishes live, finished, interrupted, and unknown tasks without attaching to unrelated processes.

## Context

Restart reconciliation is not the same deliverable as cancellation or scheduling limits.

Epic: [RUN](../epics/RUN/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change.

## Scope

- Persist restart identity and checkpoints
- Reconcile provider/process evidence on boot using negotiated resume capability
- Expose recoverable versus unknown work without rerunning side effects

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A known live task is reattached only when process and provider identity evidence match
- [ ] **AC-02:** An unsupported resume mode is reported without silently restarting the task
- [ ] **AC-03:** Finished and interrupted tasks preserve exact candidate revisions and operation history

### Edge cases / unhappy paths

- [ ] **AC-04:** PID reuse cannot attach to or terminate an unrelated process
- [ ] **AC-05:** Corrupt checkpoints and partial writes do not fabricate completion
- [ ] **AC-06:** Restart retries cannot duplicate a command whose side effects are uncertain

### Cross-cutting requirements

- [ ] **AC-07:** Reconciliation uses current authority and does not execute commands from untrusted stored records
- [ ] **AC-08:** Unrelated tasks and user worktrees remain untouched by recovery

## Delivery boundary

**Inputs:** Accepted, versioned outputs of RUN-02, SEC-03.

**Outputs:** Restart distinguishes live, finished, interrupted, and unknown tasks without attaching to unrelated processes.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/RUN/README.md
- docs/alpha/features/RUN-05.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- RUN-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- SEC-03: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: CDX-02, CLD-02, REL-02

## Verification

- Kill the app/provider before and after checkpoints and compare recovered state with actual effects
- Test PID reuse, corrupted checkpoints, unsupported resume, and repeated restarts
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Cancellation escalation, resource scheduling, and unconditional provider session resume.

## Linked dependencies

- [RUN-02](RUN-02.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-03](SEC-03.md) — must satisfy its relevant contract before this feature is Ready.
