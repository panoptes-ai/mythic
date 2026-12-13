# Local audit history

[SEC-03](../../docs/alpha/features/SEC-03.md) · [Issue #32](https://github.com/panoptes-ai/mythic/issues/32)

This headless library records decisions and observations for one local history.
A matching checkpoint establishes byte order and integrity for a particular
prefix. It cannot establish authorization, truth, completeness or the outcome
of an operation. No audit record can release an effect.

## Host contract

1. On a worker thread, pass an open handle to a private, host-controlled
   directory outside the checkout. Call `History::create` once with a fresh
   v4 UUID URN. Retain the returned genesis checkpoint independently. Use
   `History::open` on restart. Missing files must be investigated.
2. Under the exclusive lock, obtain the latest checkpoint for that store
   from the trusted holder. `history.writer(checkpoint)` verifies the full
   prefix and requires an exact end. `writer.append(&entry)` returns the next
   checkpoint only after syncing the frame. Persist the **whole checkpoint**
   in order before acknowledging the event or continuing. Stop on any write,
   sync or retention error. An error can leave bytes on disk.
3. Drop the history to release the lock. A competing open returns
   `AuditError::Busy` while locked. After a wait, reopen and refresh the
   checkpoint. Never advance from an old head over a later append.
4. Use `history.verify(Some(checkpoint))` for an independent scan. Pass
   `None` for missing or untrusted checkpoints. Keep the report with any
   interpretation of the history.

Trust the host to authenticate actors, resolve authority, assign stable
identities, classify observation sources and select the correct checkpoint.
Never deserialize provider or repository data as trusted entries or anchors.
Use [v0 execution](../../docs/spec/mythic-execution/v0/README.md) references
and the [SEC-01 decision](../../docs/spec/mythic-authority/v0/README.md).
The host supplies revision references for intent and task contract, plus the
initiating actor. Keep the request's operation, authority and required evidence
even when resolution fails. Assign each redacted observation its own
`record` reference. Its timestamp follows the v0 UTC shape. File order
determines sequence.

For example, `secret-use` retains authority …0002 revision 1 with resolved
revision 1, empty scope, simulated class and `outside-grant`. The unresolved
case retains …0004 revision 1 with no resolved revision. `Decision::result`
maps the reason to the v0 result. Consistency checks cannot prove enforcement.
The host must record a provider claim separately from local process results
and independent checks, even when they disagree. Supply only non-secret IDs.
No command, path, transcript or free-form diagnostic belongs in an entry.

## Retention, recovery and limits

The caller pins the directory and controls ownership, ACLs and replacement.
The crate opens only `history` relative to that descriptor, refuses symlinks,
non-regular files, multiple links, a different file owner and group or other
mode permissions. Creation is exclusive with mode 0600. All operations use the
locked file descriptor. Use a local filesystem with working advisory locks.
Locks coordinate cooperating processes. They cannot constrain the OS, an
owner ignoring locks or a compromised checkpoint holder.

Internal v1 starts with a 16-byte magic value and a 16-byte store UUID.
The initial digest is SHA-256 of that header. Each step hashes the previous
32-byte digest followed by exactly 1,024 bytes of JSON padded with ASCII
spaces. The external checkpoint contains the count and digest. The store
cannot choose its own anchor. Each append uses one fixed frame. Verification
streams through at most 65,536 frames (64 MiB) with constant working space.
A writer reuses its verified head while it holds the lock.

| Verification result | Meaning and response |
| --- | --- |
| `Verified` | All current bytes match the supplied checkpoint. This says nothing about events before creation or after the last retained anchor. |
| `VerifiedPrefix` | Only entries in `0..covered` match. Treat the suffix as unknown. |
| `MissingCheckpoint` | Nothing is covered. A digest computed from the suspect store cannot restore trust. |
| `Truncated` or `Mismatch` | Nothing is covered by this checkpoint. Preserve the store, investigate and check independent backups. |

After interruption, check the latest independently retained anchor. Only
`recover` may remove a torn tail, and only when fewer than one frame follows
a matching prefix. It syncs the truncation and returns the discarded byte
count. Preserve a copy first if needed. A complete extra frame remains
unverifiable even if its JSON claims success. Writes stay blocked. Recover
the matching checkpoint independently or preserve the original and start
a separate history with an explicit gap. Never infer completion or replay
an effect from recovery.

Retain the full file, latest checkpoint and any earlier anchors needed for
review. Protect the holder against replacement and rollback. Rotate to a new
directory and ID at the limit. No automatic pruning or cross-store continuity
is implied. Removing unanchored events, omitting an operation,
or rolling back both store and holder together can escape detection.

## Export

`history.export(checkpoint, start..end)` returns up to 256 covered entries
and the verification report. Offsets are zero-based. The same scan hashes
the bytes used for the page. Serialize this page for local audit inspection.
`page.portable_json()` emits only proposed, redacted [v0 evidence](../../docs/spec/mythic-format/v0/README.md)
with unknown verification and an operation reference. It preserves repeated
observations and rejects conflicting record revisions within a page.
Use the [inspector](../../tools/mythic-inspect/README.md) on combined batches
within its limits. It checks structural conflicts, never audit integrity.
Review identifiers and times for disclosure before sharing.

## Verification evidence

Baseline `3db9e78f0142a322fac13dcfd8a58fd899603110`. Rust 1.100.1 on
macOS 27.2.1 (26B131, arm64) and Linux 7.0.14-linuxkit (aarch64, isolated
Rust 1.100.1 slim container). [History tests](tests/history.rs) use synthetic
inputs, disposable local files and real file locks. Interruption cases
reproduce persisted byte states, without simulating physical power loss.

| Criterion | Evidence |
| --- | --- |
| AC-01 | All 22 SEC-01 previews and both effect rechecks round-trip. The denial and unresolved cases retain distinct authority evidence. Synthetic markers stay out of storage, exports and errors. |
| AC-02 | Same-length alteration, reorder, duplicate substitution and deletion fail verification. Two barrier-synchronized writers cannot advance the same checkpoint. |
| AC-03 | Reopen before, during and after a frame write, after sync and after checkpoint retention. Recovery preserves unknown outcomes and permits a subsequent failure record. |
| AC-04 | Missing anchors, zero-length files and whole or partial truncation have zero coverage. |
| AC-05 | Reports identify the supplied checkpoint, byte count and covered prefix. Another store's genesis fails. Uncovered entries cannot be exported. |
| AC-06 | [Partial export](tests/partial.json) preserves provider success alongside local and independent failures. All three remain redacted with unknown verification. |

Run from the repository root. Expect all checks to pass, 13 simulated traces,
one inspector replay test and exit 0 for the partial export. The final pipeline
intentionally exits 1 with two `revision_conflict` results. Reverse the array
to check the other order.

```sh
manifest=crates/mythic-audit/Cargo.toml
cargo fmt --manifest-path "$manifest" --all --check
cargo clippy --manifest-path "$manifest" --locked --all-features --all-targets -- -D warnings
cargo test --manifest-path "$manifest" --locked --all-features
cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --
inspector=tools/mythic-inspect/Cargo.toml
cargo test --manifest-path "$inspector" --locked --test cli exact_replay_and_conflicts_in_both_orders
sample=crates/mythic-audit/tests/partial.json
cargo run --manifest-path "$inspector" --locked -- inspect --json - < "$sample"
jq '[.[0], (.[0] | .text="different")]' "$sample" |
  cargo run --manifest-path "$inspector" --locked -- inspect --json -
```

## Downstream use pending acceptance

RUN-01 and SEC-05 need ordered decisions, failures and revocation rechecks.
RUN-05 needs the checkpoint and interruption rules. MAP-02 and MAP-04 must
preserve source distinctions and revision links. REL-02 can reuse the race,
alteration, interruption and disclosure fixtures. Host custody, runtime wiring
and product acceptance remain separate work.
