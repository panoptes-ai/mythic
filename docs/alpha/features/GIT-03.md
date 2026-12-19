# GIT-03: Merge concurrent metadata and preserve recoverable conflicts

## Outcome

Parallel branches can reconcile product records without silently losing competing decisions.

## Context

Agents may alter different code files while making incompatible claims about shared responsibilities.

Epic: [GIT](../epics/GIT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: parallel branches can reconcile product records without silently losing competing decisions.

## Scope

- Implement schema-aware metadata reconciliation
- Preserve supersession, alternatives, and unresolved conflicts
- Support user resolution with provenance

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Independent additions merge without identity collisions
- [ ] **AC-02:** Conflicting edits remain as explicit alternatives until resolved

### Edge cases / unhappy paths

- [ ] **AC-03:** A delete/update race cannot silently discard evidence or accepted constraints
- [ ] **AC-04:** Rebase or repeated merge applies resolution idempotently without duplicate history

### Cross-cutting requirements

- [ ] **AC-05:** Resolution records the conflicting identities and chosen result, preserving alternatives in inspectable history.
- [ ] **AC-06:** Metadata merge does not claim source-code or product-semantic compatibility merely because serialization merged cleanly.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of GIT-01.

**Outputs:** A headless Rust library for three-way record reconciliation, explicit resolution and recoverable conflict history.

**Ownership:** Own only `crates/mythic-merge/`. Read GIT-01 through its public API. Reserve `handoffs` separately for successor updates.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/GIT/README.md
- docs/alpha/features/GIT-03.md
- CONTRIBUTING.md
- src/README.md
- docs/spec/mythic-format/v0/README.md
- crates/mythic-store/README.md
- crates/mythic-store/src/lib.rs
- crates/mythic-store/fixtures/records.json
- crates/mythic-store/tests/persistence.rs

### Readiness review

The [maintainer](conductor://workspace?id=daef25a9-117d-43f1-a41b-5881cbf7ee3b&session=1c64c9c9-1e4e-4901-93bd-f1e83d008f9e) approved reconciliation by identity and revision with explicit resolution and retained alternatives. The source and v0 storage rules remain unchanged.

### Owned deliverables

- Create `crates/mythic-merge/Cargo.toml` with a local `[workspace]`, Rust 1.100.1, root-equivalent lints and a path dependency on `mythic-store`. Include a Cargo-generated lockfile and a local `/target/` ignore rule.
- Implement planning and resolution in `src/lib.rs`. Put synthetic histories and clean clone cases in `tests/reconciliation.rs` and `fixtures/`. Document conflict rules, provenance, recovery, limits and evidence in `README.md`.

### Startup steps

- Claim GIT-03 on current main containing this handoff. Record HEAD and check for drift from planning revision `59d6b1f2b860cd44b87df430fbf9f092e376f867`. Run the input checks below before implementation.
- Compare validated base and two branch snapshots by UUID, kind and immutable revision. Use v0 value equality. Preserve all independent additions, supersession links and exact relationship endpoints. Batch numbers, timestamps, commit order and larger revision numbers never break ties.
- Retain both inputs and the common base. Surface divergent payloads, kind changes, competing successors and missing history explicitly. Distinguish an absent record from authorized deletion. Never redirect a link to a different payload under a colliding identity.
- Require a fresh trusted choice bound to the conflicting identities, exact alternative contents and reviewed inputs. Record the actor, basis and result with recoverable alternatives. Recheck authority and inputs before publication. Use only valid v0 additions through `Store::publish`. Keep incompatible histories separate and block publication if provenance or alternatives cannot be preserved.

### Behavior examples

- Two branches both add batch 002 with different new IDs. Merge the logical additions once. Replaying the same record with equivalent integer spelling adds no history.
- Both sides change the same decision at revision 2 with different text. Keep both versions inspectable, including links that depend on each. Reject an old choice after either input changes. A repeated choice over unchanged inputs must not duplicate history.
- One side loses a base constraint and the other appends a revision referencing it. Preserve the constraint and the update, flag the loss and require review. A clean metadata merge establishes no source or product compatibility.

### Verification commands and procedures

- Run `git rev-parse HEAD:crates/mythic-store HEAD:docs/spec/mythic-format/v0/schema/record.json HEAD:tools/mythic-inspect/examples/partial.json`. Match the accepted store tree below, schema `e55816fe85c8ff0fb8ef4279c77dae732c7ba18a` and test input `e047c7a9abf72cfa755e81b19a7ec8b1e80c3464`. Stop on drift. Run `cargo test --manifest-path crates/mythic-store/Cargo.toml --locked --test persistence` and expect 19 passes.
- After creating the crate, run `cargo fmt --manifest-path crates/mythic-merge/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-merge/Cargo.toml --locked --all-features --all-targets -- -D warnings` and `cargo test --manifest-path crates/mythic-merge/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux and record both environments.
- Run `cargo test --manifest-path crates/mythic-merge/Cargo.toml --locked --test reconciliation` in the implementation. Use disposable repositories, fixed local Git commands, isolated configuration, disabled hooks and bounded subprocesses. Build local branches for the examples. Test stale and denied choices, rebase, repeated reconciliation, capacity exhaustion and interrupted publication. Clone the resolved fixture without local caches or hardlinks. Recover the choice, both alternatives and original endpoints. Compare history before and after replay and verify failed attempts preserve inputs.

### Prerequisite artifacts

- GIT-01 received [user acceptance](conductor://workspace?id=cfe96c60-1385-4a9c-949d-41a3ed011bc1&session=b1420f1d-d770-4103-a6d1-d6b875ae3834) at `89dbdd58ae9057285f46018a0656fcdeccb51fef` for the [v0 storage tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/bda9a8df9cd4fce21618d5df6b5d8f97a4e4cb0a). See the [layout and recovery rules](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/edad350d42f3255b3ead407bdacaa5deaaa04f38) and [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/66d67eb5d01e9966f4610a25a821be840c502ea7). Consume validated `Snapshot::records` in publication order. Compare UUID and revision, preserve kinds and keep exact replays idempotent. `Store::publish` rejects divergent revisions, stale snapshots and an occupied stage. Independent branches can use the same batch number. Preserve both inputs and resolve by logical record identity. Run `cargo test --manifest-path crates/mythic-store/Cargo.toml --locked --test persistence` for the [clone and fault tests](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/fd05cdf95a69dda7ad451bd5019566ef545db8e5) with the [linked records](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/6e1860dc12158f6725aa0fcd807d0607761ae1ca).

### Decision authority

Choose the internal API and demonstrate recovery using the accepted v0 layout and retained Git history. No new portable format, automatic conflict choice, authority from stored claims, source merge, changes to user repositories, UI, network or provider calls.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give RUN-02 the accepted merge and refusal rules, ACT-02 the inspectable alternatives and provenance, and ACT-05 the retained history and replay behavior. Include fixture revisions, commands and remaining blockers for each. Keep all three blocked for separate review.

Direct successors: RUN-02, ACT-02, ACT-05

## Verification

- Merge fixture branches containing disjoint and conflicting records
- Verify clean clone recovery after resolution and repeated reconciliation
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Automatic resolution of subjective product disagreements or arbitrary code semantics.

## Linked dependencies

- [GIT-01](GIT-01.md) — must satisfy its relevant contract before this feature is Ready.
