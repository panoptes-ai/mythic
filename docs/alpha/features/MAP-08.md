# MAP-08: Inspect, author, and correct semantic architecture relationships

## Outcome

The user can navigate and reshape an evidence-backed architecture explanation without losing corrections during refresh.

## Context

The human-authored model must survive analysis updates; this UI/editor responsibility is distinct from discovery and storage.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools.

## Scope

- Implement relationship inspection, concern navigation, grouping, correction, and candidate acceptance
- Record edit provenance and use existing schema/refresh contracts
- Expose revisions and unknowns in the selected UX

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A user traces a concern across behavior, application, system boundary, and source anchors
- [ ] **AC-02:** A correction preserves the previous interpretation and evidence while distinguishing human intent from observed behavior
- [ ] **AC-03:** User-authored groupings survive refresh unless their anchors become invalid, in which case they are flagged

### Edge cases / unhappy paths

- [ ] **AC-04:** New agent proposals cannot silently overwrite accepted human corrections
- [ ] **AC-05:** A renamed or missing anchor retains a visible unresolved reference
- [ ] **AC-06:** Unavailable source content remains inspectably unavailable rather than replaced with generated text

### Cross-cutting requirements

- [ ] **AC-07:** Keyboard operation and accessible relationship names are covered by DSK-03 integration checks
- [ ] **AC-08:** No UI edit grants execution permission or marks a proposed change implemented

## Delivery boundary

**Inputs:** Accepted, versioned outputs of MAP-05, MAP-07, UX-03, DSK-03.

**Outputs:** The user can navigate and reshape an evidence-backed architecture explanation without losing corrections during refresh.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-08.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- MAP-05: pending accepted artifact, interface, and revision; issue closure is insufficient.
- MAP-07: pending accepted artifact, interface, and revision; issue closure is insufficient.
- UX-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- DSK-03: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: MAP-02, REL-03, MAP-06

## Verification

- Use accepted UX examples to navigate, group, correct, reload, and refresh a fixture
- Exercise changed/missing anchors and conflicting incoming proposals
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Implementing analyzers, the core relation schema, or executing architectural edits.

## Linked dependencies

- [MAP-05](MAP-05.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-07](MAP-07.md) — must satisfy its relevant contract before this feature is Ready.
- [UX-03](UX-03.md) — must satisfy its relevant contract before this feature is Ready.
- [DSK-03](DSK-03.md) — must satisfy its relevant contract before this feature is Ready.
