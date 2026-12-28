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

**Outputs:** A durable lifecycle journal, bounded inspection snapshots and replay and load evidence.

**Ownership:** Own only `crates/mythic-events/`. Read the accepted runtime, scheduler and inspection inputs. Reserve `handoffs` separately for shared metadata.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/RUN/README.md
- docs/alpha/features/RUN-04.md
- CONTRIBUTING.md
- src/README.md
- crates/mythic-runtime/README.md
- crates/mythic-runtime/src/journal.rs
- crates/mythic-scheduler/README.md
- crates/mythic-scheduler/src/lib.rs
- crates/mythic-audit/README.md
- crates/mythic-core/src/replay.rs
- docs/research/alpha-evaluation/README.md

### Owned deliverables

- Create an isolated Rust 1.100.1 workspace under `crates/mythic-events/` with Cargo.toml, generated Cargo.lock, root-equivalent lints and a local `/target/` ignore rule.
- Expose the worker, read-only replay and bounded subscription in `src/lib.rs` and internal modules. Put synthetic cases in `tests/stream.rs`, the release workload in `examples/burst.rs` and custody, failure policy, limits and AC-01 through AC-06 evidence in the crate README.

### Startup steps

- Claim RUN-04 from current main containing this packet. Record HEAD. Compare the trees below with planning revision `9c182953e26c8d1fc9376bb343d6122d649ffebc`. Resolve drift before editing.
- Give one blocking worker exclusive control of the scheduler. After every mutation, including errors and queue drains, consume the entire new prefix of `runtime().events()` in order. Keep task, command, policy revision, status and rejection bound to the exact audit history, sequence and record. Preserve provider claims separately from host verdicts.
- Use private host-controlled storage outside the checkout. Sync bounded records and retain an independent checkpoint before stream acknowledgement or publication. RUN-01 can already have delivered simulated work. On capacity, write, sync or retention failure, expose the stop independently of rendering, fence further admission and preserve uncertain reservations and any suffix. Reopen for verified inspection only. Never infer that an unacknowledged effect did not happen.
- Bound subscribers, pending work and bytes explicitly. Coalesce only derived snapshots. Count skipped updates and expose the durable cursor. A stalled or dropped reader cannot stall production. Keep the inspected revision pinned while current support advances. Reject stale generations.

### Behavior examples

- Hold a reader while A completes and B starts from the queue. Even if the drain fails after A, retain each acknowledged event exactly once. On return, inspect A at the original revision and compare current status with replay.
- Disconnect after cancellation. A late success claim cannot confirm completion or free the reservation. Replaying the history cannot redeliver a command.
- Inject disk full during a terminal write and fail checkpoint retention after sync. Report the verified prefix and uncertainty. Reject a missing, stale or foreign anchor, reordered records and corrupt or partial tails. Preserve the original bytes.

### Verification commands and procedures

