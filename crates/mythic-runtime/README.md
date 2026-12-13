# Task lifecycle

[RUN-01](../../docs/alpha/features/RUN-01.md) · [Issue #33](https://github.com/panoptes-ai/mythic/issues/33)
· Base `273e77a2393c0d1a4b183f932092c8a95272b6f2`

The [runtime](src/lib.rs) runs one deterministic, in-process simulation.
The fake adapter counts starts, observations of the supplied graph and
cancellation requests. It cannot launch a process, call a provider or
modify the graph. These are proposed host interfaces. The accepted v0
execution, authority and audit formats are unchanged.

## Host responsibilities

1. Use one owner for all jobs on a blocking worker. Give `Runtime::new` a
   fresh [audit history](../mythic-audit/README.md), its genesis checkpoint
   and a trusted callback that independently persists each whole checkpoint
   in order, including genesis. Return `Err(RetentionError)` on any uncertainty.
2. Authenticate the initiating actor and bind task, intent and contract in
   `Binding`. Assign a fresh UUID to each command in `Stamp`. Match all
   incoming signals to this exchange before calling `send`. An adapter or
   repository cannot choose the task to update or supply policy.
3. Pass the original [v0 request and offer](../../docs/spec/mythic-execution/v0/README.md)
   to `dispatch`. Keep the bytes privately. The [decoder](src/input.rs)
   limits the pair to 64 KiB and checks both schemas, including exact
   integers, duplicate keys, optional fields and bounded lists. Only
   validated references, effects, capability names and two SHA-256
   fingerprints survive. Malformed or incompatible input creates no job.
4. Supply current [host policy](../mythic-enforcement/README.md) on every
   call. Serialize changes with admission through checkpoint retention and
   delivery. Refresh after waits and advance the revision for every change,
   including ownership changes. Send `Recheck` to deliver a revocation
   without waiting for an observation. Every fresh active command repeats
   the simulation check. Even an allowed replacement snapshot interrupts
   the old job. A prior preview or audit entry cannot authorize delivery.

## Reading a result

`Ok(Status)` reports the current phase, including denied, unsupported and
revoked outcomes. Inspect `events()` for the decision and first missing
capability in request order. Only an allowed dispatch starts the adapter.
`Observe` admits at most one effect. `Evidence` needs that observation, a
live connection and the exact required reference. The test harness treats
matching evidence as confirmation only within this simulation.

`Disconnect` suspends delivery. `Recover` restores the connection to the same
exchange. Both preserve prior observations and pending cancellation.
`Cancel` fences observations and success immediately. Only a connected
`ConfirmCancellation` confirms cancellation. Failure is terminal. A late
success remains a provider claim alongside the host rejection. Use
`Status::outcome` for confirmed results and `phase` to distinguish the
reasons an outcome remains unknown.

One operation revision binds one task across jobs. A different binding or
changed envelope bytes (including reformatting) conflict. Use a fresh task
for a new revision. Retrying a command ID with the same task and command
returns current status or the original rejection without another append.
A different command with that ID conflicts. New IDs for repeated dispatch,
observation or cancellation produce history without repeating delivery.

## Evidence and limits

The [journal](src/journal.rs) records one SEC-03 entry per bound command,
including illegal transitions. The command ID doubles as the record ID at
revision 1. The retained checkpoint count orders events independently of
wall time. Each host event carries its entry, task, command, resulting
status, any rejection and the checked policy revision. The audit policy
and execution **versions** stay 0. Only the audit entry is durable. A
provider claim in isolation cannot reconstruct a host verdict.

Append and retain before acknowledging or delivering. On linkage, write or
retention failure, stop the worker. Active tasks report interrupted with
unknown outcome. Inspect the last retained checkpoint and preserve any
unacknowledged suffix. Never automatically retry. The runtime refuses to
resume a nonempty history. Its 256 task and 4,096 event limits return
`Error::Capacity` without evicting replay keys. Budget space for terminal
commands. Never start a fresh runtime to retry outstanding work.

## Verification

Run from the repository root with Rust 1.100.1. The
[lifecycle tests](tests/lifecycle.rs) use synthetic actors, disposable
locked files and an independent in-memory checkpoint holder. They exercise
retention errors without claiming crash-safe host persistence.

```sh
cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --
cargo test --manifest-path crates/mythic-enforcement/Cargo.toml --locked --test authority
cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history
manifest=crates/mythic-runtime/Cargo.toml
cargo fmt --manifest-path "$manifest" --all --check
cargo clippy --manifest-path "$manifest" --locked --all-features --all-targets -- -D warnings
cargo build --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --all-features
```

The prerequisite checks passed on macOS 27.2.1 arm64 (26B131) with
13 traces, 3 authority tests and 15 history tests. Runtime checks target
that host and Debian 13.8 aarch64 (Linux 7.0.14-linuxkit, Rust slim
container with networking disconnected during verification).

| Criterion | Observable evidence |
| --- | --- |
| AC-01 | All 13 traces match reason, detail and effect count. The completed exchange has ordered entries and a single observation across recovery. |
| AC-02 | Barrier-synchronized jobs start once. Repeated cancellation delivers once. A full task table retains the oldest replay key. |
| AC-03 | Early evidence, stale evidence and disconnected confirmations leave inspectable rejections. Replaying the early command cannot complete later. |
| AC-04 | Disconnect and recovery alone leave unknown outcomes. Lost checkpoints at start, observation and completion stop delivery. |
| AC-05 | The exported anchored prefix matches host entries in sequence with actor, intent, contract, versions, operation, authority and evidence. Invalid linkage stops dispatch. |
| AC-06 | Missing capabilities and policy denials prevent starts. Changing the project ceiling at a barrier records revision 8 with zero observations. Late success preserves failure. |

## Successors pending acceptance

- **RUN-02** can bind workspace jobs to task and operation revision. GIT-03
  and workspace isolation remain pending.
- **RUN-04** can consume ordered events and distinguish acknowledged entries
  from interrupted state. DSK-02 and RUN-06 remain pending. Streaming,
  subscriber backpressure and durable replay need separate work.
- **RUN-06** can separate dispatch, admission and confirmed cancellation.
  SEC-01 v0 is accepted. Scheduling and resource budgets remain open.

Real termination and restart reconciliation belong to RUN-03 and RUN-05.
