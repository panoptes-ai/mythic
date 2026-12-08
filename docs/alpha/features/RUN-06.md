# RUN-06: Schedule parallel tasks within user-configured resource budgets

## Outcome

The scheduler enforces explicit concurrency and local resource policies without tying execution to UI activity.

## Context

Budget scheduling was bundled with lifecycle recovery; a separate owner makes throughput and admission behavior testable.

Epic: [RUN](../epics/RUN/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change.

## Scope

- Define admission/queue behavior consuming effective policy
- Implement concurrency budgets and supported local resource controls
- Expose unsupported hard limits distinctly from advisory measurements

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Tasks are admitted up to the configured concurrency limit and queued work advances when capacity releases
- [ ] **AC-02:** Budget changes apply with documented semantics to queued and running tasks
- [ ] **AC-03:** Quiet or held views do not pause otherwise admissible work

### Edge cases / unhappy paths

- [ ] **AC-04:** Cancellation and failed launch release capacity exactly once
- [ ] **AC-05:** An unenforceable requested hard resource limit cannot silently become an enforced guarantee
- [ ] **AC-06:** Starvation and queue overflow produce the documented bounded behavior

### Cross-cutting requirements

- [ ] **AC-07:** Effective budget provenance is inspectable and does not increase execution permissions
- [ ] **AC-08:** Scheduling metrics distinguish local waiting from provider/network latency

## Delivery boundary

**Inputs:** Accepted, versioned outputs of RUN-01, SEC-01.

**Outputs:** The scheduler enforces explicit concurrency and local resource policies without tying execution to UI activity.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/RUN/README.md
- docs/alpha/features/RUN-06.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- RUN-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- SEC-01: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: RUN-04, CDX-02, CLD-02, CFG-02, REL-01

## Verification

- Use a deterministic fake runtime to test admission, fairness policy, cancellation races, and limit changes
- Run a bounded soak to verify queue/memory behavior and no duplicate starts
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Restart recovery, provider billing limits, or promising OS limits unsupported on the tested platform.

## Linked dependencies

- [RUN-01](RUN-01.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-01](SEC-01.md) — must satisfy its relevant contract before this feature is Ready.
