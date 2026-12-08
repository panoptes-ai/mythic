# ACT-05: Undo adopted changes with dependency and side-effect awareness

## Outcome

The user can reverse an adopted change or inspect why reversal requires a compensating action.

## Context

Crash recovery and Git conflict preservation do not provide product-level undo across code, decisions, and side effects.

Epic: [ACT](../epics/ACT/README.md). Release: [Alpha](../README.md).

## Moat contribution

Human judgment and retained understanding remain connected to the actual product rather than disposable agent transcripts. The user can reverse an adopted change or inspect why reversal requires a compensating action.

## Scope

- Plan revision-aware reversal of an operation and related records
- Detect later dependent changes and non-reversible side effects
- Execute authorized reversals while retaining original and compensating history

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A reversible code/model change is undone together and verified against its prior invariants
- [ ] **AC-02:** The user previews the affected records and subsequent dependencies before reversal
- [ ] **AC-03:** The original decision and execution remain in history with the reversal linked as a new operation

### Edge cases / unhappy paths

- [ ] **AC-04:** Later user edits are not overwritten by a blind reset
- [ ] **AC-05:** External effects such as sent messages or migrations are classified explicitly; unknown reversibility never implies successful rollback
- [ ] **AC-06:** Interrupted or partially failed reversal leaves truthful per-effect status and a recovery path

### Cross-cutting requirements

- [ ] **AC-07:** Reversal uses current authority, not stale permissions from the original operation
- [ ] **AC-08:** Undo targets only owned effects and does not cancel unrelated work or rewrite shared history by default

## Delivery boundary

**Inputs:** Accepted, versioned outputs of ACT-04, GIT-03, RUN-03.

**Outputs:** The user can reverse an adopted change or inspect why reversal requires a compensating action.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/ACT/README.md
- docs/alpha/features/ACT-05.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- ACT-04: pending accepted artifact, interface, and revision; issue closure is insufficient.
- GIT-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-03: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-02, REL-03

## Verification

- Exercise reversible changes, later conflicting edits, a declared irreversible effect, and crash during reversal
- Validate source/model/evidence history after recovery and a clean checkout
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Universal rollback of arbitrary external systems or automatic destructive history rewriting.

## Linked dependencies

- [ACT-04](ACT-04.md) — must satisfy its relevant contract before this feature is Ready.
- [GIT-03](GIT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-03](RUN-03.md) — must satisfy its relevant contract before this feature is Ready.
