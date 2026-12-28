# RUN-04: Stream bounded events without coupling agent progress to rendering

## Outcome

Agent progress remains observable without UI rendering becoming an execution bottleneck.

## Context

The product must absorb parallel event streams while the human focuses on one concern.

Epic: [RUN](../epics/RUN/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change. This feature contributes by delivering: agent progress remains observable without UI rendering becoming an execution bottleneck.

## Scope

- Implement durable authoritative events plus disposable view projections
- Bound memory and queues and signal backpressure
- Expose dropped display updates separately from retained execution evidence

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Agent work continues while a view is held or not rendered
- [ ] **AC-02:** Replaying retained events reconstructs the same lifecycle state

### Edge cases / unhappy paths

- [ ] **AC-03:** A slow subscriber cannot exhaust memory or silently lose authoritative completion events
- [ ] **AC-04:** Disk-full durability failures become visible and follow documented safe execution policy

### Cross-cutting requirements

- [ ] **AC-05:** Durable execution evidence and disposable UI updates have separate loss/backpressure policies documented and exercised.
- [ ] **AC-06:** Performance tests report resource bounds and data-retention behavior without requiring continuous user attention.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of RUN-01, DSK-02, RUN-06.

**Outputs:** Agent progress remains observable without UI rendering becoming an execution bottleneck.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/RUN/README.md
- docs/alpha/features/RUN-04.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- All three prerequisite artifacts are accepted. Review the durable event interface, recovery after disk failure, and subscriber backpressure policy before pickup.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- RUN-01 received [user acceptance](conductor://workspace?id=adc9ca7c-4c5b-47e5-9ed9-fbb3e0810e86&session=17061625-9f64-448e-bbcb-a32b47f5b88b) at `14fa21a03c3e8b63793ca62dc8012cf02909d3b2` for the [headless simulation](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e7cfd9d27480bf2dbeea93e0ea8f0b6946b61823). See `crates/mythic-runtime/src/lib.rs` and run `cargo test --manifest-path crates/mythic-runtime/Cargo.toml --locked --test lifecycle` for the fake adapter and all 13 v0 traces. Read `Runtime::events()` in sequence order. Each `Event` links the task, command, status and rejection to `entry.record` and retains `policy_revision` separately from v0. Publish only after independent checkpoint retention. Preserve the difference between a provider claim and a confirmed outcome. A disconnected or interrupted task can remain unknown. The audit entry alone cannot reconstruct host events after restart.
- DSK-02 received [user acceptance](conductor://workspace?id=e6383bd4-94de-407d-98cb-3a3555b76a2b&session=ba4423a7-fd77-4d61-bbf4-f91c1631fe61) for the [inspection model and tests](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e7196bd29f50a06ae2b51cd737f38bb94da8102c) and [native workbench](https://api.github.com/repos/panoptes-ai/mythic/git/trees/484033ff5d3e92b9b3c816fca660d3297c3dc9ac). Read `crates/mythic-core/src/inspection.rs` and `replay.rs`. Keep the inspected target distinct from current support. Reject stale lookup generations. Run `cargo test -p mythic-core --locked --test inspection`. A stalled `Viewer` retains one derived snapshot and one waker while `Journal` preserves 600,000 ordered IDs. Duplicate, corrupt and out-of-order batches leave the committed prefix intact. This finite in-memory fixture supplies no restart or disk durability guarantee.
- RUN-06 received [user acceptance](conductor://workspace?id=82727131-3460-4778-b9df-408ef6dd3c3b&session=0d379dfc-4456-43c3-8b11-18ced6319bba) at `92935d5c50a336647b4cb4aa129bf1e5d3a31834` for the [headless scheduler](https://api.github.com/repos/panoptes-ai/mythic/git/trees/d124f6fc94bc5729d1bbd3f28588625553cc6203). See `crates/mythic-scheduler/src/lib.rs` and the [budget, metrics and soak evidence](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/4f5933b4e3942bf1f5d89f3f4b7cab1ce1bd36b1). Run `cargo test --manifest-path crates/mythic-scheduler/Cargo.toml --locked --test scheduling`. FIFO admission preserves budget provenance. Only confirmed termination frees a started slot. Mandatory OS limits are unsupported. Read `Scheduler::jobs()` in submission order and `start_order` for actual deliveries. Keep `metrics()` independent of view updates. Stream only acknowledged runtime events and preserve stopped or uncertain reservations.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: CDX-02, CLD-02, MAP-03, REL-01

## Verification

- Replay mixed-provider bursts and compare rendered and durable state
- Measure throughput with UI attached/detached using budgets defined in UX-01
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Claiming zero orchestration overhead or retaining unlimited raw output.

## Linked dependencies

- [RUN-01](RUN-01.md) — must satisfy its relevant contract before this feature is Ready.
- [DSK-02](DSK-02.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-06](RUN-06.md) — must satisfy its relevant contract before this feature is Ready.
