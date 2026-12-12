# Inspect portable Mythic data

`mythic-inspect` validates a single document offline. It embeds the accepted
[v0 records](../../docs/spec/mythic-format/v0/README.md) and
[v0 execution](../../docs/spec/mythic-execution/v0/README.md) schemas at
build time. The binary needs no checkout, desktop, provider or credentials.

From the repository root, use Rust 1.100.1 and Cargo. The first fetch needs
registry access unless the locked dependencies are already cached.

```sh
manifest=tools/mythic-inspect/Cargo.toml
cargo fetch --locked --manifest-path "$manifest"
cargo build --offline --locked --manifest-path "$manifest"
bin=tools/mythic-inspect/target/debug/mythic-inspect
"$bin" inspect tools/mythic-inspect/examples/partial.json
jq '.records' fixtures/mythic-format/v0/valid/all-kinds.json | "$bin" inspect --json -
jq '.completed.request' fixtures/mythic-execution/v0/traces.json | "$bin" request --json -
jq '.completed.offer' fixtures/mythic-execution/v0/traces.json | "$bin" offer -
```

## Interface

```text
mythic-inspect <inspect|request|offer> [--json] <file|->
```

Pass a regular file or `-` for standard input. Prefix filenames starting with
a dash with `./`. Use `inspect` for a JSON array of records, `request` for one
request object and `offer` for one offer object. Fixture wrappers are test
metadata. The execution modes check shape independently. They do not negotiate
capabilities, resolve authority, dispatch work or infer permission.

The [example](examples/partial.json) contains a relationship whose subject
appears later. Its object names decision revision 2, but only revision 1 is
present. The subject resolves, the object remains unknown and the evidence
itself is explicitly unavailable. See the [text](tests/golden/partial.txt)
and [JSON](tests/golden/partial.json) results. This partial export exits 0.

`--json` writes one object with a boolean `valid` and a `results` array to
stdout. Each result has a `code` and a JSON Pointer `path` (empty for the
document root). Text output prefixes pointers with `$`. Match by path and code.
Schema failures include the failed `rule` and report the first violation per
item. A syntax error can include `line` and `column`. Document decoding errors
stop inspection. Input text, opaque source references and raw errors stay out
of the report. Validated identifiers and revisions are visible.

| Exit | Meaning | Result codes |
| --- | --- | --- |
| 0 | Valid input, including partial exports | `record`, `request`, `offer`, `resolved_reference`, `unknown_reference`, `available_evidence`, `unavailable_evidence`, `redacted_evidence` |
| 1 | A schema or version failed | `invalid_record`, `invalid_request`, `invalid_offer`, `invalid_reference`, `unsupported_version` |
| 1 | Conflicting history | `revision_conflict`, `identity_kind_conflict`, `conflicting_reference` |
| 1 | Rejected document | `expected_array`, `invalid_json`, `duplicate_key`, `invalid_number`, `too_deep`, `too_many_items`, `input_too_large` |
| 2 | Usage, file, built-in schema or output failure | `usage`, `input_error`, `schema_error`, `output_too_large`. A failed stdout write may leave no complete report. |

A mixed batch exits 1 if any item fails. Identical replays retain their input
positions. Only schema-valid records participate in resolution. Conflicting
revisions never resolve, regardless of order. An identity with multiple kinds
is conflicted across revisions. Request references remain unknown because the
request carries no record batch. Availability reports the supplied claim only.

## Limits and trust

- One UTF-8 JSON document up to 1 MiB, 12 nested containers, 256 elements per
  array and 256 keys per object. Reject duplicate decoded keys. V0 only uses
  integers. Decode exact signed 64-bit integers before applying schema bounds,
  so `1`, `1.0` and `1e0` compare equally without rounding fractions.
- Emit at most 512 KiB, including the final newline. The CLI reads through EOF
  or the byte limit. The caller controls the input path, standard streams
  and timeouts. Do not redirect stdout over an input file.
- File mode requires macOS with `O_NOFOLLOW_ANY` or Linux with `openat2`
  and `RESOLVE_NO_SYMLINKS`. The kernel rejects symlinks anywhere in the
  path. Inspect the opened descriptor as a regular file before reading it.
  This does not confine paths to a repository or provide a snapshot against
  concurrent in-place writes. Use a stable copy for reproducible results.
- The executable only reads the selected input and writes its report to
  stdout. Schema file and HTTP resolution are disabled. No external lookup,
  repository execution, migration, repair or write-back is supported.
  FMT-04 owns migration dry runs.

## Verification

```sh
cargo fmt --manifest-path "$manifest" -- --check
cargo clippy --manifest-path "$manifest" --locked --all-targets -- -D warnings
cargo test --manifest-path "$manifest" --locked --offline
```

[CLI tests](tests/cli.rs) run with a cleared environment. They exercise the
FMT-01 fixture batches and FMT-02 envelopes, compare exact file bytes on
success and failure, and check both output formats against the example.
