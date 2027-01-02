# ACT-03: Run isolated verification and failure experiments against revisions

## Outcome

The user can exercise actual behavior and connect results to the exact proposed or implemented version.

## Context

Learning by experimentation requires real outcomes rather than agent summaries of assumed success.

Epic: [ACT](../epics/ACT/README.md). Release: [Alpha](../README.md).

## Moat contribution

Human judgment and retained understanding remain connected to the actual product rather than disposable agent transcripts. This feature contributes by delivering: the user can exercise actual behavior and connect results to the exact proposed or implemented version.

## Scope

- Run user-authorized checks in isolated environments
- Capture commands, environment descriptors, revision IDs, outcomes, and limitations
- Support cancellation/crash/conflict scenario fixtures

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A verification run links actual results to its tested revision and relevant decision
- [ ] **AC-02:** An unrelated agent task keeps running during an experiment

### Edge cases / unhappy paths

- [ ] **AC-03:** Failure, timeout, unavailable runtime, and unexecuted checks remain distinct
- [ ] **AC-04:** A new code revision cannot inherit an old passing result as current verification

### Cross-cutting requirements

- [ ] **AC-05:** Check evidence records command, environment descriptor, revision, effective authority, and actual termination status without secrets.
- [ ] **AC-06:** Experiments cannot silently reuse production credentials or mutate an unrelated working tree.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of ACT-01, RUN-03, MAP-03.

**Outputs:** The user can exercise actual behavior and connect results to the exact proposed or implemented version.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/ACT/README.md
- docs/alpha/features/ACT-03.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- ACT-01 remains pending. Review verification isolation and disposition of retained work.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- ACT-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-03 received [user acceptance](conductor://workspace?id=e5e6f90a-e91e-42fd-bc06-e1660349882f&session=20f4a2f2-a6e0-40e3-9961-2b83a1dbf424) at `9f74fa9efd5c97396b48b9f978376ad94902806e` for the [trusted two-process fixture](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e13a283c73d8a2bb4db2954a571bd4ba0ff9707b) only. See the [host API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/286dc96f967eac6af8932358141342d15b16d64f) and [limits and recovery](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/db60abb4be61cd44fe33db7aa8948546410646ae). Record the original job, launch and observed exit for the revision under test. Before `Tree::remove`, require `Evidence::verified`, independent quiescence of other writers and an explicit retained commit. Recheck both `Effect::Remove` approvals. Preserve edits and inspect `Project::remaining()` on interruption. Run `cargo test --manifest-path crates/mythic-cancellation/Cargo.toml --locked --test termination` for [12 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/93a9d5532c8874df534d6d84b709d2c8a5ee82c0) on macOS and Linux. The current test host serializes macOS fixture startup to prevent descriptor inheritance between concurrent tests.
- The maintainer [accepted MAP-03](conductor://workspace?id=6f843dcd-979e-4c4b-bb8b-19ae66c82964&session=209de9f3-4e74-4064-83a5-13212b9e6a35) for the fixed Dispatch sample with [documented limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/03edb3b8f72121348eb34b43946769b1d96bd8cc). In the [core comparison and tests](https://api.github.com/repos/panoptes-ai/mythic/git/trees/15e1a9384222dcf9446ad32798dc1eaae1283399), `Snapshot::evidence(Claim::Check)` retains the tested branch and revision. The retry r3 pass is stale after r4 and r5 even when analysis finishes. A delayed r4 result cannot replace r5. Run `cargo test --locked -p mythic-core --test freshness`. The synthetic check demonstrates revision binding only. Verification still needs real isolation and exit evidence.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: CFG-03, REL-03, MAP-06, ACT-04

## Verification

- Run passing/failing/timeout fixtures and compare evidence with actual process exits
- Change code during a check and verify the result remains attached to the old revision
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Guaranteeing all applications can be safely auto-launched or tests prove user value.

## Linked dependencies

- [ACT-01](ACT-01.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-03](RUN-03.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-03](MAP-03.md) — must satisfy its relevant contract before this feature is Ready.
