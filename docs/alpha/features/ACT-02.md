# ACT-02: Inspect alternatives and preserve subjective judgment

## Outcome

The solo user can compare alternatives and record taste/vision judgments without formalizing them as universal rules.

## Context

Taste can be implied through examples and critique; alpha is single-user despite future team use.

Epic: [ACT](../epics/ACT/README.md). Release: [Alpha](../README.md).

## Moat contribution

Human judgment and retained understanding remain connected to the actual product rather than disposable agent transcripts. This feature contributes by delivering: the solo user can compare alternatives and record taste/vision judgments without formalizing them as universal rules.

## Scope

- Compare candidate behavior and architecture with evidence
- Attach critique, examples, selection/rejection rationale, and scope
- Separate explicit constraints from inferred preferences

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** The user selects parts of an alternative with recorded rationale and revision context
- [ ] **AC-02:** Local critique can be broadened through delegated exploration without automatic global adoption
- [ ] **AC-03:** A comparison includes exercised product behavior or explicitly labeled captures, not only textual summaries of alternatives

### Edge cases / unhappy paths

- [ ] **AC-04:** Rejected alternatives remain inspectable and do not become active constraints
- [ ] **AC-05:** Agent-inferred preferences cannot silently override explicit instructions

### Cross-cutting requirements

- [ ] **AC-06:** Judgment records preserve the exact compared revisions, scope, and explicit versus inferred origin.
- [ ] **AC-07:** Comparison remains keyboard operable and can retain uncertainty instead of forcing a winner or a numerical taste score.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of ACT-01, GIT-03, ACT-06, ACT-07.

**Outputs:** The solo user can compare alternatives and record taste/vision judgments without formalizing them as universal rules.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/ACT/README.md
- docs/alpha/features/ACT-02.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- ACT-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- GIT-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- ACT-06: pending accepted artifact, interface, and revision; issue closure is insufficient.
- ACT-07: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-03

## Verification

- Compare two fixture alternatives, adopt a subset, and trace resulting records
- Verify scope changes and rejected/inferred judgments remain distinguishable after reload
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Live team collaboration, voting, or objective taste scores.

## Linked dependencies

- [ACT-01](ACT-01.md) — must satisfy its relevant contract before this feature is Ready.
- [GIT-03](GIT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-06](ACT-06.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-07](ACT-07.md) — must satisfy its relevant contract before this feature is Ready.
