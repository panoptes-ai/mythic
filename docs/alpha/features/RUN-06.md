# RUN-06: Schedule parallel tasks within user-configured resource budgets

## Outcome

The scheduler enforces explicit concurrency and local resource policies without tying execution to UI activity.

## Context

Budget scheduling was bundled with lifecycle recovery; a separate owner makes throughput and admission behavior testable.

Epic: [RUN](../epics/RUN/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change.

## Scope

- Define admission/queue behavior consuming effective policy
- Implement concurrency budgets and supported local resource controls
- Expose unsupported hard limits distinctly from advisory measurements

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Tasks are admitted up to the configured concurrency limit and queued work advances when capacity releases
- [ ] **AC-02:** Budget changes apply with documented semantics to queued and running tasks
- [ ] **AC-03:** Quiet or held views do not pause otherwise admissible work

### Edge cases / unhappy paths

- [ ] **AC-04:** Cancellation and failed launch release capacity exactly once
- [ ] **AC-05:** An unenforceable requested hard resource limit cannot silently become an enforced guarantee
- [ ] **AC-06:** Starvation and queue overflow produce the documented bounded behavior

### Cross-cutting requirements

- [ ] **AC-07:** Effective budget provenance is inspectable and does not increase execution permissions
- [ ] **AC-08:** Scheduling metrics distinguish local waiting from provider/network latency

## Delivery boundary

**Inputs:** Accepted, versioned outputs of RUN-01, SEC-01.

**Outputs:** The scheduler enforces explicit concurrency and local resource policies without tying execution to UI activity.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/RUN/README.md
- docs/alpha/features/RUN-06.md
- CONTRIBUTING.md
- src/README.md
- crates/mythic-runtime/README.md
- crates/mythic-runtime/src/lib.rs
- crates/mythic-runtime/tests/lifecycle.rs
- docs/spec/mythic-authority/v0/README.md
- docs/spec/mythic-authority/v0/policy.json
- fixtures/mythic-authority/v0/cases.json
- fixtures/mythic-execution/v0/traces.json

### Owned deliverables

- Own only `crates/mythic-scheduler/`. Use Rust 1.100.1 with a local `[workspace]`, root-equivalent package and lint settings, a Cargo-generated lockfile and `/target/` in the local `.gitignore`. Record AC evidence in the crate README.
- Implement a headless Rust library in `src/lib.rs` around RUN-01’s in-process simulation. Put deterministic scheduling and bounded soak tests in `tests/scheduling.rs`.

### Startup steps

- Claim RUN-06 on current main containing this handoff. Record HEAD and verify the pinned prerequisites against planning baseline `8481a3a16d94efa9dca498a9941f1221bc9c72b6` before editing.
- Accept effective budgets from the trusted host with source, revision, concurrency and bounded queue capacity. Serialize admission, capacity changes and release. Use FIFO among eligible tasks. Reject overflow explicitly and preserve existing work. A lower limit blocks new admissions until capacity returns. Raising it drains eligible work without waiting for a view update.
- Bind each queued request to its owner, operation revision, task, policy revision and immutable envelopes. Deduplicate retries across jobs. Recheck current ownership and policy after waits, at `Runtime::dispatch` and before `Runtime::send` with `Command::Observe`. Fence stale requests. Neither a slot nor a quiet view confers authority.
- Release a reservation once on confirmed termination or definite failure to start. Inspect `Status::phase` and delivery evidence. A cancellation request, disconnect or lost checkpoint cannot prove capacity is free. Preserve uncertainty and stop admission on audit failure. Respect RUN-01 replay and history limits.
- Expose queue depth, oldest wait, admission order, effective limits and reasons using safe identifiers and a monotonic test clock. Keep provider and network latency unknown when unmeasured. Enforce local concurrency and queue bounds. Reject unsupported mandatory OS limits before dispatch.

### Behavior examples

- With two slots and one queue entry, A and B start, C waits and D gets overflow. Lower to one. Completing A leaves C waiting. Requesting cancellation of B still holds its slot. Confirmation admits C once, even on replay.
- At a queue barrier replay `revoked` and `project-changed-while-queued`. Expect zero starts for that job. A mandatory unsupported memory cap also produces zero starts. Repeating with a held view must give the same admission order.

### Verification commands and procedures

- Run `cargo test --manifest-path crates/mythic-runtime/Cargo.toml --locked --test lifecycle` and `cargo test --manifest-path crates/mythic-enforcement/Cargo.toml --locked --test authority`. Expect the fake lifecycle and authority cases to pass.
- After creating the package, run `cargo fmt --manifest-path crates/mythic-scheduler/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-scheduler/Cargo.toml --locked --all-features --all-targets -- -D warnings` and `cargo test --manifest-path crates/mythic-scheduler/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux and record both environments.
- Run `cargo test --manifest-path crates/mythic-scheduler/Cargo.toml --locked --test scheduling` once implemented. Race duplicate dispatch, cancellation, failed launch and budget changes at barriers. Soak repeated arrivals past queue capacity with fixed seeds. Report bounds, peak memory, waits and counts. Verify no starvation under continuing capacity release, duplicate starts, lost work or double release.

### Prerequisite artifacts

- RUN-01 received [user acceptance](conductor://workspace?id=adc9ca7c-4c5b-47e5-9ed9-fbb3e0810e86&session=17061625-9f64-448e-bbcb-a32b47f5b88b) at `14fa21a03c3e8b63793ca62dc8012cf02909d3b2` for the [headless simulation](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e7cfd9d27480bf2dbeea93e0ea8f0b6946b61823). See `crates/mythic-runtime/src/lib.rs` and run `cargo test --manifest-path crates/mythic-runtime/Cargo.toml --locked --test lifecycle` for the fake adapter and all 13 v0 traces. Deduplicate by operation revision across jobs. Supply current policy to `Runtime::dispatch` and refresh it at `Command::Observe` after waits. `Cancel` fences effects while `ConfirmCancellation` confirms termination in the simulation. Neither disconnect nor a lost audit checkpoint confirms release. The 256 task and 4,096 event limits protect replay state and do not set scheduler budgets.
- SEC-01 v0 received [user acceptance](conductor://workspace?id=1a3f4eec-544e-4b8d-b6a5-7f86c757a40f&session=75ef229c-7e59-47c3-a940-6fd91068467f) at `66f93e53d9ba428ec6c6cdd971c312f0b4fa7017`. Use the [policy and decision table](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac24d8375613c1368113a26830fad6fe147a6402) and [denial fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/c106b67d437ac15f8d49003ab5e358060a8d4bf9). Native enforcement remains unproven on macOS and Linux. Recheck ownership and authority after queue waits and before effects. Both `revoked` and `project-changed-while-queued` must prevent execution.

### Decision authority

Choose internal types, counters, safe queue bounds and test workload. Keep budget inputs separate from persisted settings. No provider, process, OS enforcement, UI, restart recovery or changes to RUN-01 and SEC-01. No product performance targets are accepted here.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give RUN-04, CDX-02, CLD-02, CFG-02 and REL-01 the accepted admission, cancellation and capacity rules, budget provenance, metric definitions, soak results and unsupported controls.

Direct successors: RUN-04, CDX-02, CLD-02, CFG-02, REL-01

## Verification

- Use a deterministic fake runtime to test admission, fairness policy, cancellation races, and limit changes
- Run a bounded soak to verify queue/memory behavior and no duplicate starts
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Restart recovery, provider billing limits, or promising OS limits unsupported on the tested platform.

## Linked dependencies

- [RUN-01](RUN-01.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-01](SEC-01.md) — must satisfy its relevant contract before this feature is Ready.
