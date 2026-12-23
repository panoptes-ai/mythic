# RUN-02: Isolate parallel execution workspaces and integrate changes deliberately

## Outcome

Independent local tasks can change the product concurrently without overwriting each other.

## Context

Execution speed must not require shared mutable files or automatic integration of unverified work.

Epic: [RUN](../epics/RUN/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change. This feature contributes by delivering: independent local tasks can change the product concurrently without overwriting each other.

## Scope

- Create isolated workspaces with declared base revisions
- Track candidate changes and integration authority
- Protect dirty user work and clean up only owned resources

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Two tasks modify separate isolated workspaces and retain independent results
- [ ] **AC-02:** Authorized integration records the exact candidate and target revisions

### Edge cases / unhappy paths

- [ ] **AC-03:** Concurrent changes to a shared target surface conflict without overwriting work
- [ ] **AC-04:** Dirty working trees, disk exhaustion, and failed workspace creation preserve user files

### Cross-cutting requirements

- [ ] **AC-05:** Candidate changes retain base/target revision identity and their associated decision records through integration.
- [ ] **AC-06:** Cleanup only removes resources owned by the task; user-modified files are preserved or explicitly reconciled.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of RUN-01, GIT-03.

**Outputs:** Independent local tasks can change the product concurrently without overwriting each other.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/RUN/README.md
- docs/alpha/features/RUN-02.md
- CONTRIBUTING.md
- src/README.md
- crates/mythic-runtime/README.md
- crates/mythic-runtime/src/lib.rs
- crates/mythic-store/README.md
- crates/mythic-merge/README.md
- crates/mythic-merge/src/lib.rs
- crates/mythic-merge/tests/reconciliation.rs

### Readiness review

RUN-01 supplies task identity and simulated status. GIT-03 can reconcile metadata in a separate checkout. Only the trusted host can authorize workspace allocation, source publication or cleanup. Use a managed local target that cannot overwrite a user's checkout.

### Owned deliverables

- Create `crates/mythic-workspace/Cargo.toml` with a local `[workspace]`, Rust 1.100.1 and root-equivalent lints. Include a Cargo-generated lockfile and a local `/target/` ignore rule.
- Implement allocation, candidate review, integration and cleanup in `src/lib.rs` and internal modules. Keep synthetic inputs in `fixtures/`, integration cases in `tests/isolation.rs` and limits, recovery and AC evidence in `README.md` within that crate.

### Startup steps

- Claim RUN-02 on current main containing this handoff. Record HEAD and check for drift from planning revision `a5636d76cdc6dc7ab47edd82cfd282138637516f`. Run the prerequisite checks before implementation.
- Bind each private workspace to the host’s `Binding.task`, operation revision and exact base commit. Keep ownership outside task control. Materialize independent files without sharing writable Git state. Treat paths, configuration, hooks, filters, links and task output as untrusted. Bound file counts, bytes, time and subprocess output. Run blocking work away from the UI.
- Pin base, candidate and current target commits and their validated stores. Verify ancestry and retain recoverable histories. Use `Plan::new` and `Proposal::publish` against a separate base checkout for metadata. Stop on unresolved conflicts. Review source changes independently, including additions and deletions. Never infer source compatibility from a clean metadata union.
- Bind host authorization to the task, exact inputs, proposed result and destination. Recheck after waits and hold authority through publication. Atomically advance only the expected target, recording the inputs, actor, result and decision references with the change. Refuse stale or dirty inputs. Preserve candidates and reread on uncertain outcomes before any retry.
- Require current ownership, confirmed quiescence and exclusive access before cleanup. Check pinned resource identities and contents, including ignored and untracked files. Preserve unexpected changes and report remaining resources when safety is uncertain. A cancel request, disconnect or simulated terminal event cannot establish process exit.

### Behavior examples

- Two tasks edit separate files from the same base. Both candidates survive. After one publishes, the other must review the new target before integrating. Replay of a confirmed publication adds no second result.
- Both tasks edit the same stock rule. Surface the conflict and retain both branches even if the decision records merge cleanly. A divergent decision at the same revision also blocks an otherwise clean source change.
- Fail allocation midway, exhaust space during publication or replace a task directory before cleanup. Leave user files, the index, unrelated workspaces and retained histories intact. Report any incomplete work.

### Verification commands and procedures

- Run `git rev-parse HEAD:crates/mythic-runtime HEAD:crates/mythic-store HEAD:crates/mythic-merge`. Match the prerequisite trees below and store tree `bda9a8df9cd4fce21618d5df6b5d8f97a4e4cb0a`. Stop on drift. Run `cargo test --manifest-path crates/mythic-runtime/Cargo.toml --locked --test lifecycle` and `cargo test --manifest-path crates/mythic-merge/Cargo.toml --locked --test reconciliation`. Expect 16 and 18 passes.
- After creating the crate, run `cargo fmt --manifest-path crates/mythic-workspace/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-workspace/Cargo.toml --locked --all-features --all-targets -- -D warnings` and `cargo test --manifest-path crates/mythic-workspace/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux. Record both environments.
- Run `cargo test --manifest-path crates/mythic-workspace/Cargo.toml --locked --test isolation` in the implementation. Use disposable local Git repositories with isolated configuration, disabled hooks and fixed executable and arguments. Race two publishers at a barrier. Verify one advance, exact history and decision endpoints in a fresh clone. Inject denial, revocation, stale ownership, link swaps, disk errors and interrupted cleanup. Compare user bytes, index and refs before and after refusals.

### Prerequisite artifacts

- RUN-01 received [user acceptance](conductor://workspace?id=adc9ca7c-4c5b-47e5-9ed9-fbb3e0810e86&session=17061625-9f64-448e-bbcb-a32b47f5b88b) at `14fa21a03c3e8b63793ca62dc8012cf02909d3b2` for the [headless simulation](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e7cfd9d27480bf2dbeea93e0ea8f0b6946b61823). See `crates/mythic-runtime/src/lib.rs` and run `cargo test --manifest-path crates/mythic-runtime/Cargo.toml --locked --test lifecycle` for the fake adapter and all 13 v0 traces. Bind each workspace to `Binding.task` and the operation revision. `Runtime::dispatch` rejects a second job for that revision. Recheck current authority at `Command::Observe`. A cancellation request alone cannot release a workspace. Disconnect leaves the outcome unknown and `Recover` only reconnects the same in-memory exchange.
- GIT-03 received [user acceptance](conductor://workspace?id=78affd79-a792-4074-b0e7-21005761dd92&session=2342997d-9232-4ad1-86bf-abf5fad4c863) at `86a58280f60a00a40906f7a67d8b80247fb340e6` for the [reconciliation library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/be0bdf5de3c82360ea2048b0374aa51a2c749b68). See the [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/5c27277efe77472ec06159c3e45df2083abd443d) and [recovery rules](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/dda23a0db8383a2e63106c5cf2a8e738857b65cb). Use `Plan::new` with the common base, left and right snapshots. Pin the three live stores and a separate base checkout for `Proposal::publish`. Refuse conflicts without a fresh choice, current authority and retained inputs. Preserve the worktrees and reread on `Stale`, `Pending` or `Uncertain`. A metadata union establishes no source compatibility. Run `cargo test --manifest-path crates/mythic-merge/Cargo.toml --locked --test reconciliation` for the [18 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/3db65eaf382756b11f184c94d4d7f9b4573f81ef) with the [branch fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/419e53daa7bd9d7caf5243ba7a00a518f3bbfdad).

### Decision authority

Choose the internal API and local isolation mechanism within the trusted host boundary. Use synthetic writers and host-controlled repositories only. No changes to user repositories, automatic conflict resolution, new record format, sandbox claims, agent execution, process termination, restart recovery, provider access or UI.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give RUN-03 ownership and cleanup rules, ACT-01 base and candidate identities with conflict examples, and RUN-05 publication receipts and uncertain recovery cases. Include accepted revisions, commands and remaining blockers for each. Reserve `handoffs` before editing shared metadata. Keep successors blocked for separate review.

Direct successors: RUN-03, ACT-01, RUN-05

## Verification

- Run conflicting/disjoint task fixtures and inspect workspace and metadata history
- Inject failures during allocation, integration, and cleanup
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Remote sandboxes or assuming textual merges prove semantic consistency.

## Linked dependencies

- [RUN-01](RUN-01.md) — must satisfy its relevant contract before this feature is Ready.
- [GIT-03](GIT-03.md) — must satisfy its relevant contract before this feature is Ready.
