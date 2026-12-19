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

- ACT-04 and RUN-03 remain pending. Review effect ownership, compensation, revocation and interrupted recovery separately.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- ACT-04: pending accepted artifact, interface, and revision; issue closure is insufficient.
- GIT-03 received [user acceptance](conductor://workspace?id=78affd79-a792-4074-b0e7-21005761dd92&session=2342997d-9232-4ad1-86bf-abf5fad4c863) at `86a58280f60a00a40906f7a67d8b80247fb340e6` for the [reconciliation library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/be0bdf5de3c82360ea2048b0374aa51a2c749b68). See the [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/5c27277efe77472ec06159c3e45df2083abd443d) and [recovery rules](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/dda23a0db8383a2e63106c5cf2a8e738857b65cb). Recover original endpoints from the three retained histories. Check the change record’s input and chosen addition digests and the adoption reference. Replaying the exact `Choice` against an identical result is read-only. Changed inputs require fresh review. Metadata replay cannot reverse source changes or external effects. Run `cargo test --manifest-path crates/mythic-merge/Cargo.toml --locked --test reconciliation` for the [18 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/3db65eaf382756b11f184c94d4d7f9b4573f81ef) with the [branch fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/419e53daa7bd9d7caf5243ba7a00a518f3bbfdad).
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
