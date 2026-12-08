# Portable records v0

FMT-01, issue #24. **User-approved v0 contract; implementation PR pending integration.**
This is a bounded format discovery artifact, independent of the desktop, Git
storage layout, execution protocol and provider transcripts.

## Encoding and identity

UTF-8 JSON objects use JSON Schema draft 2020-12, pinned by
[schema/record.json](schema/record.json). The six kinds are decision (judgment),
intent (desired outcome), responsibility (owned concern), change (proposed or
observed modification), evidence (availability and observation claim), and
relationship (a directed, revision-specific assertion). Text states the human
meaning; relationship predicates have the literal meanings supports, implements,
affects, contradicts and supersedes. None trigger execution.

An identity is a lowercase UUID v4 URN generated independently of content,
commits, provider and process. Never derive it from Git or a session. Revision
is an immutable positive integer within an identity. Changing sources, status or
text requires another revision; gaps are allowed. Kind cannot change under an
identity. Two different objects at the same identity/revision conflict; identical
replays are idempotent. Divergent edits must remain conflicts, never last-write-wins.
Separate identities may contain identical text.

References always contain identity and revision. They may reference an absent
record in a partial export: resolution remains unknown, not false or authorized.
The fixture checker validates shape and conflicts within each fixture batch; it
does not resolve external records, authenticate actors, verify signatures, order
history or check authority. Separate batches are independent datasets.

Sources contain an opaque reference and SHA-256 source-content identity. Neither
is the record identity. References are data, never fetched by validation. They
need not be Git references. A rebased commit changes a source reference and record
revision, while the decision identity and source content identity can persist.
Observation time is a UTC string with second precision; its pattern checks shape,
not calendar validity, clock trust or ordering.

## Lifecycle and provenance

Classification is explicit (directly stated) or inferred (derived interpretation).
It is independent of lifecycle: proposed, accepted, rejected or superseded.
An inferred statement may be explicitly adopted without rewriting its origin.
Acceptance requires an actor, basis and exact provenance reference. Delegated
acceptance additionally requires a delegation reference. Continued conversation,
silence and notification preferences are not adoption. A structurally valid
acceptance remains a claim until its actor and scope are checked by the consuming
authority system. Repository text cannot grant permissions.

Superseded records require a replacement reference. A change can identify an
operation and the operation it compensates, both by stable revision reference;
compensation does not delete the original. The checker does not execute or assert
reversibility. Lifecycle transitions produce new revisions, never overwrite
history. Transition authorization and revocation are downstream responsibilities.

Evidence is available, unavailable or redacted, with observed, verified or unknown
verification. Available evidence requires a content digest; unavailable/redacted
evidence must have unknown verification and no content digest. Missing evidence
records mean absent evidence, distinct from an explicit unavailable/redacted
record. No payload or credential is required or permitted as a schema field.
Text/source references still need export screening; validity cannot establish
confidentiality or truth.

## Compatibility and deterministic representation

Version 0 is exact, not a compatibility range. Unknown versions are unsupported
for mutation. The checker reads without writing, retaining the input bytes in
place, and reports unsupported-version. A future importer must preserve original
bytes separately rather than normalizing unknown records. Unknown v0 fields are
rejected; extensions require a reviewed schema revision/version decision.
Duplicate JSON member names are outside this proposal's interoperable input
profile; the fixture tool uses serde_json's parser and does not detect them.
Production import must reject duplicates before semantic validation.

For fixtures, deterministic encoding is recursively sorted object keys, original
array order, two-space indentation, Unicode UTF-8, LF and one trailing newline.
Whitespace and member order do not affect record equality. This is not a signing
canonicalization standard; do not hash this encoding as an authenticated identity.
Record integers are bounded; equivalent JSON numeric spellings such as 1, 1.0
and 1e0 have the same integer meaning, including inside revision references.
The checker normalizes these values for conflict and replay comparison.
Do not normalize Unicode or opaque references. Round-trip tests compare JSON
values, preserving optional fields and revision references.

## Verification and acceptance evidence

Rust 1.100.1 and Cargo with registry access for initial locked dependency download:

```sh
cargo run --manifest-path tools/format-fixtures/Cargo.toml --locked --
cargo fmt --manifest-path tools/format-fixtures/Cargo.toml --check
cargo clippy --manifest-path tools/format-fixtures/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path tools/format-fixtures/Cargo.toml --locked
cargo run --manifest-path tools/factory/Cargo.toml --locked -- validate-roadmap
```

The runner accepts an optional fixture-root directory with valid/ and invalid/
children. Each JSON wrapper describes the case, exact expected result category,
and records. Wrappers are test metadata, not portable records. The external
jsonschema implementation reads the published schema independently of our semantic
checks. Each invalid fixture must fail for its declared category; tests deliberately
mislabel a future version to prove suite failure. All cases round-trip Unicode,
optional values and references through serde_json.

| Criterion | Evidence |
| --- | --- |
| AC-01 | valid/rebase.json: stable ID, different source and revision |
| AC-02 | proposal, explicit-adoption, superseded, all-kinds fixtures |
| AC-03 | delegation and compensation; missing-delegation rejected |
| AC-04 | revision-conflict, identity-kind-conflict and equivalent-numeric-revision; identical and equivalent-numeric-replay valid |
| AC-05 | future-version rejected; nonmutation unit test |
| AC-06 | UUID URNs and provider/language/process independent schema |
| AC-07 | available, unavailable, all-kinds redaction; false verification rejected |

Evidence paths are relative to fixtures/mythic-format/v0/. These are synthetic
format checks, not product acceptance or authorization tests. See decisions.md for
remaining gates. Exact tested source revision and command outcomes belong in the
PR/evidence record, avoiding a self-referential commit hash in tracked content.

## Security and tooling limits

The runner processes trusted local fixtures, not arbitrary production imports.
It bounds each file to 1 MiB, records and directory entries to 256, and uses the
JSON parser nesting limit. It refuses final-component symlinks on inspection but
does not provide race-safe filesystem confinement; parent symlinks and concurrent
replacement are outside this trusted development-tool boundary. No input content
is printed in errors, transmitted, executed or written back. Schema resolution has
network and filesystem features disabled; the bundled schema uses only local refs.
Production denial-of-service limits, duplicate-key handling, secure file opening
remain FMT-03 work, not claimed controls here.
