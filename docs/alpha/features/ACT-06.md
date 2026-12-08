# ACT-06: Launch and identify revision-specific product alternatives

## Outcome

Two actual local candidate experiences can be launched or attached to with unambiguous build/runtime identity.

## Context

Taste and creative direction need access to the resulting product, not only metadata comparisons or static diagrams.

Epic: [ACT](../epics/ACT/README.md). Release: [Alpha](../README.md).

## Moat contribution

Human judgment and retained understanding remain connected to the actual product rather than disposable agent transcripts. The user can experience actual UI/UX changes and attach critique to the relevant behavior and revision.

## Scope

- Implement a configurable launch/attach contract with external native/browser handoff where appropriate
- Bind running processes/builds to candidates and expose live/recorded/simulated status
- Handle owned-process cleanup, isolated configuration, and actionable launch failures

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Two candidate revisions can be launched or attached to with clearly identified build/runtime state
- [ ] **AC-02:** A user can exercise real behavior in a browser-based and non-browser fixture using documented launch recipes
- [ ] **AC-03:** Returning to Mythic preserves the active candidate identity

### Edge cases / unhappy paths

- [ ] **AC-04:** Port collisions, failed builds, stale instances, and unsupported methods produce explicit status
- [ ] **AC-05:** A recorded capture cannot masquerade as a live product
- [ ] **AC-06:** Cleanup affects only Mythic-owned processes and preserves externally managed apps

### Cross-cutting requirements

- [ ] **AC-07:** Launching candidate code is an authorized execution with isolated data/configuration; previews cannot silently reuse production credentials
- [ ] **AC-08:** Launch recipes are project-independent and user-configurable; unavailable automation does not exclude a repository

## Delivery boundary

**Inputs:** Accepted, versioned outputs of UX-03, DSK-03, RUN-03, MAP-03.

**Outputs:** Two actual local candidate experiences can be launched or attached to with unambiguous build/runtime identity.

**Ownership:** Own candidate launch/attach, identity, and cleanup. ACT-07 owns annotations; ACT-02 owns comparison/adoption judgments.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/ACT/README.md
- docs/alpha/features/ACT-06.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- UX-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- DSK-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- MAP-03: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: ACT-02, REL-03, ACT-07

## Verification

- Launch two fixture revisions through browser and non-browser handoffs and inspect actual build identity
- Test stale build, port collision, failed launch, permission denial, and owned/external process cleanup
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Annotation/capture linking (ACT-07), universal automatic previews, production deployment, or live team critique.

## Linked dependencies

- [UX-03](UX-03.md) — must satisfy its relevant contract before this feature is Ready.
- [DSK-03](DSK-03.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-03](RUN-03.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-03](MAP-03.md) — must satisfy its relevant contract before this feature is Ready.
