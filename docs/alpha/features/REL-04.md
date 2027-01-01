# REL-04: Package and publish the macOS/Linux alpha with honest support boundaries

## Outcome

An alpha user can install, run, update, and remove Mythic with documented compatibility and limitations.

## Context

Distribution is part of a usable alpha; Windows and additional first-party providers are deferred.

Epic: [REL](../epics/REL/README.md). Release: [Alpha](../README.md).

## Moat contribution

Daily use validates that understanding and control scale with agent throughput rather than becoming a bottleneck. This feature contributes by delivering: an alpha user can install, run, update, and remove Mythic with documented compatibility and limitations.

## Scope

- Define tested CPU/OS/display-server/GPU matrix and package formats
- Build release artifacts with checksums, provenance, license notices, and documented signing status
- Document setup, upgrade, uninstall, recovery, and provider prerequisites

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Clean machines in the declared matrix install and execute the core alpha journey
- [ ] **AC-02:** Upgrade preserves portable records and uninstall explains which user data remains

### Edge cases / unhappy paths

- [ ] **AC-03:** Unsupported graphics/runtime configurations fail with actionable diagnostics
- [ ] **AC-04:** Failed upgrades leave recoverable data; unsigned artifacts are never described as signed/notarized

### Cross-cutting requirements

- [ ] **AC-05:** Release checks bind artifact hashes, source revision, support matrix, licenses, and signing/notarization status.
- [ ] **AC-06:** Installation and upgrade tests validate existing .mythic records and credential separation; no success claim relies on developer-machine state.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of REL-03.

**Outputs:** An alpha user can install, run, update, and remove Mythic with documented compatibility and limitations.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/REL/README.md
- docs/alpha/features/REL-04.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- REL-03: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: None; supply evidence to the Alpha release gate.

## Verification

- Install/upgrade/uninstall release candidates on macOS and Linux
- For AC-01 and AC-05, run the packaged alpha on physical Linux graphics hardware. Record the artifact hash, OS, display server, GPU, driver, active renderer and launch, resize and exit results. Verify hardware acceleration for each claimed Linux GPU configuration. Software rendering alone cannot pass this check.
- Before claiming keyboard, Japanese input or screen-reader support, repeat the [DSK-03 checks](DSK-03.md#verification-commands-and-procedures) on each packaged configuration. Record versions, spoken feedback and the result of opening Draft from Jump. Retain the [platform limits and fallbacks](../../development/desktop.md#platform-limits-and-recovery) until verified.
- Verify artifact hashes, license notices, provider setup, and clean-checkout recovery instructions
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Windows, live collaboration, remote execution, additional first-party providers, or replacing Git.

## Linked dependencies

- [REL-03](REL-03.md) — must satisfy its relevant contract before this feature is Ready.
