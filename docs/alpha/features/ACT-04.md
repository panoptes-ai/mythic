# ACT-04: Execute higher-level proposals and reconcile verified results

## Outcome

A higher-level change completes the loop from representation edit through real implementation, verification, and an updated model.

## Context

The original ACT-01 stopped at creating a proposal. Bidirectional control requires a demonstrable connection back from actual changes.

Epic: [ACT](../epics/ACT/README.md). Release: [Alpha](../README.md).

## Moat contribution

Human judgment and retained understanding remain connected to the actual product rather than disposable agent transcripts. A higher-level change completes the loop from representation edit through real implementation, verification, and an updated model.

## Scope

- Bind a proposal to base revisions, invariants, authorized execution, and independently runnable checks
- Dispatch implementation through the common contract
- Reconcile proposed, implemented, and verified state without assuming agent completion proves success

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An architecture manipulation produces actual source changes and the refreshed model reflects their verified effect
- [ ] **AC-02:** A behavior-level English request follows the same traceable loop without losing its constraints
- [ ] **AC-03:** The user can inspect the exact decision, authority, changed revision, and checks behind the final representation
- [ ] **AC-04:** Already-delegated authority permits execution without redundant confirmation prompts

### Edge cases / unhappy paths

- [ ] **AC-05:** Failed or partial implementation leaves the desired and actual states separate with resumable/revisable status
- [ ] **AC-06:** A changed base or broken invariant blocks silent application and requires reconciliation
- [ ] **AC-07:** An agent claiming success without required evidence cannot mark a proposal verified

### Cross-cutting requirements

- [ ] **AC-08:** Use recorded fixture expectations independent of the implementing agent’s prose; failed checks remain auditable
- [ ] **AC-09:** Unrelated tasks continue while a proposal is examined, implemented, or awaiting a decision

## Delivery boundary

**Inputs:** Accepted, versioned outputs of ACT-01, MAP-03, CDX-02, CLD-02, ACT-03.

**Outputs:** A higher-level change completes the loop from representation edit through real implementation, verification, and an updated model.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/ACT/README.md
- docs/alpha/features/ACT-04.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- ACT-01, CDX-02, CLD-02 and ACT-03 remain pending. Review reconciliation and execution authority before pickup.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- ACT-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- The maintainer [accepted MAP-03](conductor://workspace?id=6f843dcd-979e-4c4b-bb8b-19ae66c82964&session=209de9f3-4e74-4064-83a5-13212b9e6a35) for the fixed Dispatch sample with [documented limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/03edb3b8f72121348eb34b43946769b1d96bd8cc). The [core comparison](https://api.github.com/repos/panoptes-ai/mythic/git/trees/15e1a9384222dcf9446ad32798dc1eaae1283399) deduplicates exact retries and fences conflicting copies of a revision in either order. Bind results to the source and a single-use analysis identity. The [native inspector](https://api.github.com/repos/panoptes-ai/mythic/git/trees/895a04878cb054810e97f30061e8aea7d57914c6) rechecks access and inspection generation after waits. Discard superseded or canceled work even on a return visit. The comparison confers no execution authority.
- CDX-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- CLD-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- ACT-03: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-03, ACT-05

## Verification

- Complete one architectural and one behavior change with real adapters across the acceptance suite, inspecting actual source and executable checks
- Inject stale base, partial edits, contradictory completion, and failed checks; verify model state never jumps to verified
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Guaranteeing arbitrary diagrams have unambiguous executable meaning or automating deployment to production.

## Linked dependencies

- [ACT-01](ACT-01.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-03](MAP-03.md) — must satisfy its relevant contract before this feature is Ready.
- [CDX-02](CDX-02.md) — must satisfy its relevant contract before this feature is Ready.
- [CLD-02](CLD-02.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-03](ACT-03.md) — must satisfy its relevant contract before this feature is Ready.
