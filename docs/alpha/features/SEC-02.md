# SEC-02: Enforce local process and filesystem execution boundaries

## Outcome

Local operations obey effective authority through verified platform enforcement, independent of credential storage.

## Context

Users bring subscriptions, but integrations must not copy credentials into repository metadata or prompts.

Epic: [SEC](../epics/SEC/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: local task launch obeys effective policy and provider credentials stay outside shared records.

## Scope

- Implement the supported macOS/Linux launch, filesystem, subprocess, and network restrictions defined by SEC-01
- Return structured allowed/denied/unsupported enforcement results to the runtime; credential lifecycle is owned by SEC-04

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Allowed commands run and denied operations fail before side effects under the selected enforced mode
- [ ] **AC-02:** The runtime receives an enforcement descriptor identifying the platform mechanism, policy version, and known limitations

### Edge cases / unhappy paths

- [ ] **AC-03:** Path traversal, symlink changes, and spawned subprocesses cannot bypass the declared supported restrictions
- [ ] **AC-04:** Unsupported enforcement fails closed for the requested restriction until the user explicitly changes policy; no silent advisory fallback

### Cross-cutting requirements

- [ ] **AC-05:** Denial evidence records the effective policy and operation identity without exposing sensitive command contents.
- [ ] **AC-06:** Tests establish actual OS effects and sandbox boundaries; Git worktree separation is not accepted as proof of process isolation.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of SEC-01, DSK-01.

**Outputs:** Local operations obey effective authority through verified platform enforcement, independent of credential storage.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-02.md
- CONTRIBUTING.md
- src/README.md
- docs/spec/mythic-authority/v0/README.md
- docs/spec/mythic-authority/v0/policy.json
- fixtures/mythic-authority/v0/cases.json
- docs/spec/mythic-execution/v0/README.md
- fixtures/mythic-execution/v0/traces.json
- crates/mythic-core/src/lib.rs
- docs/development/desktop.md

### Owned deliverables

- Own only `crates/mythic-enforcement/`. Create a Rust 1.100.1 library with a local `[workspace]`, the root package and lint settings declared locally, a Cargo-generated lockfile, `/target/` in its own `.gitignore` and a README with AC evidence. Leave the application workspace and other crates unchanged.
- Expose headless launch and effect checks in `src/lib.rs`, with platform implementations in `src/`. Return the operation revision, effective policy revision, outcome, mechanism, class and limitations. Keep the helper, native tests and synthetic resources in the crate.

### Startup steps

- Claim SEC-02 from current main containing this packet (planning baseline ebf562f6d0fdac66d0ca03a2b0211f1b025cae69). Record HEAD and compare the pinned inputs below before editing. The SEC-01 trees include the acceptance annotations. Treat the examples as data only.
- Trace the v0 precedence table from a trusted host decision to a bound target. Keep the existing `native` case unproven. Demonstrate a separate, explicitly configured test profile with a fixed inert helper and a disposable directory.
- Bind the executable, arguments, environment, working directory, resources and descendants. Check all required domains including prohibited effects. Recheck identity and authority immediately before each effect. Block if the platform cannot enforce the full scope.

### Behavior examples

- `traversal` and `symlink` return `denied` with `unsafe-target`. `child-process` returns `outside-grant`. An unverified native profile returns `unsupported` with `insufficient-enforcement`. All release an empty scope.
- With explicit test authority and verified controls, the permitted helper produces one expected marker. Replace the target at a barrier before use or withdraw project permission while queued. The original approval must cause no write or launch.

### Verification commands and procedures

- From the repository root run `cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --` and expect 13 passing traces. These exercise only the simulated contract.
- Once the crate exists, run `cargo fmt --manifest-path crates/mythic-enforcement/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-enforcement/Cargo.toml --locked --all-features --all-targets -- -D warnings`, `cargo test --manifest-path crates/mythic-enforcement/Cargo.toml --locked --all-features`. Expect exit 0 for each.
- On disposable macOS and Linux hosts run the new `tests/native.rs` with the documented test profile. Independently check the permitted result, unchanged out-of-scope files, zero traffic to the local test listener in offline mode, child restrictions, bounded output and confirmed process-tree cleanup. Repeat without a required control and expect no launch.
- Record OS build, mechanism configuration, actual effects and sanitized denial evidence for each profile. Require a real allowed case and real denials on each supported OS. Simulation, skipped cases and an unsupported-only result cannot establish enforcement.

### Prerequisite artifacts

- SEC-01 v0 received [user acceptance](conductor://workspace?id=1a3f4eec-544e-4b8d-b6a5-7f86c757a40f&session=75ef229c-7e59-47c3-a940-6fd91068467f) at `66f93e53d9ba428ec6c6cdd971c312f0b4fa7017`. Use the [policy and decision table](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac24d8375613c1368113a26830fad6fe147a6402) and [denial fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/c106b67d437ac15f8d49003ab5e358060a8d4bf9). Native enforcement remains unproven on macOS and Linux. Verify confinement and actual effects for traversal, symlink and child-process cases before reporting enforcement.
- DSK-01: The workspace user accepted the [desktop foundation](https://github.com/panoptes-ai/mythic/tree/2c982d1fb24cd19c525e8161d18a0365dde8a85d) at `2c982d1fb24cd19c525e8161d18a0365dde8a85d` on 2026-12-12. [Rust 1.100.1 and GPUI 0.3.0](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/Cargo.toml) were tested on macOS Metal and software-rendered Linux X11 and Wayland. Physical Linux GPU verification remains with REL-04. The [desktop entry point](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/crates/mythic-desktop/src/main.rs) launches the GPUI host. The [core](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/crates/mythic-core/src/lib.rs) runs `cargo test -p mythic-core --locked` without a display. Neither provides process isolation. SEC-01 still owns the enforcement policy.

### Decision authority

Choose platform mechanisms within SEC-01 and document their limits. No weakening the v0 policy, modifying host settings, provider access, credential handling, runtime wiring or mid-run revocation implementation. Keep unsupported modes closed.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give RUN-01 and SEC-05 the accepted launch interface, decision and effect boundaries, tested platform matrix, failure fixtures and remaining gaps.

Direct successors: RUN-01, SEC-05

## Verification

- Run filesystem, command, network, and subprocess adversarial fixtures on each supported OS enforcement mode
- Verify operation results and actual side effects, including unsupported modes and filesystem races
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Credential lifecycle (SEC-04), mid-run revocation (SEC-05), and multi-tenant remote sandboxing.

## Linked dependencies

- [SEC-01](SEC-01.md) — must satisfy its relevant contract before this feature is Ready.
- [DSK-01](DSK-01.md) — must satisfy its relevant contract before this feature is Ready.
