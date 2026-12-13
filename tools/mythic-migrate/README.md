# Preview and restore a fixture migration

[FMT-04](../../docs/alpha/features/FMT-04.md) exercises one synthetic transition
offline. **There are no production migrations.** The tool accepts only an
explicit `--fixture` command. It never upgrades a file in place.

## Try it

Run from the repository root with Rust 1.100.1 and jq. Use a fresh private
directory for output. The commands below leave the original in the checkout.

```sh
cargo build --manifest-path tools/mythic-migrate/Cargo.toml --locked
cargo build --manifest-path tools/mythic-inspect/Cargo.toml --locked
tool="$PWD/tools/mythic-migrate/target/debug/mythic-migrate"
inspect="$PWD/tools/mythic-inspect/target/debug/mythic-inspect"
input="$PWD/tools/mythic-migrate/fixtures/fixture-a.json"
"$tool" transitions
preview=$("$tool" dry-run --fixture "$input")
printf '%s\n' "$preview"
```

Review the two field changes, count and digests. Save the `plan` value
separately from the bundle. For this [six-record fixture](fixtures/fixture-a.json)
the expected value is
`sha256:f2c7ade537f6222ae7103c6de6db5dfcf2d4e5d1ea15e1c23fe7b789c81dd421`.
Continue with the same preview only if it matches your intent.

```sh
plan=$(printf '%s\n' "$preview" | jq -er .plan)
work=$(mktemp -d)
cd "$work" || exit 1
"$tool" apply --fixture "$input" bundle --plan "$plan"
"$tool" verify --fixture bundle --plan "$plan"
"$inspect" inspect --json bundle/records.json
"$tool" restore --fixture bundle restored.json --plan "$plan"
cmp "$input" restored.json
```

The success path ends with a silent `cmp`. Exit 0 means success, 1 means
rejected data or plan, and 2 means usage, path, filesystem or reporting
failure. Only the dry-run success report is JSON. Diagnostics are short codes
on stdout with no record text, file paths or raw system errors. A failed
stdout write can lose the acknowledgement after publication.

## What the plan covers

The input is a nonempty array shaped like [v0](../../docs/spec/mythic-format/v0/README.md)
with exactly two differences per record. `schema_version` must be the string
`"fixture-a"` and `statement` takes the place of `text`. The planner replaces
the version with integer 0 and moves the value to `text`. Both field names
together fail. The embedded record schema and identity checks cover the entire
result before any staging. Mixed versions, unknown fields, kind changes and
divergent revisions fail the whole batch. Exact replays retain their positions.
Missing targets stay unknown. No source, actor, evidence or instruction is
looked up, executed or authorized.

The [inspector](../mythic-inspect/README.md) exposes a CLI only. This tool
uses the same integer conversion and limits with a bounded visitor over
the retained bytes. Inputs and converted records are limited to 1 MiB each,
12 nested containers and 256 entries per container. Reports have a 512 KiB
limit. Reject duplicate decoded keys and nonintegral or out-of-range numbers
before validation. Compact JSON serialization can change whitespace, escaping,
key order and equivalent integer spellings. Unicode and array order survive.

The plan digest is SHA-256 over the exact version 1 `manifest.json` bytes.
The manifest describes the rule for every record and binds the schema,
`original.json` (exact input) and `records.json` (converted batch) by SHA-256.
Apply recomputes it from the bytes it will use, including whitespace.
Verify and restore regenerate the plan from the retained original, require the
separately supplied digest and compare every bundle member byte for byte.
They refuse missing, unexpected or mismatched entries. No untrusted manifest
is parsed for paths or instructions. The digest identifies a plan, proves
neither authorship nor approval and grants no access. Retain this tool revision
with the digest for recovery.

## Publication and interruption

Use a local filesystem with working directory sync and exclusive rename.
Input paths must name a single-link regular file without `..` or symlinks.
Use `./` for an input starting with a dash. Linux requires `openat2` with
`RESOLVE_NO_SYMLINKS`, macOS requires `O_NOFOLLOW_ANY`. Use a stable input
copy. Work proceeds from the bounded bytes read through the opened descriptor.

