# Durable task events

[RUN-04](../../docs/alpha/features/RUN-04.md) · [Issue #36](https://github.com/panoptes-ai/mythic/issues/36)
· Base `0b30049b01c6a251d8cdd82ec8b68c4f5a3f1782`

A held inspection keeps its place while other tasks finish. A reader that
last saw event 1 can receive cursor 4 next, with two skipped updates. It
can still inspect all four events. The [simulation](../mythic-runtime/README.md)
executes no external work. Only the lifecycle after dispatch is replayable.
There is no new permission, provider interface or portable format.

## Driving the worker

1. On a blocking thread, pin a fresh private directory outside the checkout.
   Follow [audit custody](../mythic-audit/README.md) for ownership, ACLs,
   exclusion of other writers and reliable local locking. Supply the directory
   handle, fresh history and genesis, effective budget and two independent
   retention callbacks to [Worker::create](src/lib.rs). Keep the same
   directory and history together for their lifetime.
2. The trusted host authenticates actors, assigns unique identities, admits
   only non-secret references and capability names and resolves current
   authority through [Host](../mythic-scheduler/README.md). Serialize policy
   and ownership changes with commands. Recheck authority after waits.
   Diagnostic text, a view cursor and prior outcomes confer no authority.
3. Persist every whole audit checkpoint and every stream `Anchor`, including
   genesis, in order outside the stores. Fail the callback on any uncertainty.
   Never accept a checkpoint from repository or provider data. The stream
   anchor binds the exact audit checkpoint and the digest of the same number
   of host events. A trusted holder must prevent rollback and substitution.
4. Use `submit`, `withdraw`, `update` and `send` on that one worker. Inspect
   `job` for queue and start disposition. A submission can wait or fail to
   start. Each call captures every newly acknowledged RUN-01 event, including
   rejections and any followers dispatched in a drain. An exact retry creates
   no duplicate event. Queue-only changes have no runtime sequence.

## What survives a failure

The [journal](src/journal.rs) stores a version and genesis fingerprint
(49 bytes), then one 2,048-byte frame per event. Each frame contains the
audit entry, sequence, task, command, checked policy revision, missing
capability, status and rejection. No prompts, offers or raw output are
copied. A SHA-256 chain covers the header and all frame bytes in order.
The worker syncs the entire new batch, checks the length and retains the
new anchor **before** acknowledging the stream or publishing a view.

RUN-01 can deliver simulated work before the second store commits.
A scheduler error can follow a committed completion. Check `metrics.stopped`
and the retained cursor even after an error. An audit stop can still
publish the preceding committed events. On a stream fault the previous
cursor stays visible. The worker returns the error, fences further work
and signals a stop even to a late subscriber. Preserve reservations and
any uncertain effects. Never treat a free slot as permission to retry.

Drop the worker and reopen both files under exclusive locks. Give
`Replay::open` the latest independently retained stream anchor. It requires
exact ends and verifies both histories. For investigation only,
`Replay::inspect_prefix` reports unmatched audit data and surplus stream
bytes separately. A missing anchor, damaged covered bytes or truncation
prevents replay. Keep the files intact for review. A verified prefix
cannot establish what happened later. Even a clean end proves no current
liveness. Replay never resumes work or releases a reservation.

## Backpressure

| Boundary | Limit and behavior |
| --- | --- |
| Scheduler | Up to 256 jobs, 64 KiB per queued exchange and 16 MiB total. Overflow rejects new work. After 2,816 events the scheduler protects space for progress and termination. |
| Stream | Up to 4,096 events per history, 8 MiB plus the header on disk. Synchronous persistence bounds outstanding work and can slow the producer. Store and custody failures stop it. No eviction or automatic rotation. |
| [Inspection](src/view.rs) | Up to eight readers share a fixed 4,096-point array. One pending wakeup each. Excess subscriptions fail with `Capacity`. Dropping a reader frees its place. |

Call `Reader::recv` off the UI thread. The returned snapshot borrows a
fixed prefix. Copy the selected point and keep its history identity.
Use `Snapshot::skipped` to count intermediate cursors unseen since the
last read, including a batched drain or late subscription. Use `point`
to recover any of those summaries, or `latest` for a task. Keep a
[separate inspected target](../mythic-core/src/inspection.rs) and reject
stale lookups as in the held inspection test. Closure and a pending
cancellation both leave actual termination unconfirmed. Drop the worker
to close subscriptions and join background consumers before shutdown.

## Verification

Run from this crate with Rust 1.100.1. The [tests](tests/stream.rs)
and [workload](examples/burst.rs) use disposable histories and independent
in-memory checkpoint holders. They exercise file reopen and custody loss.
Production checkpoint storage, power failure, real adapters and native
rendering remain untested.

```sh
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo build --locked --all-features
cargo test --locked --all-features
cargo test --locked --test stream
cargo run --release --locked --example burst
```

The 17 regular cases passed on macOS 27.3.1 arm64 and Debian 13.8
aarch64 (Linux 7.0.14-linuxkit, offline container). On Linux only,
provision a separate empty 8 KiB tmpfs at `/full` with 4 KiB pages,
for example Docker `--tmpfs /full:rw,noexec,size=8192,mode=1777`.
Keep the build and cargo directories on other filesystems. Run separately
to force a partial terminal write without filling the system volume.

```sh
TMPDIR=/full cargo test --locked --test stream -- --ignored --exact disk_full_during_a_terminal_frame_fences_the_worker
```

| Criterion | Observed result |
| --- | --- |
| AC-01 | A held snapshot stayed at cursor 1 as the next task started. Abandoned readers did not prevent completion. |
| AC-02 | Reopened entries matched the audit page. A rejected success claim stayed unknown during disconnected cancellation. A terminal failure survived a later claim. |
| AC-03 | At the scheduler threshold an extra disconnect failed. Cancellation still reached confirmation. The reader retained the first and last points. |
| AC-04 | The Linux tmpfs returned storage full after a partial write. Admission stopped, the reader saw the stop, and prefix inspection preserved the bytes and exposed only event 1. |
| AC-05 | Losing a stream anchor withheld the batch. Losing audit custody during a drain preserved the earlier terminal event. Corrupt, linked and stale files failed verification. |
| AC-06 | See the release workload below for replay, resource bounds and throughput. |

## Release workload

Each mode warms up for four histories and runs for ten minutes. Each
history queues eight jobs with four slots. Alternate two synthetic
offers, four evidence-backed completions and four confirmed cancellations.
The attached reader runs on a separate thread. The held reader waits
until shutdown. Every burst includes creation, sync, read-only reopen,
state comparisons and cleanup. The example emits one row per second with
event and terminal counts, peak waiting depth, skipped cursors and
individual burst durations in microseconds. Sample the example process
with `ps -o rss= -p PID` each second on macOS. Exclude warmup.

Measured on Apple M4 Pro, internal APFS SSD, macOS 27.3.1 (26C91),
Rust 1.100.1 release. Tested source tree
`06f1c34838e5eb2d497283a7c7576ea592fc90c4`, examples
`7e9137c2cbd402f067784f7f89719a0d862d67f1`, tests
`83e86ddebe0742fa9482246e2e2ffb3f87c8a63f`.
A pilot overlapping disk-intensive tests was discarded. A fresh run
completed all three modes sequentially with no concurrent test jobs.

| Reader | Events | Terminal/s | Relative | Skipped cursors | RSS KiB | Burst p95 / p99 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Detached | 76,896 | 42.72 | 100% | 0 | 2,656–3,536 | 222 / 240 |
| Attached | 79,128 | 43.96 | 102.9% | 13,188 | 3,200–3,280 | 226 / 252 |
| Held | 78,840 | 43.80 | 102.5% | 75,555 | 2,416–3,200 | 223 / 280 |

Terminal counts include the four cancellations in each burst. Successful
completions alone ran at 21.36, 21.98 and 21.90 per second. Both readers
cleared the [provisional 90% comparison](../../docs/research/alpha-evaluation/README.md#predeclared-provisional-budgets).
All 9,786 measured histories matched replay. Waiting depth peaked at four
in each mode. Minute median RSS showed no sustained growth. RSS samples
are aligned to the nearest process second. Percentiles use nearest rank
across individual bursts. The longest held burst took 1.65 s and left
one reporting interval empty. Its cause is unknown. One run cannot
establish a speedup or a production performance guarantee.
