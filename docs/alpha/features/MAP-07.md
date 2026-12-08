# MAP-07: Derive semantic relationships from source evidence

## Outcome

An analysis pipeline proposes typed architecture relationships with exact source anchors and honest coverage.

## Context

Analysis is a separate delivery from the relationship schema and user correction experience; keeping these independent prevents three incompatible architectures.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools.

## Scope

- Consume MAP-05 relationship/derivation contracts
- Implement a language-independent baseline plus replaceable analysis providers
- Produce attributed candidate relationships and a coverage report

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Annotated fixtures distinguish ownership, flow, and authority using the accepted relationship contract
- [ ] **AC-02:** Each candidate includes source revision, derivation method, supporting anchors, and explicit inference category
- [ ] **AC-03:** An unfamiliar stack accepts manual/agent-assisted evidence without an admission gate

### Edge cases / unhappy paths

- [ ] **AC-04:** Imports alone do not prove runtime calls or decision authority
- [ ] **AC-05:** Conflicting evidence produces competing candidates, not last-write-wins truth
- [ ] **AC-06:** Generated, unreadable, or unsupported sources are reported as excluded/unknown

### Cross-cutting requirements

- [ ] **AC-07:** External analysis is subject to SEC-06 context policy and consumes bounded resources
- [ ] **AC-08:** The pipeline emits proposals only; user correction and semantic acceptance are owned by MAP-08

## Delivery boundary

**Inputs:** Accepted, versioned outputs of MAP-01, MAP-05, SEC-06.

**Outputs:** An analysis pipeline proposes typed architecture relationships with exact source anchors and honest coverage.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-07.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- MAP-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- MAP-05: pending accepted artifact, interface, and revision; issue closure is insufficient.
- SEC-06: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: MAP-02, REL-03, MAP-06, MAP-08

## Verification

- Compare generated candidates with hand-annotated expectations across three differing stack shapes
- Replay stale analysis, conflicting sources, and denied egress; assert exact source anchoring
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Relationship schema design, UI navigation, universal semantic inference, and accepting an agent conclusion as fact.

## Linked dependencies

- [MAP-01](MAP-01.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-05](MAP-05.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-06](SEC-06.md) — must satisfy its relevant contract before this feature is Ready.
