# Local task scheduling

[RUN-06](../../docs/alpha/features/RUN-06.md) · [Issue #68](https://github.com/panoptes-ai/mythic/issues/68)
· Base `f60d3310be42c1f38acaec95284e432c531320c3`

The [scheduler](src/lib.rs) bounds concurrent starts and waiting work in one
[RUN-01 simulation](../mythic-runtime/README.md). It starts no processes and
contacts no providers. The runtime and SEC-01 input trees match the accepted
revisions in the handoff and are unchanged from planning baseline `8481a3a`.

## Host contract

1. Create one `Scheduler` for all jobs on a blocking worker with a fresh
   audit history and independent checkpoint retention as in RUN-01. Use that
   same owner to serialize budget changes, authority changes, dispatch and
   commands through delivery. No UI callback or polling loop drives admission.
2. Supply effective `Budget` values through a trusted channel. The source ID
   identifies the settings record. Its nonzero revision increases even on
   source changes. An identical update is a no-op. Reject stale or conflicting
   revisions, limits above 256 and mandatory OS limits without applying the
   update. The last accepted budget remains in force. Never submit work that
   requires a rejected limit. No memory or CPU enforcement is available.
3. Authenticate each `Ticket`. Bind the actor, task, intent and contract to
   the exact operation and both envelopes. Assign a fresh owner ID per lease
   and advance the policy revision on any change, including ownership.
   `Host::current` must resolve this binding and operation independently
   against current trusted state. Return `None` on uncertainty. Never take
   authority from a request, stored identifier, notification setting or slot.
4. Call `submit` with the original bytes and one host-assigned dispatch stamp.
   The [key decoder](src/envelope.rs) reads the exact operation revision.
   RUN-01 validates the complete exchange at dispatch. `Ok(job)` acknowledges
   registration. Check `job.state`, `runtime().status(task)` and the ordered
   events for validation failures, denials and observed outcomes. Only
   `start_order` proves a simulated start.
5. Use `withdraw` for queued work. For a started task, authenticate and
   correlate signals before `send`. Use `Recheck` to deliver policy changes
   immediately. Every fresh command, including `Observe`, rechecks authority.
   A missing or changed owner fences the job. A changed policy while waiting
   blocks dispatch, even if it would still allow the effect.

## Capacity and replay

With two slots and one waiting place, A and B start, C waits and D gets
`Overflow` without consuming a key. Lowering concurrency to one leaves C
waiting when A finishes. Cancelling B keeps its slot until connected
confirmation. Confirmation starts C once, even on retry.

- Both limits admit zero. A smaller queue preserves existing entries and
  rejects new waiters until depth falls below the new limit. A concurrency
  increase drains immediately. Each available slot goes to the oldest eligible
  request. Withdrawn, stale, malformed and denied jobs cannot block followers.
  Continued release guarantees progress in FIFO order. A zero limit or
  indefinitely uncertain reservation gives no wall-clock guarantee.
- Only `Completed`, `Failed` or `Cancelled` releases a started job. A denied
  start consumes no slot. Disconnect, revocation after start, interrupted
  observation and cancellation requests preserve occupancy. Audit or checkpoint
  failure stops admission and retains uncertain reservations. A drain error
  can follow an already committed budget update or terminal command. Inspect
  the retained prefix, job states and metrics before recovery. Never restart
  outstanding work in a fresh history.
- The 256-entry table includes withdrawn and failed submissions. The same
  ticket, dispatch ID and byte fingerprints return the original job. Reusing
  a task, operation revision or dispatch ID with changed inputs conflicts.
  Queued bytes are private and capped at 64 KiB per pair, at most 16 MiB total.
  Only SHA-256 fingerprints remain after leaving the queue.
- After 2,816 of 4,096 runtime events, `Capacity` blocks redundant appends
  and new disconnections. The remaining five events per possible task cover
  dispatch, recovery, observation, cancellation and a terminal result.
  Exact command retries can still read recorded results. No keys are evicted.
- `metrics` reports current budget, reservations, depth, oldest wait and
  stop status. `jobs` preserves submission order and both budget snapshots.
  Wait uses monotonic host time from submission until leaving the queue,
  excluding dispatch I/O. Provider and network latency remain unknown.

## Verification

From the repository root with Rust 1.100.1 on macOS 27.2.1 arm64 (26B131)
and Debian 13.8 aarch64 (7.0.14-linuxkit, network disconnected during tests).

```sh
cargo test --manifest-path crates/mythic-runtime/Cargo.toml --locked --test lifecycle
cargo test --manifest-path crates/mythic-enforcement/Cargo.toml --locked --test authority
manifest=crates/mythic-scheduler/Cargo.toml
cargo fmt --manifest-path "$manifest" --all --check
cargo clippy --manifest-path "$manifest" --locked --all-features --all-targets -- -D warnings
cargo build --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --test scheduling
```

The [18 scheduler tests](tests/scheduling.rs) passed on both hosts, as did
16 lifecycle and 3 enforcement tests. The audit custodian in these tests is
in memory. Restart recovery and native termination remain unverified.

| Criterion | Observed behavior |
| --- | --- |
| AC-01 | Two starts, one waiter and explicit overflow. The next eligible job starts on release. |
| AC-02 | Lower limits preserve work. Raising zero to two drains both jobs. A stale update cannot roll back limits. |
| AC-03 | A held snapshot and a refreshed view yield identical dispatch order. |
| AC-04 | Barrier races cover duplicate jobs, retry, resize, malformed launch and cancellation confirmation. Lost checkpoints stop admission. |
| AC-05 | A mandatory memory limit rejects creation and update before dispatch. |
| AC-06 | Both overload runs drain in order. Full task history preserves replay, and reserved events permit recovery and completion. |
| AC-07 | Both budget sources remain visible. Revoked and changed-project fixtures yield zero starts while stale. Revocation before observation yields zero effects. |
| AC-08 | Test clock yields 17 ms and 12 ms local waits. Network and provider durations are absent. |

Run the debug scheduling test executable with `--exact bounded_soak --nocapture`.
Each seed drives 200 bursts with three slots, eight queue entries and one
release per simulated millisecond, then drains. Both runs reached depth eight
and a maximum local wait of 7 ms. Each accepted task started and released once.

| Seed | Arrivals | Explicit overflow | Starts and releases |
| --- | ---: | ---: | ---: |
| 17 | 886 | 676 | 210 |
| 83 | 880 | 670 | 210 |

The standalone test process peaked at 4,620,288 bytes RSS on macOS
(`/usr/bin/time -l`). The highest sampled Linux `VmHWM` was 3,740 KiB
(`/proc/<pid>/status`, 10 ms sampling). These include the test harness.
Neither is a product target or enforced memory limit.

## Successors pending acceptance

- **RUN-04** can consume ordered jobs, metrics and runtime events independently
  of view updates. DSK-02 remains pending.
- **CDX-02 and CLD-02** need separate evidence for actual launch, termination,
  revocation and external latency. RUN-03, RUN-04, RUN-05 and SEC-05 remain
  pending for both, plus CLD-01 for Claude.
- **CFG-02** supplies resolved budget provenance separately from execution
  policy. RUN-03 and DSK-03 remain pending.
- **REL-01** can reuse the workload and wait definition. DSK-02, RUN-04,
  CDX-02, CLD-02 and MAP-03 remain pending.
