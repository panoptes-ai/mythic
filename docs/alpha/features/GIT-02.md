# GIT-02: Detect external edits and maintain revision-specific evidence

## Outcome

Work performed outside Mythic updates the inspected state without inventing intent.

## Context

Editors and other tools must remain usable while Mythic tracks product evolution.

Epic: [GIT](../epics/GIT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: work performed outside Mythic updates the inspected state without inventing intent.

## Scope

- Watch worktree and Git state including uncommitted snapshots
- Track source identity across renames and revision changes
- Trigger targeted invalidation and reconciliation events

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An external edit is detected and tied to an immutable snapshot identifier
- [ ] **AC-02:** A rename preserves verified identity where supported and marks ambiguity otherwise

### Edge cases / unhappy paths

- [ ] **AC-03:** Rebase, squash, and force-updated refs do not erase independent decision identities
- [ ] **AC-04:** Watcher overflow or missed events triggers rescan and visible freshness uncertainty

### Cross-cutting requirements

- [ ] **AC-05:** Every analysis request identifies the observed snapshot; a late result cannot be relabeled as evidence for current HEAD.
- [ ] **AC-06:** Reconciliation does not stage, commit, reset, or otherwise mutate unrelated user work.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of GIT-01.

**Outputs:** Work performed outside Mythic updates the inspected state without inventing intent.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/GIT/README.md
- docs/alpha/features/GIT-02.md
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


Direct successors: MAP-01

## Verification

- Use scripted edit/rename/rebase fixtures and compare recorded state to actual content
- Simulate watcher loss and verify rescan convergence
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Reconstructing unrecorded human rationale or guaranteeing observation of every external execution.

## Linked dependencies

- [GIT-01](GIT-01.md) — must satisfy its relevant contract before this feature is Ready.
