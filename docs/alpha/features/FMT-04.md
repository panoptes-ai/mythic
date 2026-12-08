# FMT-04: Migrate portable record versions safely

## Outcome

The standalone format tool can preview and apply supported schema migrations with recoverable originals.

## Context

Validation/inspection can ship before migration tooling; separating the work preserves one clear ownership boundary.

Epic: [FMT](../epics/FMT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools.

## Scope

- Implement explicit version migration registration and dry-run/apply modes
- Preserve stable identities, unknown fields according to the accepted schema policy, and originals
- Document interruption recovery

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Dry-run enumerates semantic changes without modifying input
- [ ] **AC-02:** A supported migration preserves identities and reference integrity
- [ ] **AC-03:** The tool reports which schema transitions are supported and how to restore originals

### Edge cases / unhappy paths

- [ ] **AC-04:** Unsupported/future versions refuse unsafe writes
- [ ] **AC-05:** Interrupted migration leaves either the original or a recoverable fully described staged state
- [ ] **AC-06:** Conflicting records are not silently normalized into agreement

### Cross-cutting requirements

- [ ] **AC-07:** Migration never launches agents or executes record contents
- [ ] **AC-08:** Historical evidence and source revision attribution survive the supported transition

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-01, FMT-03.

**Outputs:** The standalone format tool can preview and apply supported schema migrations with recoverable originals.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/FMT/README.md
- docs/alpha/features/FMT-04.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- FMT-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- FMT-03: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: GIT-01, CFG-01, REL-02

## Verification

- Apply and reverse/restore a documented fixture migration and compare semantic identity/reference sets
- Inject write interruption, corruption, unsupported versions, and repeated application
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

General validation ownership, inventing future schema migrations, or assuming any schema can be losslessly transformed.

## Linked dependencies

- [FMT-01](FMT-01.md) — must satisfy its relevant contract before this feature is Ready.
- [FMT-03](FMT-03.md) — must satisfy its relevant contract before this feature is Ready.
