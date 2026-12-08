# GIT-01: Persist portable records in the repository with stable Git references

## Outcome

A committed repository carries its Mythic decisions and evidence links into another checkout.

## Context

The .mythic directory is the selected storage candidate to formalize; caches and credentials must not pollute shared history.

Epic: [GIT](../epics/GIT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: a committed repository carries its Mythic decisions and evidence links into another checkout.

## Scope

- Define and implement tracked .mythic layout and ignored local state
- Reference source revisions without self-referential commit hashes
- Persist atomically with documented provenance and retention rules

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A fresh clone reconstructs the same logical records and source references
- [ ] **AC-02:** A decision and associated implementation can be recorded without embedding the containing commit hash into itself

### Edge cases / unhappy paths

- [ ] **AC-03:** Read-only repos and interrupted writes leave existing records intact
- [ ] **AC-04:** Missing external evidence is marked unavailable with its retained identity, not silently recreated

### Cross-cutting requirements

- [ ] **AC-05:** Tracked state excludes provider credentials, volatile caches, and unbounded raw outputs; the documented layout makes exclusions testable.
- [ ] **AC-06:** Exact source references use content identities or external revision mappings that avoid containing-commit self-reference.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-03, FMT-04.

**Outputs:** A committed repository carries its Mythic decisions and evidence links into another checkout.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/GIT/README.md
- docs/alpha/features/GIT-01.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- FMT-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- FMT-04: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: GIT-02, GIT-03, CFG-01, CFG-03

## Verification

- Clone a fixture into a clean directory and validate it using FMT-03
- Inject write failures and inspect Git diff for secrets, caches, and partial records
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

A replacement VCS or committing all runtime traces and binary artifacts.

## Linked dependencies

- [FMT-03](FMT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [FMT-04](FMT-04.md) — must satisfy its relevant contract before this feature is Ready.
