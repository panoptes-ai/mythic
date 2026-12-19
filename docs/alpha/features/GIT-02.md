# GIT-02: Detect external edits and maintain revision-specific evidence

## Outcome

Work performed outside Mythic updates the inspected state without inventing intent.

## Context

Editors and other tools must remain usable while Mythic tracks product evolution.

Epic: [GIT](../epics/GIT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: work performed outside Mythic updates the inspected state without inventing intent.

## Scope

- Watch worktree and Git state including uncommitted snapshots
- Track source identity across renames and revision changes
- Trigger targeted invalidation and reconciliation events

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An external edit is detected and tied to an immutable snapshot identifier
- [ ] **AC-02:** A rename preserves verified identity where supported and marks ambiguity otherwise

### Edge cases / unhappy paths

- [ ] **AC-03:** Rebase, squash, and force-updated refs do not erase independent decision identities
- [ ] **AC-04:** Watcher overflow or missed events triggers rescan and visible freshness uncertainty

### Cross-cutting requirements

- [ ] **AC-05:** Every analysis request identifies the observed snapshot; a late result cannot be relabeled as evidence for current HEAD.
- [ ] **AC-06:** Reconciliation does not stage, commit, reset, or otherwise mutate unrelated user work.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of GIT-01.

**Outputs:** A read-only Rust observer with immutable source snapshots, targeted invalidations and explicit freshness and rename uncertainty.

**Ownership:** Own only `crates/mythic-watch/`. Read GIT-01 through its public API. Reserve `handoffs` separately for successor updates.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/GIT/README.md
- docs/alpha/features/GIT-02.md
- CONTRIBUTING.md
- src/README.md
- docs/spec/mythic-format/v0/README.md
- crates/mythic-store/README.md
- crates/mythic-store/src/lib.rs
- crates/mythic-store/fixtures/records.json
- crates/mythic-store/tests/persistence.rs

### Readiness review

The [maintainer](conductor://workspace?id=daef25a9-117d-43f1-a41b-5881cbf7ee3b&session=1c64c9c9-1e4e-4901-93bd-f1e83d008f9e) approved read-only observation, uncertainty until rescan after event loss and conservative rename handling within the accepted storage contract.

### Owned deliverables

- Create `crates/mythic-watch/Cargo.toml` with a local `[workspace]`, Rust 1.100.1, root-equivalent lints and a path dependency on `mythic-store`. Include a Cargo-generated lockfile and a local `/target/` ignore rule.
- Implement worktree and Git observation in `src/lib.rs`. Put synthetic repositories and fault cases in `tests/observation.rs` and `fixtures/`. Document the snapshot inputs, watcher guarantees, supported filesystems, limits and evidence in `README.md`.

### Startup steps

- Claim GIT-02 on current main containing this handoff. Record HEAD and check for drift from planning revision `59d6b1f2b860cd44b87df430fbf9f092e376f867`. Run the input checks below before implementation.
- Observe only approved local roots and paths on a blocking worker. Bound file sizes, entries, queues and rescans. Reject traversal, links and unsafe file types. Handle replacement during reads and unsupported layouts explicitly. Never execute repository hooks, filters or helpers, or follow record references.
- Keep the observed Git ref and commit, index state, worktree paths and exact byte digests distinct from the store ID. Bind each analysis to the immutable observation and its generation. Report affected paths and revisions. Preserve historical results under their original inputs when newer observations arrive.
- Treat events as hints. Invalidate freshness on loss, overflow, races or incomplete reads. Rescan from trusted inputs and recheck changes during the scan before reporting convergence. Bound retries and keep uncertainty visible until reconciliation succeeds.

### Behavior examples

- Edit `catalog.txt` from `stock > 0` to `stock >= 0` without committing. The source digest changes while HEAD and the storage snapshot stay fixed. Return a delayed result for the old bytes and check it cannot satisfy the new request.
- Move a file with corroborating identity and unchanged bytes. Preserve the verified link and both paths. With two identical candidates and no reliable continuity signal, report ambiguity. A Git similarity score alone cannot establish identity.
- Drop an event during a rescan, then rewrite a local ref. Remain uncertain until a complete stable scan. Keep the original decision UUID and revision even if its source becomes unavailable.

### Verification commands and procedures

- Run `git rev-parse HEAD:crates/mythic-store HEAD:docs/spec/mythic-format/v0/schema/record.json HEAD:tools/mythic-inspect/examples/partial.json`. Match the accepted store tree below, schema `e55816fe85c8ff0fb8ef4279c77dae732c7ba18a` and test input `e047c7a9abf72cfa755e81b19a7ec8b1e80c3464`. Stop on drift. Run `cargo test --manifest-path crates/mythic-store/Cargo.toml --locked --test persistence` and expect 19 passes.
- After creating the crate, run `cargo fmt --manifest-path crates/mythic-watch/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-watch/Cargo.toml --locked --all-features --all-targets -- -D warnings` and `cargo test --manifest-path crates/mythic-watch/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux and record both environments.
- Run `cargo test --manifest-path crates/mythic-watch/Cargo.toml --locked --test observation` in the implementation. Use disposable repositories, fixed local Git commands, isolated configuration, disabled hooks and bounded subprocesses. Exercise real local edits, staged and unstaged differences, rename, rebase, squash and forced local ref movement. Inject overflow, a racing write, link substitution and out-of-order results with deterministic barriers. Compare against an independent scan. Check index bytes, refs and unrelated dirty files before and after each observer operation.

### Prerequisite artifacts

- GIT-01 received [user acceptance](conductor://workspace?id=cfe96c60-1385-4a9c-949d-41a3ed011bc1&session=b1420f1d-d770-4103-a6d1-d6b875ae3834) at `89dbdd58ae9057285f46018a0656fcdeccb51fef` for the [v0 storage tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/bda9a8df9cd4fce21618d5df6b5d8f97a4e4cb0a). See the [layout and recovery rules](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/edad350d42f3255b3ead407bdacaa5deaaa04f38) and [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/66d67eb5d01e9966f4610a25a821be840c502ea7). Use `Store::open` and `Store::read` off the UI thread. `Snapshot::id` chains exact ordered batch bytes. It cannot identify source edits, authenticate a clone or detect a missing tail without a trusted comparison. Keep source snapshots separate and compare exact SHA-256 `content_id` values. Run `cargo test --manifest-path crates/mythic-store/Cargo.toml --locked --test persistence` for the [clone and fault tests](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/fd05cdf95a69dda7ad451bd5019566ef545db8e5) with the [linked records](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/6e1860dc12158f6725aa0fcd807d0607761ae1ca).

### Decision authority

Choose the local watcher and internal snapshot representation. Document how missed events are detected and which renames can be verified. No repository writes by the observer, inferred intent, semantic analysis, storage or schema changes, UI, network or provider calls.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give MAP-01 the accepted snapshot and invalidation API, rename and uncertainty cases, recovery guarantees, fixtures and platform gaps. Keep MAP-01 blocked for separate review.

Direct successors: MAP-01

## Verification

- Use scripted edit/rename/rebase fixtures and compare recorded state to actual content
- Simulate watcher loss and verify rescan convergence
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Reconstructing unrecorded human rationale or guaranteeing observation of every external execution.

## Linked dependencies

- [GIT-01](GIT-01.md) — must satisfy its relevant contract before this feature is Ready.
