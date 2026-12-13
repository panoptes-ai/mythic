# Portable repository storage

[GIT-01](../../docs/alpha/features/GIT-01.md) · [issue #27](https://github.com/panoptes-ai/mythic/issues/27)

A checkout carries [v0 records](../../docs/spec/mythic-format/v0/README.md)
as ordinary UTF-8 JSON. Each successful append adds one file. No index,
database, provider, Git executable or network access is needed to read it.
This is a proposed bounded layout for review.

| Under the checkout root | Purpose | Git |
| --- | --- | --- |
| `.mythic/.gitignore` | Exact version marker and ignore rules, LF line endings | Track |
| `.mythic/001.json` through `256.json` | Contiguous immutable record arrays, starting at 001 | Track |
| `.mythic/.pending` | Private incomplete batch and exclusive writer reservation | Ignore |
| `.mythic/local/` | Optional disposable caches, never read or created by the store | Ignore |

Keep credentials, transcripts, evidence payloads and migration backups
outside the checkout. Ignore rules cannot untrack files or prevent a forced
add. The caller must check index exclusions and prevent filters or line-ending
conversion from changing bytes. The library never stages, commits or runs Git.

## Read and publish

Use a blocking worker. Call `Store::create` explicitly on a trusted absolute
checkout path to initialize an absent layout. Use `Store::open` for subsequent
access. Both pin directory handles. `Store::read` validates the whole snapshot.
`Snapshot::records` borrows its contents and `Snapshot::export` returns a local
[inspector](../../tools/mythic-inspect/README.md) array in publication order.

1. Hash the exact source bytes with `content_id`. Store the SHA-256 and an inert
   reference in `sources`. The [fixture](fixtures/records.json) uses the bytes
   `stock > 0\n` and links a change to a decision and external test evidence.
   Commit source and records together without referring to the containing commit.
2. Pass the reviewed `Snapshot::id()` and a nonempty v0 array to `Store::publish`.
   The trusted host must check the exact normalized additions against its
   share policy, including every text and reference. Deny unknown content.
   The callback runs before any staging and again after the staged file sync.
   Keep authorization current and stable through the effect. A stored adoption,
   matching digest or quiet notification setting grants no permission.
3. Retain every revision. Equivalent integer spellings and identical replays
   add no duplicates. A different kind under an ID or divergent data under an
   existing ID and revision rejects the batch. New revisions never redirect
   earlier relationships. No pruning, migration or conflict resolution occurs.
4. Resolve external bytes separately. `Snapshot::evidence` distinguishes an
   absent evidence revision, redaction, unavailability, digest mismatch and
   matching bytes. Missing bytes leave the original claim and digest intact.
   No reference is dereferenced. Review any external export separately.

The snapshot ID chains SHA-256 over the previous 32 bytes (initially zero)
followed by each exact batch. It detects stale submissions relative to a
known snapshot. It cannot authenticate history or detect a removed tail in
an unfamiliar clone. Keep provenance and trust decisions separate.

## Bounds and recovery

Use local macOS or Linux filesystems with directory sync, no-link path
resolution and exclusive rename. The checkout, store and inputs must belong
to the effective user and exclude group and other writes. Use stable roots
and exclude untrusted writers, including through ACLs. Only cooperating
publishers may mutate the layout during a write. Descriptor checks cannot
isolate a malicious same-user process, concurrent in-place editor or mount
replacement. Coordinate Git operations separately.

The embedded schema has external resolution disabled. The bounded decoder
adapts the [fixture migration reader](../../tools/mythic-migrate/src/decode.rs)
because both predecessor tools expose only CLIs. Cap submissions and total
batch bytes at 1 MiB each, with 12 container levels, 256 members per container
and 256 distinct records across history. Also bound the sum of normalized
batch sizes to 1 MiB. Each stored batch must contribute a new revision. Reject
duplicate decoded keys, invalid numbers, unknown fields and future versions.
Preserve original bytes on refusal. Never run a fixture migration on a checkout.

Publication creates a single private stage exclusively, syncs its contents,
rechecks approval, history and staged bytes, then renames without replacement
and syncs the directory. The rename makes the complete batch visible.

| Observation | Recovery |
| --- | --- |
| Stale snapshot or competing publisher | Reread and review against the new snapshot. No automatic merge. |
| Pending stage | Reads ignore it. Stop all writers, quarantine the abandoned stage privately outside the checkout and retry from reviewed input. Never promote staging. |
| Lost acknowledgement or `Uncertain` | Reopen and compare the intended records by identity, revision and content. Retry against the current snapshot only after review. |
| Incomplete initialization, altered ignore file, gap or invalid batch | Preserve the directory. Compare with a trusted checkout before manual recovery. No automatic repair. |

## Verification

From this directory with Rust 1.100.1 and `/usr/bin/git` for the disposable clone test:

```sh
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo build --locked --all-features
cargo test --locked --all-features
cargo test --locked --test persistence
```

The [integration suite](tests/persistence.rs) passed on macOS 27.2.1 arm64
and Debian 13 arm64 under Docker, Linux 7.0.14-linuxkit. The manual inspector
check ran on macOS. Fault cases cover interruption boundaries and retries.
Physical power loss and hostile same-user processes remain untested.

| AC | Evidence |
| --- | --- |
| AC-01 | Local Git clone without hardlinks reproduced the snapshot ID, exact records and source digest. The one-batch export equals the cloned file. |
| AC-02 | One commit includes source, decision, change and relationship. Both relationship pairs resolved in FMT-03. |
| AC-03 | Read-only directory, incomplete stage, revoked approval, lost acknowledgement, substituted links and competing writers preserve earlier batches. |
| AC-04 | Withheld and mismatched test output retain the evidence revision. The partial example keeps the missing revision unknown. |
| AC-05 | Denied synthetic secrets in text and references created no stage. Only the ignore rules, batch and source reached the fixture commit. |
| AC-06 | Recomputed SHA-256 matched the cloned source. Appending revision 2 left the first batch and revision 1 endpoint unchanged. |

To repeat the inspector check, pipe the fresh clone's `Snapshot::export()`
to `cargo run --manifest-path tools/mythic-inspect/Cargo.toml --locked -- inspect --json -`
from the trusted repository root. Expect exit 0 and four resolved endpoints
for the fixture. Repeat with the inspector's `examples/partial.json` in a
separate repository and compare to `tests/golden/partial.json` in that tool.

The Cargo lockfile matches FMT-04's dependency graph. Registry checksums pin
Serde, serde_json, jsonschema (default resolvers disabled), rustix, sha2 and
test-only tempfile. The license inventory includes MIT or Apache-2.0 options,
MIT-0, Zlib and Unicode-3.0 terms. Native probes, build scripts and procedural
macros retain compiler-process trust. RustSec database
`9af89d8dc6de67777f9d58b78106c8add835ea2b` reported no known advisories.
