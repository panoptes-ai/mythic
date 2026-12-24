# SEC-05: Revoke and re-evaluate authority during execution

## Outcome

Permission changes take effect for running work with an explicit account of actions already in flight.

## Context

Launch-only checks leave a gap when users narrow authority while agents continue operating.

Epic: [SEC](../epics/SEC/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. Permission changes take effect for running work with an explicit account of actions already in flight.

## Scope

- Version effective policy and recheck privileged operations at execution boundaries
- Define revocation behavior for active commands, subprocesses, and integration
- Expose stop acknowledgment, pending actions, and enforcement limitations

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Revocation blocks newly requested operations outside the updated authority
- [ ] **AC-02:** A running operation is stopped where enforceable or explicitly reported as not yet stopped with available containment actions
- [ ] **AC-03:** A change produced under earlier authority cannot integrate after integration authority is revoked

### Edge cases / unhappy paths

- [ ] **AC-04:** Revocation racing with an action records the ordering and actual side effects without claiming retroactive prevention
- [ ] **AC-05:** A disconnected or uncooperative harness cannot be marked contained without evidence
- [ ] **AC-06:** Tasks with separate valid authority continue unaffected

### Cross-cutting requirements

- [ ] **AC-07:** Permission changes and denial decisions are linked to the applicable policy version in audit history
- [ ] **AC-08:** Authority cannot be restored by agent instructions, stale retries, or imported project records

## Delivery boundary

**Inputs:** Accepted, versioned outputs of SEC-02, SEC-03, RUN-03.

**Outputs:** Permission changes take effect for running work with an explicit account of actions already in flight.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-05.md
- CONTRIBUTING.md
- src/README.md
- docs/spec/mythic-authority/v0/README.md
- crates/mythic-enforcement/README.md
- crates/mythic-enforcement/src/marker.rs
- crates/mythic-audit/README.md
- crates/mythic-audit/src/entry.rs
- crates/mythic-cancellation/README.md
- crates/mythic-cancellation/src/lib.rs
- crates/mythic-workspace/README.md
- crates/mythic-workspace/src/lib.rs

### Readiness review

The fixed marker, two-process test tree and managed Git target provide independent effect boundaries. The [RUN-02 publication contract](https://github.com/panoptes-ai/mythic/blob/8fa93e1e87475938add1785a41c342ea8f7e96a0/crates/mythic-workspace/README.md#publication-and-recovery) comes through RUN-03. SEC-03 records v0 decisions. The host must preserve the changing policy revision and distinguish attempted containment from verified exit.

### Owned deliverables

- Create `crates/mythic-revocation/Cargo.toml` as an isolated Rust 1.100.1 workspace with root-equivalent lints, a Cargo-generated lockfile and a local `/target/` ignore rule.
- Implement policy changes, effect checks and ordered evidence in `src/lib.rs` and internal modules. Keep synthetic cases in `tests/revocation.rs` and document enforcement limits, recovery and evidence for AC-01 through AC-08 in the crate README.

### Startup steps

- Claim SEC-05 from current main containing this handoff. Record HEAD and compare the prerequisite trees with planning revision `8fa93e1e87475938add1785a41c342ea8f7e96a0`. Stop on unexplained drift.
- Bind the authenticated host's policy to the complete RUN-02 `Job`, exact authority and, for live control, RUN-03 `Launch`. Advance the effective revision on every change, even restoration of identical settings. Reject stale owners, ambiguous inputs and revision reuse. Only fresh host adoption can restore authority.
- Serialize each final check and effect admission with revocation on a blocking worker. Recheck after waits and before retries. Record which action won the race and observe its outcome separately. Treat the fixed RUN-03 pair as one launch. There is no independent leaf admission callback. Deny any mode requiring a guarantee the host cannot enforce.
- Use SEC-02 for marker checks. Require separate current host permission at each RUN-03 callback and each RUN-02 `Project::integrate` callback, including both `Effect::Publish` checks against the reviewed inputs and result. A withdrawal alone never authorizes escalation or removal.
- Record changes, denials, admissions and observations in order. Link each SEC-03 entry by `record` to its effective policy revision. Keep host actions outside the v0 vocabulary in bounded host evidence linked to the corresponding operation and checkpoint. Never mislabel a signal or Git publication as a v0 permission. Retain checkpoints independently before proceeding. On evidence failure keep revocation in force, block further privileged effects and report the gap.
- Expose pending actions, available containment steps and prior effects. Require RUN-03 `Evidence::verified` for a stopped tree. On lost custody, preserve uncertainty and observe passively. Keep unrelated grants independent.

### Behavior examples

- Revoke task A at revision 8 after its revision 7 marker launch. Deny commit with an empty scope, preserve launch evidence and let separately authorized B continue. A replay, imported grant or model instruction cannot restore revision 7.
- Withdraw escalation during grace after a stop request. Preserve delivery, send no signal and report a surviving leaf as unconfirmed even after parent acknowledgment. With independent stop permission verify the entire tree.
- Revoke integration after private staging but before the final publish check. The target stays unchanged and the candidate remains recoverable. Revocation after a confirmed update preserves its receipt.

### Verification commands and procedures

- Run `git rev-parse HEAD:crates/mythic-enforcement HEAD:crates/mythic-audit HEAD:crates/mythic-cancellation HEAD:crates/mythic-workspace`. Expect `babab263092b629698d6b62c324c5129129e9b00`, `87cbc334d6ee5f73d9ae72a7e03067d6abf30af0`, `25c11b679ce082bc0a9ad7922ce1124191eae2b5` and `0cc2e9a61a40546f69245337814e61fb37163f40`. Relative to the accepted inputs, only test setup changed for descriptor inheritance in SEC-02 and concurrent macOS launches in RUN-03.
- Run `cargo test --manifest-path crates/mythic-enforcement/Cargo.toml --locked --features marker-test --test native`, `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history`, `cargo test --manifest-path crates/mythic-cancellation/Cargo.toml --locked --test termination` and `cargo test --manifest-path crates/mythic-workspace/Cargo.toml --locked --test isolation`. Expect 12, 15, 12 and 24 passing cases.
- After creating the crate, run `cargo fmt --manifest-path crates/mythic-revocation/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-revocation/Cargo.toml --locked --all-features --all-targets -- -D warnings`, `cargo build --manifest-path crates/mythic-revocation/Cargo.toml --locked --all-features` and `cargo test --manifest-path crates/mythic-revocation/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux.
- Run `cargo test --manifest-path crates/mythic-revocation/Cargo.toml --locked --all-features --test revocation` on both hosts with private disposable directories, local Git, reviewed Cargo helpers, independent teardown and a functioning orphan reaper. Use deterministic barriers before dispatch, around spawn, during execution and at publication. Check both race orders against actual marker bytes, tree liveness, target refs and anchored history. Include disconnect, stale retries, identity substitution, retention failure and a separately authorized survivor. Report simulations and unsupported modes separately.

### Prerequisite artifacts

- SEC-02 [accepted by the workspace user](conductor://workspace?id=41ff7093-6d23-4e26-b453-a0acd88abbac&session=a84a559e-3584-4c70-8649-f288808fb86b) at `851027493512a979948b7f101f41d6f32f3a1f84` for the fixed offline marker only. The [crate, AC evidence and failure fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/36f0993e92eb5af8c78f615afe738dd5122ee730) cover Debian 13 arm64 in a disposable container and macOS 27.2.1 arm64 with an explicit exception for local disposable directories. General native commands remain blocked. Use `src/marker.rs` and `tests/native.rs` for `MarkerTest::launch` and `commit` checks. Serialize admission against policy changes and check again after waiting. Revocation fences the marker. Stop acknowledgment for arbitrary commands remains outside the accepted fixture scope.
- SEC-03 received [user acceptance](conductor://workspace?id=1da0763b-2c1a-4cfd-ad8d-7858570c62d3&session=c1f58391-9038-4fe9-aff8-5cd6d933ab85) at `c907b0342bf339be795a84b562c1ddc4b07f1041`. In [`crates/mythic-audit`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/87cbc334d6ee5f73d9ae72a7e03067d6abf30af0), `Writer::append` returns a checkpoint the host must retain independently. `History::verify` covers only the anchored prefix, `recover` trims only a torn tail and `export` returns up to 256 covered entries. A complete unanchored frame blocks writes. See `src/lib.rs` and run `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history` for provenance, integrity and recovery cases. Append each effect recheck separately. A revocation keeps the requested authority, no resolved revision and an empty scope. Preserve prior observations and unknown outcomes. The host must still link SEC-02’s changing `policy_revision` to each event. `Entry::policy_version` identifies only the v0 contract.
- RUN-03 received [user acceptance](conductor://workspace?id=e5e6f90a-e91e-42fd-bc06-e1660349882f&session=20f4a2f2-a6e0-40e3-9961-2b83a1dbf424) at `9f74fa9efd5c97396b48b9f978376ad94902806e` for the [trusted two-process fixture](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e13a283c73d8a2bb4db2954a571bd4ba0ff9707b) only. See the [host API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/286dc96f967eac6af8932358141342d15b16d64f) and [limits and recovery](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/db60abb4be61cd44fe33db7aa8948546410646ae). Match the exact `Launch` and recheck current authority at admission and each busy retry, `Action::Request`, `Action::Escalate` after grace and both `Action::Remove` callbacks. Revocation blocks the next effect. Preserve past delivery, observe passively and report unknown termination on lost custody. Run `cargo test --manifest-path crates/mythic-cancellation/Cargo.toml --locked --test termination` for [12 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/93a9d5532c8874df534d6d84b709d2c8a5ee82c0) on macOS and Linux. The current test host serializes macOS fixture startup to prevent descriptor inheritance between concurrent tests.

### Decision authority

Choose internal types, bounded storage and synchronization within the existing host callbacks. Keep fixture permissions local to the trusted test host. No new v0 permissions, general command execution, provider access, restart, UI, compensation or changes to predecessor crates.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Reserve `handoffs` before editing shared metadata. Give CDX-02 and CLD-02 the accepted recheck boundaries and limits requiring independent harness proof. Give REL-02 the race, containment and audit fixtures. Include immutable revisions, commands and remaining blockers for each.

Direct successors: CDX-02, CLD-02, REL-02

## Verification

- Inject revocation before dispatch, during commands, during subprocess spawn, and immediately before integration
- Check audit ordering and compare documented containment behavior with observed OS/provider behavior
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Reversing already-completed external effects or claiming instantaneous universal containment.

## Linked dependencies

- [SEC-02](SEC-02.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-03](SEC-03.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-03](RUN-03.md) — must satisfy its relevant contract before this feature is Ready.
