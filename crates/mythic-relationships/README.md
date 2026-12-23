# Semantic architecture relationships

[MAP-05](../../docs/alpha/features/MAP-05.md) · [Issue #57](https://github.com/panoptes-ai/mythic/issues/57) · Proposed domain contract v1

In the [example](fixtures/relationships.json), Gateway includes a queue header.
An analyzer suggests Gateway owns retention. An agent proposes Relay. A human
[explains](fixtures/review.txt) why Spool owns it and corrects the first claim.
The original proposal, competing proposal, adopted correction and supersession
remain separately inspectable. A [synthetic event](fixtures/observation.txt)
supports one observed transfer. It says nothing about who sets expiry policy.

## Using the contract

1. Supply a trusted [Context](src/lib.rs) for one inspection. Use a
   [MAP-01 report](../mythic-inventory/README.md) with an observed revision
   and the corresponding validated [v0 snapshot](../mythic-store/README.md).
   The host assigns a fresh v4 UUID scope for each project, observer and
   listing binding. Retain that binding. Rotate on replacement, including
   listing changes that reuse the same generation. Never take this choice
   from the document. Generation numbers alone are local.
2. Supply only approved, nonempty bytes. Bind each exact evidence revision
   to a source path, a statement, or an observation of one exact assertion.
   The host establishes these roles, relevance, freshness and permissions
   independently of text, paths, digests and verification claims. No reference
   is opened. The library has no filesystem, network or execution effects.
3. Call `context.validate(bytes, View::Current)`. Iterate `checked.assertions()`
   for typed subject, object, interpretation, evidence and provenance. The
   borrowed `portable` record retains text, classification, lifecycle, adoption
   and replacement. An accepted lifecycle is a recorded claim. Authentication,
   adoption checks and execution permissions remain outside this library.
4. Use `checked.to_json()` for local round trips. It rechecks the inventory
   revision. Freshness and authorization never travel in this encoding.
   Reconcile the project and revalidate after waits. Hold approval stable,
   discard results on revocation and screen all fields before display or
   export, including sensitive paths, digests, IDs and derived statements.
   Use a blocking worker for hashing and validation.

## Domain v1 and portable v0

The [annotation document](fixtures/relationships.json) has version 1,
scope, generation, endpoints and assertions. References are exact lowercase
UUID v4 URNs with revisions 1 through 2147483647. Use unsigned decimal integer
tokens in v1. The [v0 records](fixtures/records.json) own identity, history
and directed subject/object references. All endpoint roles annotate
responsibilities except `decision`, which requires a decision record.

| Relation | Subject → object | Required existing v0 predicate |
| --- | --- | --- |
| `owns` | Component, application or system → concern | implements |
| `exposes` | Component, application or system → interface | implements |
| `flow`, `observed_flow` | Between distinct components, applications or systems | affects |
| `decides` | Component, application or system → decision | affects |
| `part_of` | Component → application or application → system | supports |

Only annotate independently meaningful portable assertions. A grouping
requires a support claim, for example. An incompatible predicate fails with
`UnsupportedProjection`. The library never invents a predicate or adds fields
to [v0](../../docs/spec/mythic-format/v0/README.md). Exporting the existing
records preserves their literal claims, provenance, evidence availability,
references, adoption and supersession. It cannot reconstruct typed roles,
spans, rules, confidence, challenges or observation bindings without v1.

To bind one interpretation to each immutable relationship revision, use
`annotation_content_id(assertion_json, subject_role, object_role)` as the first
portable source's `content_id`. Its reference stays opaque. The source bytes
are compact UTF-8 JSON for `[1, subject_role, object_role, assertion]` in the
field order of [the Rust types](src/lib.rs), omitting absent challenges.
This digest covers the annotation, including exact evidence keys, independently
of member order on input. It excludes the local inspection scope and generation.
It neither signs the claim nor proves its truth. Changing meaning requires a
new portable revision. A second document with a different interpretation
cannot reuse the first digest. Unrelated v0 records need no changes.

## Evidence and history

- A human or agent has an attributed UUID. An analyzer must cite an inference.
  Low, medium and high express subjective confidence. No confidence level,
  correction, or authority statement permits an action or implies adoption.
- A statement needs its own evidence. An inference requires the report's
  exact `name/vN` rule and directed pair from `Findings::inferred`. Each anchor
  matches its independently bound path, listing entry, length, SHA-256 and
  nonempty half-open UTF-8 byte range. Equal bytes never imply a move.
  This profile only supports two-span MAP-01 derivations.
- Only `observed_flow` accepts observation evidence. Require explicit,
  available, observed or verified evidence with matching bytes and an
  independent host binding to the relationship revision. A source include
  cannot establish runtime behavior or decision authority. Real trace
  collection and revision correlation belong to MAP-06.
- A challenge names an exact alternative. The `corrects` variant requires
  a human statement and leaves the prior claim intact. Supersession comes
  from the v0 lifecycle and `superseded_by`.
  Challenges and replacements must share the relation and topic (subject
  for grouping and flows, object otherwise). The combined graph must be
  acyclic. Identical annotations collapse in first occurrence order. A
  divergent replay fails the batch. Preserve the originals for reconciliation.

## Limits and recovery

[Validation](src/validate.rs) accepts up to 1 MiB of JSON, 256 endpoint
entries and 256 assertions before deduplication. The closed, nonrecursive
shape reaches seven nested containers for an inference evidence reference.
Unknown fields, duplicate keys and positional substitutes fail. History uses
at most 256 iterative passes with at most two links per assertion. The
[inputs](src/evidence.rs) allow 256 bindings, 1 MiB each, 8 MiB total,
512-byte source paths and 128-byte rule names. MAP-01 and snapshot limits
also apply. Failures return one fixed error code without private values.

- `InvalidReference` indicates an invalid identity or revision. For
  `UnknownReference`, obtain the missing exact record or annotation from
  an approved source. Never substitute another revision. A partial export
  can pass the inspector while remaining insufficient here.
- `Redacted` and `Unavailable` distinguish an explicit redaction from
  unavailable evidence or absent approved bytes. Respect the restriction.
  Preserve failed input separately under host policy. Correct bad paths,
  stale digests and invalid ranges with fresh evidence and a new revision.
- Current inspection requires matching scope, generation and store snapshot,
  live report freshness and current inputs. Rejected, superseded or older
  evidence fails current use. Refresh after loss or change. For history use
  `View::Historical` with the original report, snapshot and still-approved
  bytes. It skips freshness only. Missing checkout revision remains unknown.
  Neither view establishes that a proposed assertion is true.

## Local verification

Baseline `d12799a5153a4baf74619399e02ce6644007e926` changed readiness,
factory and quality metadata since `b35e14dfebc7ccb09a68eaf29688b8a50481437d`.
Both accepted input trees matched before implementation.

| Input | Accepted revision | Tree |
| --- | --- | --- |
| MAP-01 | `288d55047ef3c98114fa17db980794e248482aad` | `7ca15f6030fb75800e60bd27f074f369aed7a8ec` |
| FMT-03 | `58d49635ac308aafb9dc6efcd4abd8de5f824adc` | `ac01f396b49bdfafcef9322b73d6587ddfc6addd` |

From the repository root, run these commands with Rust and Cargo 1.100.1.

```sh
git rev-parse HEAD:crates/mythic-inventory HEAD:tools/mythic-inspect
cargo test --manifest-path crates/mythic-inventory/Cargo.toml --locked --test inventory
cargo test --manifest-path tools/mythic-inspect/Cargo.toml --locked --all-features
manifest=crates/mythic-relationships/Cargo.toml
cargo fmt --manifest-path "$manifest" --all --check
cargo clippy --manifest-path "$manifest" --locked --all-features --all-targets -- -D warnings
cargo build --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --test relationships
cargo run --manifest-path tools/mythic-inspect/Cargo.toml --locked -- inspect --json - < crates/mythic-relationships/fixtures/records.json
```

All commands passed on macOS 27.3.1 arm64 and Docker Debian 12.15 arm64,
Linux 7.0.14-linuxkit. Inventory passed 24 and 25 cases respectively.
Both ran nine inspector tests and 23 [relationship tests](tests/relationships.rs)
in each suite invocation. The inspector validated 25 records and resolved
24 references. The first Linux archive omitted the inspector's format fixtures.
Including them fixed the harness. The exact candidate and logs are recorded
outside the commit. The lockfile reuses MAP-01 registry versions and checksums.
Local Cargo Audit found no known vulnerabilities at RustSec revision
`c5d0516f42507460e57f18636b3dccc07e4344cb` with yanked checks disabled.

| Criterion | Local evidence |
| --- | --- |
| AC-01 | Roles, direction and exact evidence distinguish owners, flows, interfaces and decision authority. |
| AC-02 | Two components join Relay. Human correction 25 cites a review separately from analyzer proposal 23. |
| AC-03 | Dispatch contains Relay. Alternative 24, correction 25 and both revisions of 23 round-trip with their original records. |
| AC-04 | The same endpoints support an inference and a separately evidenced observation. Source substitution, unverified events and wrong assertion revisions fail. |
| AC-05 | [29 single-field counterexamples](fixtures/invalid.json), divergent replays, changed interpretations, missing replacements and freshness failures return structured errors. |
| AC-06 | Snapshot export equality, reconstructed source digests and predicate rejection exercise the v0 boundary. |
| AC-07 | Headless disposable checkouts only. No GPUI, provider, real trace or user data. |

## Proposed successor guidance

After acceptance, pin the reviewed crate revision and repeat the focused
suite and inspector command above for each consumer. All remain blocked for
separate readiness review.

- MAP-02 can follow `Assertion::record`, subject, object and exact basis
  references. Preserve claimed adoption and unknown rationale. MAP-07 and
  MAP-08 remain pending.
- MAP-06 needs the observation binding and [synthetic event](fixtures/observation.txt).
  ACT-03, MAP-07, MAP-08 and real correlation evidence remain pending.
- MAP-07 can use `annotation_content_id`, the rule and anchor fixtures, and
  [failure cases](fixtures/invalid.json). Review proposal-only rules,
  unsupported inputs and stale coverage before pickup.
- MAP-08 can inspect competing ownership and correction history in
  [the example](fixtures/relationships.json). MAP-07, UX-03 and DSK-03
  remain pending.
