# GIT-03: Merge concurrent metadata and preserve recoverable conflicts

## Outcome

Parallel branches can reconcile product records without silently losing competing decisions.

## Context

Agents may alter different code files while making incompatible claims about shared responsibilities.

Epic: [GIT](../epics/GIT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: parallel branches can reconcile product records without silently losing competing decisions.

## Scope

- Implement schema-aware metadata reconciliation
- Preserve supersession, alternatives, and unresolved conflicts
- Support user resolution with provenance

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Independent additions merge without identity collisions
- [ ] **AC-02:** Conflicting edits remain as explicit alternatives until resolved

### Edge cases / unhappy paths

- [ ] **AC-03:** A delete/update race cannot silently discard evidence or accepted constraints
- [ ] **AC-04:** Rebase or repeated merge applies resolution idempotently without duplicate history

### Cross-cutting requirements

- [ ] **AC-05:** Resolution records the conflicting identities and chosen result, preserving alternatives in inspectable history.
- [ ] **AC-06:** Metadata merge does not claim source-code or product-semantic compatibility merely because serialization merged cleanly.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of GIT-01.

**Outputs:** Parallel branches can reconcile product records without silently losing competing decisions.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/GIT/README.md
- docs/alpha/features/GIT-03.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- GIT-01: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: RUN-02, ACT-02, ACT-05

## Verification

- Merge fixture branches containing disjoint and conflicting records
- Verify clean clone recovery after resolution and repeated reconciliation
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Automatic resolution of subjective product disagreements or arbitrary code semantics.

## Linked dependencies

- [GIT-01](GIT-01.md) — must satisfy its relevant contract before this feature is Ready.
