# MAP-03: Incrementally reconcile evidence freshness and competing states

## Outcome

The model remains truthful as parallel and external changes arrive.

## Context

A stale diagram must not continue looking like verified current architecture.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: the model remains truthful as parallel and external changes arrive.

## Scope

- Implement dependency-driven invalidation and incremental refresh
- Distinguish proposed, working, tested, integrated, and observed states
- Expose competing branches and analysis backlog

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An edit invalidates affected claims and preserves unaffected evidence
- [ ] **AC-02:** The user can compare a held state with latest state and inspect differences

### Edge cases / unhappy paths

- [ ] **AC-03:** Delayed analysis is labeled stale/pending with its source revision
- [ ] **AC-04:** Conflicting branch observations do not collapse into a nonexistent combined architecture

### Cross-cutting requirements

- [ ] **AC-05:** Every displayed claim identifies the state/revision it describes and whether analysis is current, pending, or stale.
- [ ] **AC-06:** Refresh scheduling observes UX-01 resource budgets and does not stop unrelated agents to make the model appear current.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of MAP-02, RUN-04.

**Outputs:** The model remains truthful as parallel and external changes arrive.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-03.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- MAP-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-04: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: ACT-03, CFG-03, REL-01, ACT-04, ACT-06

## Verification

- Replay parallel source events and verify freshness against a full recomputation
- Test stale results arriving after newer analysis and ensure they cannot replace it
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Unbounded real-time guarantees or assuming tested means deployed.

## Linked dependencies

- [MAP-02](MAP-02.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-04](RUN-04.md) — must satisfy its relevant contract before this feature is Ready.
