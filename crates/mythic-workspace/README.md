# Local task workspaces

[RUN-02](../../docs/alpha/features/RUN-02.md) · [Issue #34](https://github.com/panoptes-ai/mythic/issues/34)
· Baseline `b593490e1392b01e774aee3f6237ccae36b14e5a`

Two tasks can start from the same commit and edit independent files.
A task can retain a candidate without changing the shared target.
Publication requires a separate review of the exact combined result.
The [isolation tests](tests/isolation.rs) use synthetic writers and real
local Git histories. No adapter or UI is involved.

## Host contract

Run [Project](src/lib.rs) on a blocking worker with one serialized owner.
The trusted host authenticates the actor, obtains current policy and
exclusive custody for each operation, and binds `Job` to the matching
[RUN-01](../mythic-runtime/README.md) task and operation revision.
The binding actor is the publishing principal in this profile. Recheck
after waits. Keep policy, ownership, retention and the affected files
stable through each effect. Return false on any uncertainty. An observation,
a stored decision or a prior approval cannot authorize a later effect.

1. Call `Project::create` on a **new** path in an existing private directory
   with an approved clean export. The initial commit belongs to the new
   managed history. Keep any upstream identity separately. The library
   never opens a user checkout or its index. If the export omits the
   [v0 store](../mythic-store/README.md), the managed copy starts with an
   empty one. Retain the private bare repository returned by `history()`.
2. Read `target()` and authorize `allocate` for that exact commit and file
   set. Give the writer only its own directory. Other workspaces may run
   concurrently. Each task and operation revision can be allocated once.
3. Stop the writer and confirm exclusive access. Authorize `Inspect` only
   for a directory whose entire supported contents may be read. Review
   **all** bytes and paths for `Retain`, including new files that Git might
   ignore. The first approval permits private object storage. The second
   permits creating a clone-visible task branch. A retained candidate is
   immutable. Use a new job for further work.
4. Obtain `inputs(job)`. Call `integrate` with these exact base, candidate
   and target IDs. Review `Reconcile` additions on both store callbacks.
   Review `Publish` with the complete file set before staging and the
   resulting commit ID before advancing main. Compare omissions as well as
   additions to the reviewed target. The commit records task, actor,
   operation, intent, contract and all three inputs. Its parents are the
   previous target and the candidate, in that order.
5. Call `cleanup` only after integration or explicit disposition of the
   candidate. Both `Remove` approvals require confirmed quiescence, current
   ownership, recoverable history and permission to remove this exact copy.
   Neither cancellation nor a simulated terminal status proves process
   exit. Cleanup ends integration eligibility for that workspace. Dropping
   the owner never deletes a task directory.

## Publication and recovery

The base is a previously confirmed managed target. The candidate descends
directly from that base. Every successful integration retains the previous
target as its first parent. Only the host may control Git state. Source
comparison uses complete bytes and the executable bit, including absence.
One-sided and identical edits combine. Divergent changes to one path,
including delete versus edit, stop publication. No line merge or semantic
compatibility verdict is attempted.

[Metadata reconciliation](../mythic-merge/README.md) uses private copies
of the three frozen stores and a fourth base copy. Only a clean proposal
can publish. The combined store and source files enter one Git tree.
Task and target refs keep the original histories reachable. No automatic
choice is made for conflicting decisions.

| Result | Host action |
| --- | --- |
| Stale review | Preserve both branches. Inspect the current target and obtain fresh approval. Never silently retry. |
| Conflict or denial | Leave the target alone. Compare the retained branches and their decision records. Private Git objects may remain after a refused ref update. |
| Confirmed replay | The same job and inputs return the historical receipt without changing refs. This says nothing about the current tip. |
| Uncertain ref update | The owner stops mutations. Inspect main and task refs and verify parents, receipt fields and trees independently. Do not restart or infer success from a loose object. |
| Allocation or cleanup failure | Inspect the private root and `remaining()`. Check identities again before acting. An interrupted cleanup may have removed some owned entries. Never recursively delete an unfamiliar path. |
| Store failure | Preserve the originals and follow [store recovery](../mythic-store/README.md#bounds-and-recovery). Never promote staging. |

## Limits

- Use local macOS or Linux storage, stable private ancestors, mounts and
  ACLs, trusted Git control files and cooperating writers. The host must
  exclude other writers during review and removal. Separate directories
  provide no sandbox against a hostile process with the same credentials.
  Native termination and restart reconciliation belong to RUN-03 and RUN-05.
- [Capture](src/files.rs) accepts up to 512 entries, 12 components per
  path, 256 bytes per path, 1 MiB per file and 8 MiB total. Names support
  ASCII letters, digits, space, period, hyphen and underscore. Reject
  trailing periods or spaces, aliases, links, devices, empty subdirectories,
  Git control paths and private store state. Only regular file bytes and
  owner execute status are portable. Keep other filesystem metadata and
  secrets outside these workspaces.
- Up to 32 jobs per owner, including finished jobs. Keep their replay
  identities. The host limits active writers, retries, disk allocation and
  history retention. Failed operations can leave private staging or
  unreferenced Git objects. Power loss and hostile same-user races are
  outside the verified profile.
- [Git](src/git.rs) runs fixed local plumbing via `/usr/bin/git` in a fresh
  private repository with a cleared environment, no hooks, no transport
  and no content filters. Commands have a ten-second deadline, bounded
  inputs, discarded diagnostics and a 32 KiB result limit. Verify the
  installed binary and its helpers before use.
- The generated lockfile reuses registry versions and checksums from the
  runtime and merge dependency graphs. No new registry package, license or
  build script. Cargo Audit reported no known vulnerabilities with local
  RustSec database `c5d0516f42507460e57f18636b3dccc07e4344cb`.

## Verification

Run from this directory with Rust 1.100.1. Both unit cases and 24
integration cases passed on macOS 27.3.1 arm64 with Apple Git 2.54.0
and Debian 12.15 arm64 with Git 2.39.5 in a network-disabled Linux
7.0.14-linuxkit container. The storage-full case injects a short write
followed by a storage error without exhausting the host disk.

```sh
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo build --locked --all-features
cargo test --locked --all-features
cargo test --locked --test isolation
```

| Criterion | Evidence |
| --- | --- |
| AC-01 | Barrier-synchronized writers edit the same path independently. Both results survive and main stays at the base. |
| AC-02 | Competing publishers advance once. A new review combines disjoint changes. A fresh clone reproduces both parents and the task receipt. Replay leaves the tip unchanged. |
| AC-03 | Divergent source or decision revisions block publication. External target movement, revoked approval and late edits invalidate review. |
| AC-04 | An existing dirty destination retains index and file bytes. Revocation and an injected partial write leave no allocated task. |
| AC-05 | A clone without local optimizations recovers the [decision](fixtures/decision.json), combined source, base and candidate. A denied metadata append prevents source publication. |
| AC-06 | Changed ownership, links, missing retained bytes, an uncertain update and ignored files all prevent removal. An interrupted cleanup stops at a replacement. A successful cleanup retains the branch. |

For downstream review, RUN-03 needs the removal guard and remaining paths,
ACT-01 the reviewed input identities and conflict cases, and RUN-05 the
receipt, replay boundary and uncertain update fixture. Each requires a
separate readiness review.
