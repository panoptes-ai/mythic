# FMT-02: Define the provider-neutral execution contract

## Outcome

Adapters can accept bounded work and describe their capabilities through an open contract.

## Context

Users bring provider access; models and harnesses have different capabilities.

Epic: [FMT](../epics/FMT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: adapters can accept bounded work and describe their capabilities through an open contract.

## Scope

- Specify objectives, constraints, authority, expected results, evidence obligations, lifecycle, and capability negotiation
- Define unsupported/unknown states and protocol compatibility
- Publish adapter conformance fixtures

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A contract expresses both precise instructions and delegated choices
- [ ] **AC-02:** Capabilities are negotiated before dispatch and omissions are visible to the caller

### Edge cases / unhappy paths

- [ ] **AC-03:** An adapter cannot silently widen authority to satisfy a request
- [ ] **AC-04:** An unsupported capability returns a structured reason without pretending success

### Cross-cutting requirements

- [ ] **AC-05:** Capability negotiation cannot silently widen authority or convert an unsupported guarantee into best-effort success.
- [ ] **AC-06:** Conformance fixtures cover provider-disconnect, duplicated events, and unknown completion without depending on one vendor’s event names.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-01.

**Outputs:** Adapters can accept bounded work and describe their capabilities through an open contract.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** discovery

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/FMT/README.md
- docs/alpha/features/FMT-02.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- FMT-01: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: FMT-03, SEC-01, RUN-01, CDX-01, CLD-01, SEC-06

## Verification

- Run contract fixtures through a fake adapter with capabilities toggled
- Verify malformed requests and incompatible versions fail before execution
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Assuming an open spec guarantees equal capability or subscription access for every model.

## Linked dependencies

- [FMT-01](FMT-01.md) — must satisfy its relevant contract before this feature is Ready.
