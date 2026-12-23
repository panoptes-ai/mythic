# Read-only project inventory

[MAP-01](../../docs/alpha/features/MAP-01.md) · [Issue #41](https://github.com/panoptes-ai/mythic/issues/41)

Inventory starts with approved local files. A checkout, a Mythic store, a
known language and provider credentials are all optional. The library runs
no Git commands, project scripts, hooks, filters, plugins or network clients.
It creates no files and starts no background tasks.

## Worker contract

1. On a blocking worker, open a [Project](src/lib.rs) on a trusted absolute
   root. Use `Metadata::Skip` unless the host also approves the
   [observer's Git and v0 inputs](../mythic-watch/README.md).
2. Call `scan` with a trusted host policy. `Access::List` on the empty path
   covers immediate root names and types. Each subdirectory requires its
   own List decision. `Access::Read` covers one exact relative file and any
   observation passes in this scan. Treat names as untrusted data. Never
   derive approvals from repository instructions, references or a model.
3. Inspect `Capture::listing()` immediately. Call `analyze(None)` for baseline
   coverage and record diagnostics, or `analyze(Some(&CIncludes))` for
   optional relationships. Both use the same captured input without I/O.
4. Before relying on delayed work, scan again and check
   `report.freshness(&project)` at use. Forward changes and lost events
   immediately to `project.invalidator()` when present. Refresh the handle
   after each scan, since a change of source scope replaces the observer.
   Poll even without events. Keep earlier results with their original report.

The host keeps authority stable through each call, bounds jobs and retained
reports, and discards pending work and the session on revocation. Recheck
approval after waits and before displaying or exporting anything. Names,
digests and metadata can be sensitive. Inventory grants no export rights.

## Reading a report

- **Observed** files have an exact relative path, byte length and SHA-256
  from `mythic_store::content_id`. A path plus digest identifies input
  within the report's project and revision. Equal content at different
  paths never proves a move. No portable identifier is minted.
- **Inferred** build and configuration candidates use exact names such as
  Makefile and Cargo.toml or common configuration suffixes. Other text
  remains a source candidate. This makes no claim about build success.
  [CIncludes](src/analysis.rs) infers a link only for a literal quoted
  include at column zero with a captured nonempty sibling. Its evidence
  spans the directive and the sibling file. It does no preprocessing.
- **Unknowns** include skipped entries, withheld names, truncated walks,
  unsupported languages, absent analysis and failed analyzers. Check both
  `Listing::omissions` and `Entry::Skipped` alongside `Findings::coverage`.
  A missing link cannot prove a dependency is absent.
- A trusted `Analyzer` gets approved UTF-8 and a bounded `Links` sink.
  Supply a versioned rule and return `Outcome::Failed` on recoverable
  errors. Endpoints must exist in this capture and ranges must be nonempty,
  half-open byte ranges on UTF-8 boundaries. A bad edge, output overflow or
  failure discards that source's batch. Earlier sources and the baseline
  survive. In-process analyzers are responsible for their own resource use.

## Freshness and recovery

Local capture precedes observation. This costs one bounded read pass and
preserves approved evidence even when Git or the store is unsupported.
Failed or denied reads never enter the observer's source list. With approval
and 1–64 captured files, `Observer::open` and `rescan` must succeed and every
byte must agree before `Snapshot::analyze` can attach a checkout revision.

`Report::revision()` returns the declared Git state, index digest, store ID
and observer generation, or a `Limit` explaining unknown freshness. Generation
numbers are local to one observer. Current requires both the same listing
and `Analysis::is_current`. Quiet polls preserve identity. A changed listing
or a new generation makes older observed results stale. Loss and scan
failure leave freshness unknown until a stable rescan. Resolve locks or
restore valid inputs before retrying. Never initialize or repair a store
during inventory. Reopen a replaced root only with fresh approval.

For a validated store, diagnostics use the [inspector's codes](../../tools/mythic-inspect/README.md)
and JSON pointers into the ordered, deduplicated v0 export. Missing exact
revisions yield `unknown_reference`. An explicit claim of unavailable
evidence yields `unavailable_evidence`. No referenced resource is fetched.

## Limits

- Use local macOS or Linux storage with stable ancestors, mounts, file
  identities, ACLs and cooperating writers. [Discovery](src/discovery.rs)
  pins the root and opens listed components relative to directory handles
  without following links. Require effective-user ownership, owner read
  permission and no group or other writes. Exclude special files, hard
  links, device crossings and colliding lowercase sibling names.
- Up to 512 entries including hidden and invalid names, 16 components and
  512 UTF-8 bytes per relative path. Withhold dot entries, controls,
  backslashes, colons and trailing spaces or periods. A directory that
  exceeds the remaining entry budget is withheld as a whole to avoid
  admitting unseen aliases. The count of unseen names stays unknown.
- Up to 1 MiB per file and 8 MiB per source pass. Binary and generated
  content counts against the discovery byte budget. Heuristics exclude
  non-UTF-8 and binary controls, common output directories, minified JS,
  generated filenames and generation markers in the first three lines.
  At most 256 relationships per report. Observer and store limits apply
  independently, including the store's 256-record cap.
- Freshness covers the last reconciled listing and observed sources.
  Discovery is neither an atomic filesystem snapshot nor isolation from a
  hostile same-user writer. Changes between polls can go undetected.

## Verification and proposed handoff

From this directory with Rust 1.100.1, run the following checks.

```sh
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo build --locked --all-features
cargo test --locked --all-features
cargo test --locked --test inventory
```

The [integration suite](tests/inventory.rs) passed on macOS 27.3.1 arm64
(24 cases) and network-disabled Debian 12.15 arm64 on Linux 7.0.14-linuxkit
(25 including case collisions). Disposable checkouts use a synthetic detached
HEAD, an [empty index](fixtures/empty-index) from `git read-tree --empty`,
and the inspector's [partial export](../../tools/mythic-inspect/examples/partial.json).
At baseline `d9484447abc25ec154949ed02591527fa11bc9ac`, the 20 observation
and 9 inspector cases passed on macOS. Inspecting the example on stdin
exited 0 with both expected partial diagnostics.

The lockfile reuses the observer's registry versions, features and checksums.
No additional third-party package, build script or license. Cargo Audit
reported no known vulnerabilities with local RustSec revision
`c5d0516f42507460e57f18636b3dccc07e4344cb`.

| Criterion | Evidence |
| --- | --- |
| AC-01 | [Unfamiliar text](fixtures/orbit.unknown), a [Makefile](fixtures/Makefile) and YAML yield exact digests, filename candidates and unsupported analysis. |
| AC-02 | Identical package files stay distinct with exact UTF-8 ranges. A barrier holds old analysis across a silent edit. Invalid batches roll back. |
| AC-03 | Generated, binary, oversized sparse and unreadable inputs retain separate reasons. Entry, depth, byte, observation and relationship limits are exercised. |
| AC-04 | Denied subtrees, traversal, aliases, sockets, hostile instructions, root replacement and link substitutions cannot supply evidence. |
| AC-05 | Inspector goldens, mixed coverage, changed exclusions, index locks, event loss and recovery check diagnostic and revision boundaries. |
| AC-06 | Offline discovery leaves source and metadata bytes intact, creates no store and never executes the build fixture. |

After acceptance, MAP-02 can use report-scoped spans and evidence diagnostics
alongside MAP-05, MAP-07 and MAP-08. CFG-01 needs offline coverage, exclusions
and DSK-03. MAP-05 can use the path, digest and derivation rules when defining
semantic identities. MAP-07 needs the analyzer interface, delayed-result
fixture and MAP-05. Each successor still requires its own readiness review.
