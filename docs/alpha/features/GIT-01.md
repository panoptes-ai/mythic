# GIT-01: Persist portable records in the repository with stable Git references

## Outcome

A committed repository carries its Mythic decisions and evidence links into another checkout.

## Context

The .mythic directory is the selected storage candidate to formalize; caches and credentials must not pollute shared history.

Epic: [GIT](../epics/GIT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: a committed repository carries its Mythic decisions and evidence links into another checkout.

## Scope

- Define and implement tracked .mythic layout and ignored local state
- Reference source revisions without self-referential commit hashes
- Persist atomically with documented provenance and retention rules

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A fresh clone reconstructs the same logical records and source references
- [ ] **AC-02:** A decision and associated implementation can be recorded without embedding the containing commit hash into itself

### Edge cases / unhappy paths

- [ ] **AC-03:** Read-only repos and interrupted writes leave existing records intact
- [ ] **AC-04:** Missing external evidence is marked unavailable with its retained identity, not silently recreated

### Cross-cutting requirements

- [ ] **AC-05:** Tracked state excludes provider credentials, volatile caches, and unbounded raw outputs; the documented layout makes exclusions testable.
- [ ] **AC-06:** Exact source references use content identities or external revision mappings that avoid containing-commit self-reference.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-03, FMT-04.

**Outputs:** A committed repository carries its Mythic decisions and evidence links into another checkout.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/GIT/README.md
- docs/alpha/features/GIT-01.md
- CONTRIBUTING.md
- src/README.md
- docs/spec/mythic-format/v0/README.md
- docs/spec/mythic-format/v0/schema/record.json
- fixtures/mythic-format/v0/valid/rebase.json
- tools/mythic-inspect/README.md
- tools/mythic-inspect/src/input.rs
- tools/mythic-inspect/src/inspect.rs
- tools/mythic-inspect/examples/partial.json
- tools/mythic-migrate/README.md
- tools/mythic-migrate/src/storage.rs
- tools/mythic-migrate/tests/migration.rs

### Owned deliverables

- Own only `crates/mythic-store/`. Use Rust 1.100.1, a local `[workspace]`, root-equivalent package and lint settings, a Cargo-generated lockfile and a local `/target/` ignore rule.
- Implement headless read, publish and export operations in `src/lib.rs`. Put synthetic inputs under `fixtures/` and local clone and fault tests in `tests/persistence.rs`. Document the proposed layout, trust assumptions, bounds, retention, recovery and AC evidence in `README.md`.

### Startup steps

- Claim GIT-01 on current main containing this handoff. Record HEAD. Compare `git rev-parse HEAD:tools/mythic-inspect HEAD:tools/mythic-migrate` with both accepted trees below and stop on drift. Planning baseline is `6960ea2c8e619cd5e9cba75a119f65fc6539b304`.
- Separate tracked `.mythic/` v0 records from ignored local state. Publish only the exact records approved for sharing by the trusted caller. Screen text and opaque references before publication. Keep credentials, raw output, caches, migration bundles and staging out of tracked data and diagnostics. Schema validity and repository contents grant no authority.
- Bind a decision and change to exact source bytes with the v0 SHA-256 `content_id` before committing. Preserve UUIDs, revisions, provenance and relationship endpoints across checkout. Treat references as inert. Report unavailable external bytes separately from the immutable evidence claim. Never fetch, execute or substitute another revision.
- Bound reads, decoding, record counts and exports. Apply FMT-03 validation and conflict semantics to the full history being published. Reject duplicate keys, unsupported versions and divergent replays without rewriting input. FMT-04 provides a fixture exercise only.
- Confine operations to a caller-selected trusted root. Refuse traversal, link substitution and unsafe file types. Stage privately on the destination filesystem, recheck authority and expected state before atomic publication and preserve prior revisions. Fail closed on stale writers or unsupported guarantees. Distinguish incomplete staging from a committed write whose acknowledgement was lost.

### Behavior examples

- Commit synthetic source and its linked records together. Clone locally without caches. Recompute the source digest and compare exported identities, revisions and links. In the inspector partial example the missing decision revision 2 stays unknown even though revision 1 exists.
- Remove the external payload for an available evidence claim. Expect an unavailable lookup with the original identity intact. Retry after interruption and race divergent writes for one identity and revision. Expect no partial record, duplicate history or silent replacement.

### Verification commands and procedures

- Run `cargo test --manifest-path tools/mythic-inspect/Cargo.toml --locked --test cli` and `cargo test --manifest-path tools/mythic-migrate/Cargo.toml --locked --all-features`. Expect both suites to pass. Run `cargo run --manifest-path tools/mythic-migrate/Cargo.toml --locked -- transitions` and expect zero production transitions.
- After creating the crate, run `cargo fmt --manifest-path crates/mythic-store/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-store/Cargo.toml --locked --all-features --all-targets -- -D warnings` and `cargo test --manifest-path crates/mythic-store/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux and record both environments.
- Once implemented, run `cargo test --manifest-path crates/mythic-store/Cargo.toml --locked --test persistence`. In disposable repositories only, check the tracked file list and staged bytes for synthetic secret and cache markers. Inject read-only failures, link swaps, competing writes and interruptions before and after publication. Verify original records survive and unrelated files stay untouched.
- From the trusted build checkout, pipe the clean clone’s exported record array to `cargo run --manifest-path tools/mythic-inspect/Cargo.toml --locked -- inspect --json -`. Expect exit 0 and compare each reference by path and code, including `unknown_reference` for the partial case.

### Prerequisite artifacts

- FMT-03 v0 [inspector tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac01f396b49bdfafcef9322b73d6587ddfc6addd) at `58d49635ac308aafb9dc6efcd4abd8de5f824adc` received [user acceptance](conductor://workspace?id=bf26eecc-35fb-44f8-8606-0bdec04e8067&session=fb542b50-e0ce-42cf-9f18-04389ae9f05d) on 2026-12-12. Use `mythic-inspect inspect --json -` for a record array or `request` and `offer` for one envelope each. See the [CLI codes](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b9515cb0567bc75860cbaf8ee7ca13c63b090ed4) and [JSON and text goldens](https://api.github.com/repos/panoptes-ai/mythic/git/trees/24f08b1bcd58cf2b2838b3beca6f8305a552a2eb). Exit 0 includes partial exports, 1 rejects input and 2 signals a usage or operational failure. Inspect the exported array from a clean checkout. Treat `unknown_reference` as unresolved even when another revision exists.
- FMT-04 received [user acceptance](conductor://workspace?id=f1f36150-22d8-433a-a216-f428c027dc35&session=9080aecf-1ff8-4965-976c-b9c4ad6d7d29) at `acd5488b2c5127495c5a77e055d8e7e47d677cda` for the [fixture migration tool](https://api.github.com/repos/panoptes-ai/mythic/git/trees/82c1c65ad6538504ded373d7c444746dde07207f). `mythic-migrate transitions` lists zero production transitions. Only `--fixture` converts [fixture-a](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/473493fbef55e64efd465a8c12e2f8b52eaa7002) to v0. Save the `dry-run` plan digest separately. Apply binds the original bytes, schema and output. Verify the published bundle against that digest before restoring to a fresh name. See the [commands and recovery steps](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/246c5f95786046d95ed05ffb31420db7d4c9eb5c). Run `cargo test --manifest-path tools/mythic-migrate/Cargo.toml --locked --all-features` for the no-overwrite and interruption checks. Keep the bundle outside tracked storage. This exercise leaves the Git layout and retention rules open.

### Decision authority

Choose the internal API and propose a bounded layout, ignore rules and retention policy for review. No changes to v0, production migrations, automatic staging or commits in user repositories, provider access or UI. Leave change detection to GIT-02 and merge resolution to GIT-03.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give GIT-02 and GIT-03 the accepted layout, source identities, revision and conflict rules. Give CFG-01 and CFG-03 the tracked/local boundary, initialization and recovery steps, export limits and missing evidence behavior. Include immutable fixture and test revisions for all four.

Direct successors: GIT-02, GIT-03, CFG-01, CFG-03

## Verification

- Clone a fixture into a clean directory and validate it using FMT-03
- Inject write failures and inspect Git diff for secrets, caches, and partial records
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

A replacement VCS or committing all runtime traces and binary artifacts.

## Linked dependencies

- [FMT-03](FMT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [FMT-04](FMT-04.md) — must satisfy its relevant contract before this feature is Ready.
