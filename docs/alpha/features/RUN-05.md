# RUN-05: Reconcile durable task state after restart

## Outcome

Restart distinguishes live, finished, interrupted, and unknown tasks without attaching to unrelated processes.

## Context

Restart reconciliation is not the same deliverable as cancellation or scheduling limits.

Epic: [RUN](../epics/RUN/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change.

## Scope

- Persist restart identity and checkpoints
- Reconcile provider/process evidence on boot using negotiated resume capability
- Expose recoverable versus unknown work without rerunning side effects

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A known live task is reattached only when process and provider identity evidence match
- [ ] **AC-02:** An unsupported resume mode is reported without silently restarting the task
- [ ] **AC-03:** Finished and interrupted tasks preserve exact candidate revisions and operation history

### Edge cases / unhappy paths

- [ ] **AC-04:** PID reuse cannot attach to or terminate an unrelated process
- [ ] **AC-05:** Corrupt checkpoints and partial writes do not fabricate completion
- [ ] **AC-06:** Restart retries cannot duplicate a command whose side effects are uncertain

### Cross-cutting requirements

- [ ] **AC-07:** Reconciliation uses current authority and does not execute commands from untrusted stored records
- [ ] **AC-08:** Unrelated tasks and user worktrees remain untouched by recovery

## Delivery boundary

**Inputs:** Accepted, versioned outputs of RUN-02, SEC-03.

**Outputs:** Restart distinguishes live, finished, interrupted, and unknown tasks without attaching to unrelated processes.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/RUN/README.md
- docs/alpha/features/RUN-05.md
- CONTRIBUTING.md
- src/README.md
- crates/mythic-workspace/README.md
- crates/mythic-workspace/src/lib.rs
- crates/mythic-workspace/tests/isolation.rs
- crates/mythic-runtime/README.md
- crates/mythic-enforcement/README.md
- docs/spec/mythic-execution/v0/README.md
- crates/mythic-audit/README.md
- crates/mythic-audit/src/lib.rs
- crates/mythic-audit/tests/history.rs

### Readiness review

RUN-02 retains candidate history but its replay protection is scoped to one owner. SEC-03 verifies a checkpointed prefix. Recovery must establish current process and provider identity independently. RUN-03 owns cancellation.

### Owned deliverables

- Create `crates/mythic-recovery/Cargo.toml` with a local `[workspace]`, Rust 1.100.1 and root-equivalent lints. Include a Cargo-generated lockfile and a local `/target/` ignore rule.
- Implement durable checkpoints and restart reconciliation in `src/lib.rs` and internal modules. Keep synthetic inputs in `fixtures/`, integration cases in `tests/restart.rs` and limits, recovery and AC evidence in `README.md` within that crate.

### Startup steps

- Claim RUN-05 on current main containing this handoff. Record HEAD and check for drift from planning revision `b35e14dfebc7ccb09a68eaf29688b8a50481437d`. Run the prerequisite checks before implementation.
- Use the authenticated host's RUN-02 `Job` with its complete `binding` and exact `operation` revision. Distinguish each launch of the same job. A PID, path, branch or stored claim alone cannot identify a live process. Keep process evidence internal to this crate. Neither runtime ticket requires the other's proposed API.
- On a blocking worker, persist bounded, versioned recovery data in a private host-controlled location outside the checkout. Pin filesystem handles, reject aliases and unsafe links, serialize competing writers and detect stale or torn updates. Keep secrets, executable instructions and raw transcripts out of storage and errors.
- Record pending effects before dispatch and separate confirmed outcomes from unknowns. Retain the whole SEC-03 checkpoint independently and in order. Reopen `History` and use `verify` against the trusted anchor. Preserve unanchored frames. Never infer success from an audit entry alone.
- Reconcile RUN-02 `Receipt` and `Inputs` with independently supplied target history, both parents and retained task ref. Keep exact base, candidate, operation and result revisions. On uncertain publication inspect evidence read-only. Never republish, rerun or clean up from persisted data.
- Recheck current authority, ownership and negotiated resume support after waits and at reattachment. Require fresh matching process and provider session evidence for the same launch. Distinguish live, finished, interrupted, unsupported resume and unknown. Record a gap rather than silently creating a replacement task.

### Behavior examples

- Restart the host while a synthetic provider remains alive. Only the matching, authorized session can reattach. Reused PID, different session, lost ownership or unsupported resume results in no attachment or new launch.
- Interrupt after a counted effect but before retaining its checkpoint. Two restarts keep the outcome unknown and the effect count at one.
- A completed publication retains its exact candidate and operation history. A loose object without matching ref evidence cannot prove publication. Leave an unrelated dirty worktree untouched.

### Verification commands and procedures

- Run `git rev-parse HEAD:crates/mythic-workspace HEAD:crates/mythic-audit`. Match both accepted trees below and stop on drift. Run `cargo test --manifest-path crates/mythic-workspace/Cargo.toml --locked --all-features`. Expect two unit and 24 integration cases to pass with local Git. Run `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history`. Expect 15 passes.
- After creating the crate, run `cargo fmt --manifest-path crates/mythic-recovery/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-recovery/Cargo.toml --locked --all-features --all-targets -- -D warnings`, `cargo build --manifest-path crates/mythic-recovery/Cargo.toml --locked --all-features` and `cargo test --manifest-path crates/mythic-recovery/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux. Record both environments.
- Run `cargo test --manifest-path crates/mythic-recovery/Cargo.toml --locked --test restart` in the implementation. Use disposable managed repositories, a synthetic provider and bounded test-only Rust subprocesses. Interrupt the host and provider independently at barriers around checkpoint writes and retention. Reopen in a fresh process. Compare observed liveness, refs, effect counts and unrelated files. Test corruption, replay, partial writes, link swaps, stale identity, contested recovery, denial and unsupported resume. Reap every test process.

### Prerequisite artifacts

- RUN-02 received [user acceptance](conductor://workspace?id=ccb28adb-3729-4d7f-a39a-c3a6ce4314d7&session=3f1e9eea-43bb-4222-ac30-a616d4137f9b) at `5fa18694fa7473d1e6e09fcadf5a44e64f16ffdb` for the [managed workspace library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/0cc2e9a61a40546f69245337814e61fb37163f40). See the [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/6b78b0d5e73eab022d6196bf6ab06b6de14dec62) and [host and recovery rules](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/3e830a9a6e7ea7e72bd23798beb86dc3b7473b41). Compare `Receipt` to the managed target commit, both parents and retained task ref. Replay is scoped to one live owner. On `Uncertain` preserve workspaces, inspect refs and recheck authority. A loose object proves neither publication nor a live task. Run `cargo test --manifest-path crates/mythic-workspace/Cargo.toml --locked --all-features` for [24 integration cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/65ba97eb5f4113c738369cbcd2d72011bc6004d9) and [two fault tests](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/fbe71f234e1139c9a3c6ccd09664f858712c6fa3).
- SEC-03 received [user acceptance](conductor://workspace?id=1da0763b-2c1a-4cfd-ad8d-7858570c62d3&session=c1f58391-9038-4fe9-aff8-5cd6d933ab85) at `c907b0342bf339be795a84b562c1ddc4b07f1041`. In [`crates/mythic-audit`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/87cbc334d6ee5f73d9ae72a7e03067d6abf30af0), `Writer::append` returns a checkpoint the host must retain independently. `History::verify` covers only the anchored prefix, `recover` trims only a torn tail and `export` returns up to 256 covered entries. A complete unanchored frame blocks writes. See `src/lib.rs` and run `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history` for provenance, integrity and recovery cases. Reopen and verify against the latest retained checkpoint. Never replay an effect from the log. Preserve a complete unanchored frame for reconciliation and keep the outcome unknown. Test restarts before and after checkpoint retention.

### Decision authority

Choose a private checkpoint representation, persistence protocol and test harness within accepted contracts. Bound helper lifetimes, environment and output. No real provider access, arbitrary dispatch, automatic replay, production signalling, publication, cleanup, new portable schema or UI. Leave predecessors unchanged.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give CDX-02 and CLD-02 the session matching, resume and denial cases. Give REL-02 restart barriers, corruption fixtures and independent effect counts. Include accepted revisions, commands and remaining blockers for each. Reserve `handoffs` before editing shared metadata. Keep successors blocked for separate review.

Direct successors: CDX-02, CLD-02, REL-02

## Verification

- Kill the app/provider before and after checkpoints and compare recovered state with actual effects
- Test PID reuse, corrupted checkpoints, unsupported resume, and repeated restarts
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Cancellation escalation, resource scheduling, and unconditional provider session resume.

## Linked dependencies

- [RUN-02](RUN-02.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-03](SEC-03.md) — must satisfy its relevant contract before this feature is Ready.
