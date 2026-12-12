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

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-02.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- SEC-01 v0 received [user acceptance](conductor://workspace?id=1a3f4eec-544e-4b8d-b6a5-7f86c757a40f&session=75ef229c-7e59-47c3-a940-6fd91068467f) at `66f93e53d9ba428ec6c6cdd971c312f0b4fa7017`. Use the [policy and decision table](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac24d8375613c1368113a26830fad6fe147a6402) and [denial fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/c106b67d437ac15f8d49003ab5e358060a8d4bf9). Native enforcement remains unproven on macOS and Linux. Verify confinement and actual effects for traversal, symlink and child-process cases before reporting enforcement.
- DSK-01: The workspace user accepted the [desktop foundation](https://github.com/panoptes-ai/mythic/tree/2c982d1fb24cd19c525e8161d18a0365dde8a85d) at `2c982d1fb24cd19c525e8161d18a0365dde8a85d` on 2026-12-12. [Rust 1.100.1 and GPUI 0.3.0](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/Cargo.toml) were tested on macOS Metal and software-rendered Linux X11 and Wayland. Physical Linux GPU verification remains with REL-04. The [desktop entry point](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/crates/mythic-desktop/src/main.rs) launches the GPUI host. The [core](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/crates/mythic-core/src/lib.rs) runs `cargo test -p mythic-core --locked` without a display. Neither provides process isolation. SEC-01 still owns the enforcement policy.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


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
