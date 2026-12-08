# SEC-03: Record auditable operations and verify integrity boundaries

## Outcome

Intent, authorization, execution, and evidence are linked in an inspectable operation history.

## Context

A Git commit or agent assertion alone does not prove an authorized or verified action.

Epic: [SEC](../epics/SEC/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: intent, authorization, execution, and evidence are linked in an inspectable operation history.

## Scope

- Implement ordered append records with content integrity and separate observed/provider-claimed evidence
- Provide verification and export
- Document trusted anchors, retention, and limitations against truncation or owner tampering

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An operation traces to its initiating actor, contract, effective authority, revision, and evidence
- [ ] **AC-02:** History verification detects altered records relative to a retained trusted checkpoint

### Edge cases / unhappy paths

- [ ] **AC-03:** Incomplete writes recover without fabricating successful completion
- [ ] **AC-04:** Missing checkpoints or truncated history are reported as unverifiable rather than tamper-proof

### Cross-cutting requirements

- [ ] **AC-05:** Audit verification reports its trusted checkpoint and its inability to prove history before an untrusted or missing anchor.
- [ ] **AC-06:** Agent-authored success claims remain distinct from locally observed process results and independently executed checks.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-03, SEC-01.

**Outputs:** Intent, authorization, execution, and evidence are linked in an inspectable operation history.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-03.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- FMT-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- SEC-01: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: RUN-01, MAP-02, REL-02, MAP-04, SEC-05, RUN-05

## Verification

- Tamper, reorder, remove, and truncate fixture records and inspect verifier output
- Verify audit writes do not expose secrets and failed operations remain represented
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Absolute tamper-proof guarantees or enterprise compliance certification.

## Linked dependencies

- [FMT-03](FMT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-01](SEC-01.md) — must satisfy its relevant contract before this feature is Ready.