- Run `git rev-parse HEAD:crates/mythic-runtime HEAD:crates/mythic-core HEAD:crates/mythic-desktop HEAD:crates/mythic-scheduler`. Expect the four linked trees below in order. Run the three prerequisite test commands below and require exit 0.
- After creating the crate, set `manifest=crates/mythic-events/Cargo.toml`. Run `cargo fmt --manifest-path "$manifest" --all --check`, `cargo clippy --manifest-path "$manifest" --locked --all-features --all-targets -- -D warnings`, `cargo build --manifest-path "$manifest" --locked --all-features` and `cargo test --manifest-path "$manifest" --locked --all-features`. Require exit 0 on macOS and Linux.
- Run `cargo test --manifest-path "$manifest" --locked --test stream` with disposable histories. Exercise the examples, concurrent readers, shutdown, hostile files, replay conflicts and limits. Compare every acknowledged command and lifecycle state with the reference after reopen. Require zero lost completions.
- Run `cargo run --release --manifest-path "$manifest" --locked --example burst` on the same host with the same mixed simulated provider workload detached, attached and held. Repeat bounded independent histories for ten minutes per mode after warmup. Check final projected state against durable replay. Sample events/s, completions/s, queue depth, coalescing and RSS each second. Report hardware, storage, retention, tail latency and the [provisional UX-01 comparison](../../research/alpha-evaluation/README.md#predeclared-provisional-budgets) of at least 90% of detached throughput and no sustained queue or memory growth. Distinguish the headless view consumer from native rendering and real provider measurements.

### Prerequisite artifacts

- RUN-01 received [user acceptance](conductor://workspace?id=adc9ca7c-4c5b-47e5-9ed9-fbb3e0810e86&session=17061625-9f64-448e-bbcb-a32b47f5b88b) at `14fa21a03c3e8b63793ca62dc8012cf02909d3b2` for the [headless simulation](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e7cfd9d27480bf2dbeea93e0ea8f0b6946b61823). See `crates/mythic-runtime/src/lib.rs` and run `cargo test --manifest-path crates/mythic-runtime/Cargo.toml --locked --test lifecycle` for the fake adapter and all 13 v0 traces. Read `Runtime::events()` in sequence order. Each `Event` links the task, command, status and rejection to `entry.record` and retains `policy_revision` separately from v0. Publish only after independent checkpoint retention. Preserve the difference between a provider claim and a confirmed outcome. A disconnected or interrupted task can remain unknown. The audit entry alone cannot reconstruct host events after restart.
- DSK-02 received [user acceptance](conductor://workspace?id=e6383bd4-94de-407d-98cb-3a3555b76a2b&session=ba4423a7-fd77-4d61-bbf4-f91c1631fe61) for the [inspection model and tests](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e7196bd29f50a06ae2b51cd737f38bb94da8102c) and [native workbench](https://api.github.com/repos/panoptes-ai/mythic/git/trees/484033ff5d3e92b9b3c816fca660d3297c3dc9ac). Read `crates/mythic-core/src/inspection.rs` and `replay.rs`. Keep the inspected target distinct from current support. Reject stale lookup generations. Run `cargo test -p mythic-core --locked --test inspection`. A stalled `Viewer` retains one derived snapshot and one waker while `Journal` preserves 600,000 ordered IDs. Duplicate, corrupt and out-of-order batches leave the committed prefix intact. This finite in-memory fixture supplies no restart or disk durability guarantee.
- RUN-06 received [user acceptance](conductor://workspace?id=82727131-3460-4778-b9df-408ef6dd3c3b&session=0d379dfc-4456-43c3-8b11-18ced6319bba) at `92935d5c50a336647b4cb4aa129bf1e5d3a31834` for the [headless scheduler](https://api.github.com/repos/panoptes-ai/mythic/git/trees/d124f6fc94bc5729d1bbd3f28588625553cc6203). See `crates/mythic-scheduler/src/lib.rs` and the [budget, metrics and soak evidence](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/4f5933b4e3942bf1f5d89f3f4b7cab1ce1bd36b1). Run `cargo test --manifest-path crates/mythic-scheduler/Cargo.toml --locked --test scheduling`. FIFO admission preserves budget provenance. Only confirmed termination frees a started slot. Mandatory OS limits are unsupported. Read `Scheduler::jobs()` in submission order and `start_order` for actual deliveries. Keep `metrics()` independent of view updates. Stream only acknowledged runtime events and preserve stopped or uncertain reservations.

### Decision authority

Choose internal encoding, bounds, batching and notification mechanics. Use the existing fake adapter and non-secret references only. No raw output, provider calls, process control, automatic recovery, authority changes, predecessor edits, portable format changes or application UI work.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Reserve `handoffs`. Give CDX-02 and CLD-02 the accepted publication, backpressure and failure contract. Give MAP-03 replay identity, freshness and gap semantics. Give REL-01 the workload, platform evidence and remaining measurement gaps. Keep all four blocked pending separate review.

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
