# Three-way metadata reconciliation

[GIT-03](../../docs/alpha/features/GIT-03.md) · [Issue #29](https://github.com/panoptes-ai/mythic/issues/29)

Both branches add batch 002. One limits ordering to stock on hand. The
other permits preorders. Both call their decision revision 2 and attach
different relationships to it. The [fixture](fixtures/) keeps each claim
with the exact record it describes. A clean metadata result says nothing
about whether source changes work together or the claims are true.

## Review and publication

1. On a blocking worker, read the trusted common base and the two branches
   with [Store::read](../mythic-store/src/lib.rs). Keep their snapshot IDs
   in **base, left, right** order. Give publication a separate checkout of
   that base. The host selects and pins these roots and verifies ancestry.
2. Call [Plan::new](src/lib.rs) with the three snapshots. Inspect
   `conflicts()` by UUID and revision and `alternatives(key)` for the three
   observed values. Inspect the original snapshots for related records.
   The plan borrows validated values. It never fetches a reference.
3. Use `clean()` for a conflict-free union. Otherwise `resolve(Choice)`
   requires the reviewed IDs, one explicit side for the entire disputed
   set, actor, rationale, observation time and two fresh v4 UUID URNs.
   Decline to publish if neither side fits or different conflicts need
   different choices. Keep the same choice, including both IDs, on retry.
4. Inspect `Proposal::additions()`. The trusted host must authorize the
   exact normalized batch, including every opaque reference and free-text
   field, on **both** callbacks to `Proposal::publish`. A resolution requires
   `Approval::AllowWithRetainedHistory` with independently confirmed IDs
   of all three recoverable Git histories. Ordinary approval suffices only
   for a clean union. Deny unknown, revoked or unavailable authority.
5. The library rereads live inputs before publication and after each
   approval. [Store::publish](../mythic-store/src/lib.rs) validates the
   whole addition, stages it and fences the destination. No Git operation
   runs in library code. Keep exclusive control of input histories, refs,
   retention and authority through the effect. Separate store reads cannot
   provide a transaction across checkouts.

## Conflict rules

| Observation | Result |
| --- | --- |
| Same normalized [v0](../../docs/spec/mythic-format/v0/README.md) value | One record, including equivalent integer spellings and nested references. |
| Independent additions | Keep both. Order new entries by UUID and revision for reproducibility. Never use order, clocks or batch numbers to choose a winner. |
| Base revision missing on either side | Report which side lost it. Keep the base and compatible updates. Absence grants no deletion. |
| Same address with different payloads, changed kind, exclusive revisions on both branches or competing supersession relationships | Require review. A choice cannot replace an immutable base value or change its kind. |
| Losing branch references a discarded alternative | Keep the disputed lineage and its dependent records in that branch. Follow exact reverse references transitively, including adoption, supersession, operations, compensation and relationship endpoints. Preserve independent additions. |
| Missing endpoint in a partial export | Leave its address intact. Never substitute a nearby revision or assign the missing UUID to a new review record. |

## Provenance and recovery

Retain the three original commits under durable, clone-visible Git refs
before resolving. Check that they reproduce the reviewed snapshots.
The host owns this guarantee and its lifetime. The fixture uses separate
branches in a disposable local repository. The library cannot protect
refs, authenticate a clone or prevent later history loss.

One append includes the selected additions, a proposed v0 change naming
the choice and disputed revisions, and an explicit adoption decision
referencing that change. Its actor and rationale explain the resolution.
The original records retain their own lifecycle. Stored adoption is a
claim and never grants permission.

To recover, open the resolved checkout and each retained history separately.
Compare the change's Base, Left and Right source digests with
`content_id(&snapshot.export()?)` in role order. The fourth digest covers the
chosen additions alone as a compact JSON array followed by LF, excluding
both provenance records. Check the adoption reference and reproduce the
proposal against the trusted histories. Digests bind content, not authority.
Keep conflicting values in their own stores so identical addresses cannot
silently change meaning.

An exact ordered result is a read-only replay. A different destination,
changed input or conflicting choice requires fresh inspection. On
`Uncertain`, reopen before retrying. On `Pending`, stop publishers and
follow [store recovery](../mythic-store/README.md#bounds-and-recovery).
Never adopt staging. Preserve all inputs on refusal.

## Limits and evidence

The store's local filesystem and trusted-writer requirements apply.
Each history has at most 256 records and 1 MiB of batch data. A resolution
needs two free records after merging, plus space for provenance. The
rationale is limited to 4,096 bytes and the generated review to 16,384
bytes. Oversize or malformed submissions fail as a unit. The isolated lock
uses the same registry packages and checksums as GIT-01. Test-only rustix
and tempfile already occur in that graph. The local RustSec database at
`c5d0516f42507460e57f18636b3dccc07e4344cb` reported no known advisories.

Run with Rust 1.100.1 and /usr/bin/git from this directory.

```sh
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo build --locked --all-features
cargo test --locked --all-features
cargo test --locked --test reconciliation
```

The [18 integration tests](tests/reconciliation.rs) passed on macOS 27.2.1
arm64 and Debian 12 arm64 in Docker on Linux 7.0.14-linuxkit. The Git
cases use synthetic local repositories, fixed commands, isolated config
and disabled hooks. Fault injection covers a pending stage and changes
during review. Physical power loss and malicious same-user processes
remain outside this verification.

| Criterion | Observed evidence |
| --- | --- |
| AC-01 | Two local branches added batch 002. Three independent records survived and an equivalent replay appeared once. |
| AC-02 | Both revision 2 values remained inspectable. Clean publication was blocked. Kind changes, competing revisions and competing replacements required review. |
| AC-03 | Deleting the base batch on one branch preserved the accepted constraint and the concurrent update pointing to it. |
| AC-04 | Rebasing onto an unrelated change and replaying in a fresh clone left identical exports and a clean Git diff. |
| AC-05 | A clone without local optimization or hardlinks recovered actor, rationale, result digest, both alternatives and original endpoints. Stale input, mismatched retention, denial, revocation, malformed provenance and capacity exhaustion blocked writes. |
| AC-06 | Publication returns only a store snapshot ID. The library exposes no source merge, execution, semantic verification or adoption authority. |

## Downstream review

- RUN-02 should pin all three inputs and the separate destination, hold
  authority through publication and reopen on stale or uncertain results.
- ACT-02 can inspect alternatives and the proposed additions before
  authorizing a choice. Retain the original branches for dependent links.
- ACT-05 can verify the history and retry an identical choice. Replaying
  a receipt cannot undo source edits or external effects.

Each consumer remains blocked pending acceptance and its own Ready review.
