# RUN-02: Isolate parallel execution workspaces and integrate changes deliberately

## Outcome

Independent local tasks can change the product concurrently without overwriting each other.

## Context

Execution speed must not require shared mutable files or automatic integration of unverified work.

Epic: [RUN](../epics/RUN/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change. This feature contributes by delivering: independent local tasks can change the product concurrently without overwriting each other.

## Scope

- Create isolated workspaces with declared base revisions
- Track candidate changes and integration authority
- Protect dirty user work and clean up only owned resources

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Two tasks modify separate isolated workspaces and retain independent results
- [ ] **AC-02:** Authorized integration records the exact candidate and target revisions

### Edge cases / unhappy paths

- [ ] **AC-03:** Concurrent changes to a shared target surface conflict without overwriting work
- [ ] **AC-04:** Dirty working trees, disk exhaustion, and failed workspace creation preserve user files

### Cross-cutting requirements

- [ ] **AC-05:** Candidate changes retain base/target revision identity and their associated decision records through integration.
- [ ] **AC-06:** Cleanup only removes resources owned by the task; user-modified files are preserved or explicitly reconciled.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of RUN-01, GIT-03.

**Outputs:** Independent local tasks can change the product concurrently without overwriting each other.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/RUN/README.md
- docs/alpha/features/RUN-02.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- RUN-01 received [user acceptance](conductor://workspace?id=adc9ca7c-4c5b-47e5-9ed9-fbb3e0810e86&session=17061625-9f64-448e-bbcb-a32b47f5b88b) at `14fa21a03c3e8b63793ca62dc8012cf02909d3b2` for the [headless simulation](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e7cfd9d27480bf2dbeea93e0ea8f0b6946b61823). See `crates/mythic-runtime/src/lib.rs` and run `cargo test --manifest-path crates/mythic-runtime/Cargo.toml --locked --test lifecycle` for the fake adapter and all 13 v0 traces. Bind each workspace to `Binding.task` and the operation revision. `Runtime::dispatch` rejects a second job for that revision. Recheck current authority at `Command::Observe`. A cancellation request alone cannot release a workspace. Disconnect leaves the outcome unknown and `Recover` only reconnects the same in-memory exchange. GIT-03 remains pending.
- GIT-03: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: RUN-03, ACT-01, RUN-05

## Verification

- Run conflicting/disjoint task fixtures and inspect workspace and metadata history
- Inject failures during allocation, integration, and cleanup
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Remote sandboxes or assuming textual merges prove semantic consistency.

## Linked dependencies

- [RUN-01](RUN-01.md) — must satisfy its relevant contract before this feature is Ready.
- [GIT-03](GIT-03.md) — must satisfy its relevant contract before this feature is Ready.
