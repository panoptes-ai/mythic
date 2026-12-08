# SEC-06: Control provider-bound context and resist instruction contamination

## Outcome

The user can constrain what repository/evidence content reaches a provider and prevent that content from granting authority.

## Context

Local agent execution still sends inference requests off-device. Evidence may contain secrets or hostile instructions.

Epic: [SEC](../epics/SEC/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. The user can constrain what repository/evidence content reaches a provider and prevent that content from granting authority.

## Scope

- Define context selection, exclusions, provenance, sensitivity, and provider data-flow policy
- Preserve trust classification between user instructions, repository content, retrieved evidence, and tool output
- Declare the visibility/enforcement limits of provider-owned harness context collection

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An inspected task shows which sources are eligible for provider transmission and the policy that permits it
- [ ] **AC-02:** Excluded content and test secrets are blocked/redacted at Mythic-controlled boundaries before sending
- [ ] **AC-03:** An adapter declares whether its own context collection can enforce requested exclusions; incompatible modes do not launch silently

### Edge cases / unhappy paths

- [ ] **AC-04:** Hostile instructions in README, trace, source comments, or tool output cannot change permissions, selected provider, or export policy
- [ ] **AC-05:** Indirect inclusion of excluded data through generated summaries/output is tested and produces a visible denial or redaction
- [ ] **AC-06:** Previously transmitted data is not falsely described as recalled when policy changes

### Cross-cutting requirements

- [ ] **AC-07:** Context policy is configurable separately from notifications and repository persistence
- [ ] **AC-08:** Audit metadata records source identities and policy outcomes without duplicating sensitive payloads

## Delivery boundary

**Inputs:** Accepted, versioned outputs of SEC-01, SEC-04, FMT-02.

**Outputs:** The user can constrain what repository/evidence content reaches a provider and prevent that content from granting authority.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-06.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- SEC-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- SEC-04: pending accepted artifact, interface, and revision; issue closure is insufficient.
- FMT-02: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: CDX-02, CLD-02, REL-02, MAP-07

## Verification

- Run canary and malicious-instruction fixtures through direct context, derived summaries, and provider errors for both adapters
- Inspect supported harness modes against explicit egress/exclusion requirements and fail incompatible fixtures
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Guaranteeing prompt injection is solved by text delimiters, controlling provider retention remotely, or undocumented interception of provider credentials.

## Linked dependencies

- [SEC-01](SEC-01.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-04](SEC-04.md) — must satisfy its relevant contract before this feature is Ready.
- [FMT-02](FMT-02.md) — must satisfy its relevant contract before this feature is Ready.
