# CLD-01: Validate supported Claude authentication and capability mapping

## Outcome

The Claude adapter has a supported access path and explicit feature/permission mapping.

## Context

Claude subscription integration and harness behavior must be verified independently of Codex.

Epic: [CLD](../epics/CLD/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change. This feature contributes by delivering: the Claude adapter has a supported access path and explicit feature/permission mapping.

## Scope

- Inspect official Claude local harness interfaces and permitted authentication paths
- Map events, permissions, cancellation, resume, and evidence
- Record version and access prerequisites

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A user-owned supported Claude authentication path runs a minimal local test
- [ ] **AC-02:** Every required capability is mapped or marked unsupported

### Edge cases / unhappy paths

- [ ] **AC-03:** Unsupported subscription/access combinations are explained without token workarounds
- [ ] **AC-04:** Version mismatch and authentication failure are distinct recoverable states

### Cross-cutting requirements

- [ ] **AC-05:** Compatibility evidence names exact Claude harness and auth modes, independently of Codex assumptions.
- [ ] **AC-06:** Document unsupported capabilities before adapter implementation, including revocation and context visibility limits.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-02.

**Outputs:** The Claude adapter has a supported access path and explicit feature/permission mapping.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** discovery

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/CLD/README.md
- docs/alpha/features/CLD-01.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- FMT-02: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: CLD-02

## Verification

- Run a minimal real Claude task and retain redacted integration evidence
- Review official support assumptions and capability fixtures
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Assuming Codex parity or claiming broad subscription compatibility without verification.

## Linked dependencies

- [FMT-02](FMT-02.md) — must satisfy its relevant contract before this feature is Ready.
