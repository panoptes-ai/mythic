# Read-only checkout observation

[GIT-02](../../docs/alpha/features/GIT-02.md) · [issue #28](https://github.com/panoptes-ai/mythic/issues/28)

A staged change, an unstaged edit and a new decision revision can all
occur at the same commit. The observer keeps those inputs separate so a
delayed analysis can still explain the version the developer inspected.

## Worker contract

Run [Observer](src/lib.rs) on a blocking worker. The trusted host approves
a stable, absolute checkout root, its Git and [v0 store](../mythic-store/README.md)
metadata, and a fixed list of relative file names. Include possible move
destinations, even when absent. Changing the scope requires a new observer.
Stop using the observer and its results if approval is revoked. Screen all
bytes, digests and metadata separately before sharing.

1. Call `Observer::open` and `rescan`. Poll at host reconciliation points,
   periodically while watching, and before relying on delayed results.
   The library starts no thread, timer or OS subscription. Polling finds
   persistent changes even when no event arrived.
2. Feed any change, sequence gap or overflow to `Invalidator::invalidate`.
   One atomic bit coalesces them. Schedule a full rescan on the worker.
   While dirty or after any failure, `current()` returns `None`. Display
   freshness as unknown and keep earlier evidence under its original revision.
3. Inspect the returned `Update`. Compare `previous` and `observed` for
   Git and store revisions. Use sorted `changed_paths` to target source
   invalidation. An empty list can accompany a new generation after event
   loss, staging, ref movement or a metadata change.
4. Clone the snapshot handle and call `Snapshot::analyze` with a trusted
   local analyzer. Read captured `Source::bytes` instead of reopening paths.
   Retain `Analysis::snapshot` with the result. Check `Analysis::is_current`
   against the reconciled observer at use time. A historical result stays
   inspectable. Never transfer it to a later request by matching HEAD.

The immutable snapshot handle is the in-process identifier. Clones share
one allocation. Generation numbers increase within one observer only. Quiet
polls preserve identity. A successful recovery issues a new generation even
when the observed bytes are identical. No cross-process identity is implied.
The host bounds its own concurrent jobs and retained snapshots.

## What a scan establishes

Two complete passes must agree. `begin_scan` and `Scan::finish` expose the
same boundary for testing or cancellation. Dropping a scan invalidates
freshness. Each pass reads exact bytes, checks file identity and metadata,
and reads validated records through `Store::read`. The worker rechecks
approved paths including absences after the second pass. An intervening
notification, detected race or incomplete read requires another scan. There
are no internal retries. Back off on persistent errors.

| Input | Interpretation |
| --- | --- |
| Git | Detached HEAD or loose local branch, declared 40- or 64-digit hex object name, SHA-256 of the raw index including cache changes |
| Source | Approved path, owner execute bit, file identity, exact bytes and SHA-256 via `mythic_store::content_id` |
| Store | Ordered batch ID and immutable v0 records, including independent decision UUIDs and revisions. References remain inert. |

A verified move requires the same device and inode and unchanged digest.
The previous file stays open through comparison to prevent inode reuse.
Moves without that proof report newly appearing equal-content candidates
as ambiguous, even for a single copy. Changed bytes or a move outside scope
can yield only path invalidations. No similarity score, intent or semantic
compatibility is inferred.

## Trust boundary and limits

- Use local macOS or Linux filesystems with stable open file identities,
  descriptor-relative lookup and no-link root resolution. Use the store's
  ownership and ACL requirements. The root, traversed directories and files
  must belong to the effective user and exclude group and other writes.
  Reject traversal, symlinks, multiply linked files, special files and
  duplicate file identities. Keep mounts and root ancestors trusted.
- Approve 1–64 distinct UTF-8 paths of up to 512 bytes and 16 components.
  Exclude control characters, backslashes, empty or dot components and
  reserved Git and Mythic directories. Limit each file to 1 MiB and their
  sum to 8 MiB per pass. Up to three sets of source handles coexist during
  a scan. Historical snapshots retain bytes without retaining descriptors.
- Use a normal checkout with a real `.git` directory, an existing index
  (DIRC v2–4, up to 8 MiB) and a valid v0 store. HEAD and loose ref files
  are capped at 512 bytes. Local branch components use ASCII letters,
  digits, dot, hyphen and underscore with traversal and lock names excluded.
  Missing refs, packed-only branches, unborn HEAD, linked worktrees and
  an occupied index lock cannot establish freshness.
- [Filesystem reads](src/checkout.rs) execute no Git, hooks, filters or
  helpers. Git configuration, objects and index entries are never resolved.
  The index header check does not verify its checksum or extensions. Object
  names are claims. Split indexes, reftables and nonstandard layouts are
  outside the supported profile.
- This is point-in-time observation under cooperating local writers.
  Separate reads cannot provide an atomic filesystem transaction, detect
  every transient edit between polls or isolate a hostile same-user writer.
  Coordinate Git operations separately when stronger guarantees are needed.

## Verification and MAP-01 handoff

From this directory with Rust 1.100.1 and `/usr/bin/git` for disposable tests:

```sh
cargo test --manifest-path ../mythic-store/Cargo.toml --locked --test persistence
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo build --locked --all-features
cargo test --locked --all-features
cargo test --locked --test observation
```

The [20 observation tests](tests/observation.rs) and 19 prerequisite tests
passed on macOS 27.2.1 arm64 (Apple Git 2.54.0) and Debian 12 arm64 in
Docker (Linux 7.0.14-linuxkit, Git 2.39.5). The tests use a
[stock fixture](fixtures/catalog.txt) and the accepted
[linked records](../mythic-store/fixtures/records.json).

| Criterion | Evidence |
| --- | --- |
| AC-01 | A silent edit changes only the source. Staging changes the index digest. Independent reads check the observed bytes and Git state. |
| AC-02 | A move among copies verifies both paths. Two copies without continuity remain ambiguous. Modified bytes cannot confirm a move. |
| AC-03 | Rebase, squash, forced local ref update and missing source retain the decision identity and revision. |
| AC-04 | Coalesced signals, loss between passes, abandoned scans, concurrent edits, link swaps, invalid records and index locks invalidate freshness. Stable recovery fences old results. |
| AC-05 | A barrier holds an earlier analysis until the next one finishes. Only the matching observer and snapshot can report current evidence. |
| AC-06 | Fixture checks compare raw index, HEAD, refs and unrelated dirty bytes around reads. Invalid Git configuration and excluded links do not affect inspection. |

The lockfile reuses the store's registry packages and checksums, including
rustix with std, fs and process and test-only tempfile. No additional external
build scripts or license terms. Cargo Audit reported no known vulnerabilities
at RustSec revision `c5d0516f42507460e57f18636b3dccc07e4344cb`.

MAP-01 can consume the snapshot, path changes and uncertainty rules after
acceptance and a separate readiness review. Project inventory, authority to
expand the file list and language analysis remain outside this library.
