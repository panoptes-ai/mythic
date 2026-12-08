# MAP-06: Correlate observed execution with architecture claims

## Outcome

The operator can follow an actual executed flow and distinguish observations from inferred architecture.

## Context

Following behavior was one of three confirmed modes of doing. Passing test output alone does not explain where an action traveled.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. The operator can follow an actual executed flow and distinguish observations from inferred architecture.

## Scope

- Define an open observation-import contract for spans/events and source mappings
- Capture a bounded instrumented fixture execution and support externally supplied trace evidence
- Navigate observed events against the matching revision and architecture model

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An action in a running fixture yields an ordered or causally linked trace navigable to components and decision links
- [ ] **AC-02:** Trace evidence identifies build/source revision, environment, collector, and collection interval
- [ ] **AC-03:** Observed calls/data transitions are shown separately from unobserved inferred edges

### Edge cases / unhappy paths

- [ ] **AC-04:** Missing spans, clock skew, and unsupported instrumentation show incomplete coverage rather than a fabricated total order
- [ ] **AC-05:** Events from another revision or concurrent workspace cannot be attached as current evidence
- [ ] **AC-06:** Sensitive payloads are excluded/redacted at collection, with coverage impact visible

### Cross-cutting requirements

- [ ] **AC-07:** Trace collection is opt-in/configurable, bounded, and subject to local execution and provider-egress policy
- [ ] **AC-08:** The import format is project-independent; unsupported auto-instrumentation must not block opening or modeling a project

## Delivery boundary

**Inputs:** Accepted, versioned outputs of MAP-05, ACT-03, MAP-07, MAP-08.

**Outputs:** The operator can follow an actual executed flow and distinguish observations from inferred architecture.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-06.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- MAP-05: pending accepted artifact, interface, and revision; issue closure is insufficient.
- ACT-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- MAP-07: pending accepted artifact, interface, and revision; issue closure is insufficient.
- MAP-08: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-03

## Verification

- Run a fixture across two components, drop/reorder spans, and verify navigation and coverage warnings
- Import a trace for a prior revision and verify it stays attached there while live work advances
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Universal auto-instrumentation, production observability hosting, or treating every runtime as instrumentable.

## Linked dependencies

- [MAP-05](MAP-05.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-03](ACT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-07](MAP-07.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-08](MAP-08.md) — must satisfy its relevant contract before this feature is Ready.
