# CDX-01: Validate supported Codex authentication and capability mapping

## Outcome

The Codex adapter has an implementable, documented access path and truthful capability profile.

## Context

Bring-your-own subscription requires supported harness access, not assumptions about account tokens.

Epic: [CDX](../epics/CDX/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change. This feature contributes by delivering: the Codex adapter has an implementable, documented access path and truthful capability profile.

## Scope

- Inspect official Codex integration/auth interfaces and versions
- Define event, tool, cancellation, resume, permission, and evidence mapping
- Record a redacted compatibility fixture and constraints

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A user-owned Codex login can start a documented local integration test
- [ ] **AC-02:** Each required contract capability has a supported mapping or explicit gap

### Edge cases / unhappy paths

- [ ] **AC-03:** Expired login and unsupported harness versions are distinguishable
- [ ] **AC-04:** No workflow extracts private provider credentials to bypass supported access

### Cross-cutting requirements

- [ ] **AC-05:** Compatibility evidence names the exact harness version and supported authentication mode, with no real token in fixtures.
- [ ] **AC-06:** Document unsupported capabilities before adapter implementation, including revocation and context visibility limits.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-02.

**Outputs:** The Codex adapter has an implementable, documented access path and truthful capability profile.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** discovery

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/CDX/README.md
- docs/alpha/features/CDX-01.md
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


Direct successors: CDX-02

## Verification

- Run a minimal real task through the documented integration
- Review fixtures and logs for credentials and undocumented dependencies
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Promising all Codex versions or implementing the full adapter.

## Linked dependencies

- [FMT-02](FMT-02.md) — must satisfy its relevant contract before this feature is Ready.
