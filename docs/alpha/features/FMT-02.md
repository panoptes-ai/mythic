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

- Consume revision references, adoption/delegation provenance and operation/compensation identities. Execution lifecycle, capability negotiation, revocation and conformance contracts are still to be specified by FMT-02; the record schema grants no execution authority.
- A reviewer must still supply exact owned output paths, runnable feature-specific commands and expected results, decision limits, and a reviewed factory scope before Ready.

### Prerequisite artifacts

- FMT-01 v0 schema accepted by the user on 2026-12-08 in the implementing Conductor session (conductor://workspace?id=6e3f79eb-7593-4570-83f7-07e966a84884&session=ed9895ed-f4b8-42ef-ac92-64136f58af9d), following review of candidate 1999443d6451ddac6d1572f7e970c0a2a0d58710. Immutable schema Git blob: [e55816fe85c8ff0fb8ef4279c77dae732c7ba18a](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/e55816fe85c8ff0fb8ef4279c77dae732c7ba18a). The final PR retains these exact schema bytes; acceptance is not inferred from merge or issue closure.

Accepted companion artifacts (semantics include the approval-status annotation): [semantics blob](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/025584c1ee767a886bc4077ff60c9af4a06bd4fa), [fixture tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/dc7c4be7c1613ce38e86f949d20dda64ea6426b0), and [checker tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/3546bd2c1a9868f9b7f32c8c914f8ef9b2df50fc). Git tree/blob references pin content independently of the final squash commit.


Entry points: docs/spec/mythic-format/v0/schema/record.json; docs/spec/mythic-format/v0/README.md; fixtures/mythic-format/v0/{valid,invalid}/; tools/format-fixtures/src/main.rs. Run cargo run --manifest-path tools/format-fixtures/Cargo.toml --locked -- (22 declared outcomes) and cargo test --manifest-path tools/format-fixtures/Cargo.toml --locked (2 regression tests). Full AC evidence is in the format README and the PR verification record.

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
