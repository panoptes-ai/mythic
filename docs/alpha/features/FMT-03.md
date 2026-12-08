# FMT-03: Validate and inspect portable records outside the app

## Outcome

A standalone command validates and explains record bundles and reference failures without requiring the desktop.

## Context

Portability requires more than files that only Mythic can interpret.

Epic: [FMT](../epics/FMT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: records can be checked and inspected outside the desktop app using a documented command.

## Scope

- Implement standalone validation/inspection CLI against accepted schemas
- Provide structured diagnostics and readable output for identities, relationships, versions, and availability
- Publish command examples and golden fixtures

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A clean environment validates and explains a valid bundle without provider authentication
- [ ] **AC-02:** Structured diagnostics distinguish invalid records, unsupported versions, and unavailable evidence

### Edge cases / unhappy paths

- [ ] **AC-03:** Corrupt or dangling records produce precise non-destructive diagnostics
- [ ] **AC-04:** Unknown schema versions remain intact and cannot be rewritten by an inspection command

### Cross-cutting requirements

- [ ] **AC-05:** Validation and dry-run migration operate without launching agents or executing repository instructions.
- [ ] **AC-06:** Inspection distinguishes invalid references, unsupported schema versions, and unavailable external evidence with machine-readable results.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-01, FMT-02.

**Outputs:** A standalone command validates and explains record bundles and reference failures without requiring the desktop.

**Ownership:** Own non-mutating validation and inspection. FMT-04 owns migration and recovery.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/FMT/README.md
- docs/alpha/features/FMT-03.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- FMT-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- FMT-02: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: GIT-01, SEC-03, MAP-01, MAP-04, MAP-05, FMT-04

## Verification

- Run positive and negative schema fixtures through documented CLI commands
- Assert inspection leaves input bytes unchanged and works headlessly without provider access
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Migration implementation (FMT-04), desktop presentation, or automatic repair of contradictory records.

## Linked dependencies

- [FMT-01](FMT-01.md) — must satisfy its relevant contract before this feature is Ready.
- [FMT-02](FMT-02.md) — must satisfy its relevant contract before this feature is Ready.