Bundle and restore names are single components in the current directory,
1–128 ASCII letters, digits, underscores, dots or hyphens, with no leading
dot or hyphen. The caller owns this directory and must exclude untrusted
writers, including through ACLs. Group or other write bits fail. Trust the
caller, standard streams, current directory, OS and other processes with the
same user privileges. Do not redirect output over input or recovery files.

Each publication creates a private `.mythic-stage-NAME` directory and writes
`.pending` inside it. Directories use mode 0700 and files 0600 subject to
umask. Descriptor-relative operations, exclusive creation, read-back, sync
and entry identity checks precede a single no-replace rename. Linux uses
`RENAME_NOREPLACE` and macOS uses `RENAME_EXCL`. There is no overwrite
fallback. The tool syncs both directories and removes only its empty stage.

| Observation after interruption | Action |
| --- | --- |
| Destination absent, possibly a partial stage | Keep the input. Never promote or resume staging. Review a new dry-run and retry under a fresh name. |
| Bundle exists, even with a leftover stage or lost acknowledgement | Run `verify` with the saved digest. Only a successful verification permits recovery. Run `restore` to a fresh filename. |
| Restore target exists after an uncertain result | Compare against the verified original with `cmp`. If uncertain, leave it untouched and restore again under a fresh name. |
| Missing digest, failed verification or ambiguous state | Stop and preserve the files. Obtain an independent trusted copy. Never use a replacement digest from the suspect bundle. |

Stages can contain private data. Inspect leftovers only after all writers
have stopped. The tests exercise process interruption boundaries and competing
publishers. They do not simulate physical power loss or protect against a
malicious same-user process or storage device.

## Verification and handoff

From the repository root run the [quality checks](../../docs/engineering/rust-quality.md)
and these focused commands.

```sh
manifest=tools/mythic-migrate/Cargo.toml
cargo fmt --manifest-path "$manifest" --all --check
cargo clippy --manifest-path "$manifest" --locked --all-features --all-targets -- -D warnings
cargo test --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --test migration
cargo run --manifest-path "$manifest" --locked -- transitions
```

[CLI tests](tests/migration.rs) and [publication tests](src/storage.rs)
exercise the following criteria on macOS 27.2.1 arm64 and Debian 13 arm64
in Docker with Linux 7.0.14-linuxkit. The candidate handoff records the
tested commit and coverage.

| AC | Evidence |
| --- | --- |
| 01 | Preview lists both changes and the count. Input bytes and directory contents stay identical. |
| 02 | The entire converted array equals the accepted all-kinds array, including both relationship references. |
| 03 | Registry and usage checks show zero production transitions and explicit fixture restore. Restore succeeds with the input removed. |
| 04 | Future, mixed, ambiguous, oversized, malformed and changed input cannot publish. |
| 05 | Dropping the stage before and after rename, lost stdout, competing writers, substituted entries and corrupt members exercise recovery and refusal. |
| 06 | Equivalent numeric replays retain order. Conflicting content or kinds fail in both orders. |
| 07 | Inert command text and opaque source references survive without execution or disclosure. Schema retrieval features are disabled. |
| 08 | Partial history retains a missing revision, source digest, attribution and redacted evidence. Restore matches the original at the byte limit. |

GIT-01 can consume the registry and no-overwrite rules without assuming a
Git layout. CFG-01 can surface unsupported versions and recovery requirements.
REL-02 can replay the interruption cases. All three still require separate
handoff review. No production transition, automatic onboarding or release
recovery guarantee follows from this exercise.

Dependencies are checksum-locked crates.io releases. Serde and serde_json
use the raw JSON value interface, jsonschema 0.65.0 disables default resolvers,
rustix provides filesystem and user identity operations, sha2 computes digests
and tempfile is test-only. The license inventory includes MIT or Apache-2.0
options, MIT-0, Zlib and Unicode-3.0 terms. Compiler probes, build scripts
and procedural macros retain build-time trust. RustSec database
`9af89d8dc6de67777f9d58b78106c8add835ea2b` reported no known advisories
for this lockfile.
