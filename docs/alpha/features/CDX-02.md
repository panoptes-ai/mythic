# CDX-02: Implement the Codex local adapter and conformance evidence

## Outcome

Codex can execute a Mythic contract locally and return attributable changes and evidence.

## Context

Provider adapters should preserve common semantics while exposing provider-specific limitations.

Epic: [CDX](../epics/CDX/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change. This feature contributes by delivering: codex can execute a Mythic contract locally and return attributable changes and evidence.

## Scope

- Implement launch, events, cancellation, authentication errors, and capability reporting
- Attach workspace changes and evidence to task IDs
- Document installation/version checks

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A real Codex task produces a candidate change and completion evidence through the common runtime
- [ ] **AC-02:** Cancellation and concurrent tasks follow RUN policies

### Edge cases / unhappy paths

- [ ] **AC-03:** Malformed events and provider exit do not fabricate completion
- [ ] **AC-04:** Unsupported resume or approval semantics are surfaced before relying on them
- [ ] **AC-05:** A requested context or revocation guarantee unsupported by this harness mode prevents silent launch in that mode

### Cross-cutting requirements

- [ ] **AC-06:** Normalized events preserve original provider attribution and contract identity while redacting sensitive payloads.
- [ ] **AC-07:** Codex permission and context behavior must satisfy the negotiated mode; unsupported guarantees cannot be hidden by a common interface.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of CDX-01, RUN-03, RUN-04, SEC-04, SEC-05, SEC-06, RUN-05, RUN-06.

**Outputs:** Codex can execute a Mythic contract locally and return attributable changes and evidence.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/CDX/README.md
- docs/alpha/features/CDX-02.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- CDX-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-04: pending accepted artifact, interface, and revision; issue closure is insufficient.
- SEC-04: pending accepted artifact, interface, and revision; issue closure is insufficient.
- SEC-05: pending accepted artifact, interface, and revision; issue closure is insufficient.
- SEC-06: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-05: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-06: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-01, REL-02, ACT-04

## Verification

- Pass shared adapter conformance tests and a real authenticated smoke run
- Inject disconnects, expiry, and malformed stream fixtures
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Codex-specific product knowledge storage or bypassing user authority.

## Linked dependencies

- [CDX-01](CDX-01.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-03](RUN-03.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-04](RUN-04.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-04](SEC-04.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-05](SEC-05.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-06](SEC-06.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-05](RUN-05.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-06](RUN-06.md) — must satisfy its relevant contract before this feature is Ready.
