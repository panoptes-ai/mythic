# FMT-03: Validate and inspect portable records outside the app

## Outcome

A standalone command validates and explains record bundles and reference failures without requiring the desktop.

## Context

Portability requires more than files that only Mythic can interpret.

Epic: [FMT](../epics/FMT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: records can be checked and inspected outside the desktop app using a documented command.

## Scope

- Implement standalone validation/inspection CLI against accepted schemas
- Provide structured diagnostics and readable output for identities, relationships, versions, and availability
- Publish command examples and golden fixtures

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A clean environment validates and explains a valid bundle without provider authentication
- [ ] **AC-02:** Structured diagnostics distinguish invalid records, unsupported versions, and unavailable evidence

### Edge cases / unhappy paths

- [ ] **AC-03:** Corrupt or dangling records produce precise non-destructive diagnostics
- [ ] **AC-04:** Unknown schema versions remain intact and cannot be rewritten by an inspection command

### Cross-cutting requirements

- [ ] **AC-05:** Validation and dry-run migration operate without launching agents or executing repository instructions.
- [ ] **AC-06:** Inspection distinguishes invalid references, unsupported schema versions, and unavailable external evidence with machine-readable results.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-01, FMT-02.

**Outputs:** A standalone command validates and explains record bundles and reference failures without requiring the desktop.

**Ownership:** Own non-mutating validation and inspection. FMT-04 owns migration and recovery.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/FMT/README.md
- docs/alpha/features/FMT-03.md
- CONTRIBUTING.md
- src/README.md

### Implementation

- tools/mythic-inspect/ only. Isolated Cargo workspace with Cargo.toml, generated Cargo.lock, src/, README.md, examples/ and tests/ with text and JSON goldens.
- Start from current main containing this reviewed packet (planning baseline 53377a385b8fa622803e6dcb0ba529299fe9c5a8). Verify accepted artifacts, record the starting commit and claim FMT-03 before implementation.
- Validate one JSON array per record batch against the v0 record schema and identity/revision rules. Validate individual requests and offers in separate modes against docs/spec/mythic-execution/v0/schema/{request,offer}.json. Use the fixture checkers as test references only.
- Open regular files securely without following symlinks or racing path checks. Bound bytes, nesting, batch size and output. Reject duplicate keys before decoding. Preserve original bytes on every path.

### Prerequisite artifacts

- FMT-01 v0 schema accepted by the user on 2026-12-08 in the implementing Conductor session (conductor://workspace?id=6e3f79eb-7593-4570-83f7-07e966a84884&session=ed9895ed-f4b8-42ef-ac92-64136f58af9d), following review of candidate 1999443d6451ddac6d1572f7e970c0a2a0d58710. Immutable schema Git blob: [e55816fe85c8ff0fb8ef4279c77dae732c7ba18a](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/e55816fe85c8ff0fb8ef4279c77dae732c7ba18a). The final PR retains these exact schema bytes; acceptance is not inferred from merge or issue closure.

Accepted companion artifacts (semantics include the approval-status annotation): [semantics blob](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/025584c1ee767a886bc4077ff60c9af4a06bd4fa), [fixture tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/dc7c4be7c1613ce38e86f949d20dda64ea6426b0), and [checker tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/3546bd2c1a9868f9b7f32c8c914f8ef9b2df50fc). Git tree/blob references pin content independently of the final squash commit.

- FMT-02 v0 accepted by the workspace user at `ad2821465d94cd31c8dca3b56280ba43f8b312d6` ([acceptance](conductor://workspace?id=a23428b7-5f34-4858-bf35-9425b4b7f58e&session=9a2aafe0-89d8-4139-b7ea-199308e76c54)). Consume the [request and offer schemas, semantics and decisions](https://api.github.com/repos/panoptes-ai/mythic/git/trees/5a240e5913c8bc65954e5299c78d915856d4fd52), [conformance traces](https://api.github.com/repos/panoptes-ai/mythic/git/trees/f9eba708bb690642b80ecd6f3748227485521883) and [Rust checker](https://api.github.com/repos/panoptes-ai/mythic/git/trees/fc185373914f5205ca7df1aeae437bb448fc8d54). Validate request and offer schemas and preserve incompatible input bytes.

Entry points: docs/spec/mythic-format/v0/schema/record.json; docs/spec/mythic-format/v0/README.md; fixtures/mythic-format/v0/{valid,invalid}/; tools/format-fixtures/src/main.rs. Run cargo run --manifest-path tools/format-fixtures/Cargo.toml --locked -- (22 declared outcomes) and cargo test --manifest-path tools/format-fixtures/Cargo.toml --locked (2 regression tests). Full AC evidence is in the format README and the PR verification record.

### Decision authority

The workspace user approved the CLI input convention and scope on 2026-12-12. Internal Rust design and diagnostic wording are delegated. Document and test machine codes and exit statuses. No Git layout decisions, repair, authority decisions, provider access or repository execution. AC-05 covers validation and inspection here. FMT-04 owns migration dry runs and their outstanding evidence.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Give each direct successor the accepted CLI revision, input modes, diagnostic codes, exit statuses, golden fixtures and remaining blockers. Keep migration verification explicit for FMT-04.

Direct successors: GIT-01, SEC-03, MAP-01, MAP-04, MAP-05, FMT-04

## Verification

Future commands after implementation, from the repository root with jq, cached dependencies and no provider credentials.

```sh
manifest=tools/mythic-inspect/Cargo.toml
cargo fmt --manifest-path "$manifest" -- --check
cargo clippy --manifest-path "$manifest" --locked --all-targets -- -D warnings
cargo test --manifest-path "$manifest" --locked
cargo build --manifest-path "$manifest" --locked --offline
for fixture in valid/all-kinds valid/unavailable invalid/future-version invalid/revision-conflict
do
  jq '.records' "fixtures/mythic-format/v0/$fixture.json" |
    cargo run --offline --locked --manifest-path "$manifest" -- inspect --json -
  echo "exit $?"
done
```

All build checks must pass. Expect identities and relationships (0), unavailable evidence (0), unsupported version (1) and revision conflict (1), respectively.

- Report absent exact revisions in partial exports as unknown, malformed references as invalid and unavailable evidence separately. Never fetch references.
- Accept equivalent numeric replays. Report conflicting revisions in either order. Test truncated data, duplicate keys, excessive depth and size, symlinks and incompatible versions on original files with byte comparisons before and after inspection.
- Test valid and invalid requests and offers independently. Verify offline with inert instruction strings and no subprocess, network or write effects.

## Out of scope

Migration implementation (FMT-04), desktop presentation, or automatic repair of contradictory records.

## Linked dependencies

- [FMT-01](FMT-01.md) — must satisfy its relevant contract before this feature is Ready.
- [FMT-02](FMT-02.md) — must satisfy its relevant contract before this feature is Ready.
