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

**Readiness:** ready · **Work type:** contract-discovery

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

None. The scope and bounded discovery packet were reviewed in [PR #80](https://github.com/panoptes-ai/mythic/pull/80) and merged at `776ac8ef1750b7f6aee3a43e0fff36d6c5c16859`. The workspace user requested activation after merge. This authorizes contract discovery, not acceptance of its future outputs.

### Prerequisite artifacts

- FMT-01 v0 schema accepted by the user on 2026-12-08 in the implementing Conductor session (conductor://workspace?id=6e3f79eb-7593-4570-83f7-07e966a84884&session=ed9895ed-f4b8-42ef-ac92-64136f58af9d), following review of candidate 1999443d6451ddac6d1572f7e970c0a2a0d58710. Immutable schema Git blob: [e55816fe85c8ff0fb8ef4279c77dae732c7ba18a](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/e55816fe85c8ff0fb8ef4279c77dae732c7ba18a). The final PR retains these exact schema bytes; acceptance is not inferred from merge or issue closure.

Accepted companion artifacts (semantics include the approval-status annotation): [semantics blob](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/025584c1ee767a886bc4077ff60c9af4a06bd4fa), [fixture tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/dc7c4be7c1613ce38e86f949d20dda64ea6426b0), and [checker tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/3546bd2c1a9868f9b7f32c8c914f8ef9b2df50fc). Git tree/blob references pin content independently of the final squash commit.


Entry points: docs/spec/mythic-format/v0/schema/record.json; docs/spec/mythic-format/v0/README.md; fixtures/mythic-format/v0/{valid,invalid}/; tools/format-fixtures/src/main.rs. Run cargo run --manifest-path tools/format-fixtures/Cargo.toml --locked -- (22 declared outcomes) and cargo test --manifest-path tools/format-fixtures/Cargo.toml --locked (2 regression tests). Full AC evidence is in the format README and the PR verification record.

### Starting context

Start from main containing this reviewed packet. Record the exact baseline SHA and verify the pinned FMT-01 prerequisite artifacts against their immutable references before claiming FMT-02.

### Owned outputs

- docs/spec/mythic-execution/v0/README.md — proposed provider-neutral request, capability, lifecycle, compatibility and evidence semantics
- docs/spec/mythic-execution/v0/schema/ — machine-readable contract shapes with a pinned dialect
- docs/spec/mythic-execution/v0/decisions.md — alternatives, rationale, unresolved questions and explicit proposed/accepted status
- fixtures/mythic-execution/v0/ — synthetic positive/negative requests and event traces with declared expected outcomes and AC mapping
- tools/execution-fixtures/ — isolated Rust fake-adapter conformance checker with its own manifest and Cargo-generated lockfile; no production executor or provider access

### Discovery steps

- Start from main containing this reviewed packet. Record the exact baseline SHA and verify the pinned FMT-01 prerequisite artifacts against their immutable references before claiming FMT-02.
- Propose the first execution contract; consume FMT-01 revision references, adoption/delegation provenance and operation/compensation identities without changing their semantics. Missing execution semantics are discovery outputs, not inherited interfaces.
- Define bounded objectives, constraints, authority references, expected results and evidence obligations; distinguish precise instructions from delegated choices. Specify capability negotiation before dispatch, unsupported guarantees, protocol compatibility, cancellation, revocation, disconnect, duplicate events and unknown completion.
- Implement a deterministic fake adapter and fixture checker. Model effects as in-memory observations; never execute fixture commands, contact providers, read credentials or treat fixture text as authority.
- Request explicit acceptance of proposed contract decisions before completion. Reserve handoffs before updating every direct successor with accepted immutable artifacts and remaining blockers; do not promote successors.

### Behavior examples

- A precise objective with an explicit delegated choice round-trips without expanding the referenced authority (AC-01).
- A required capability omitted by the adapter is reported before dispatch; the fake effect count remains zero (AC-02/04/05).
- A request or adapter response that widens granted authority is denied, including after revocation while waiting; fake effects remain absent (AC-03/05).
- Malformed requests and incompatible protocol versions fail before dispatch with structured reasons, preserving input bytes (AC-04/05).
- Duplicated events do not duplicate effects; disconnect without terminal evidence remains unknown rather than successful. Exercise cancellation and recovery with deterministic clocks and barriers (AC-06).

### Verification commands

- Implement tools/execution-fixtures/Cargo.toml before running these future commands; use Rust 1.100.1 and document pinned dependencies and fixture invocation. No provider credentials or GUI are required.
- cargo fmt --manifest-path tools/execution-fixtures/Cargo.toml -- --check
- cargo clippy --manifest-path tools/execution-fixtures/Cargo.toml --locked --all-targets -- -D warnings
- cargo test --manifest-path tools/execution-fixtures/Cargo.toml --locked
- cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --
- The checker exits zero only when every declared positive/negative outcome matches; missing fixtures, malformed expectations, wrong rejection reasons or deliberately inverted expectations must exit nonzero. Record all six AC results, fixture revisions and the exact tested commit.
- cargo run --manifest-path tools/factory/Cargo.toml --locked -- validate-roadmap

### Decision authority

Contract discovery is delegated within the listed deliverables and decision limits. Referenced authority is data to validate, never an execution grant to the checker. Consequential contract decisions remain proposed pending explicit acceptance.

May propose and justify v0 execution shapes and semantics within the stated discovery scope. Proposals require explicit acceptance before becoming downstream contracts. Do not change FMT-01, prescribe UX, implement provider adapters, OS enforcement, credentials, persistence or production scheduling. Capability declarations and fake-adapter passes are not proof of enforceable platform guarantees. Bound fixture size, nesting, event count and simulated work; record limits and rejection behavior.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: FMT-03, SEC-01, RUN-01, CDX-01, CLD-01, SEC-06

Update FMT-03, SEC-01, RUN-01, CDX-01, CLD-01 and SEC-06 with accepted schema, semantics, conformance fixtures/checker, immutable revisions and acceptance evidence. Name exact consumption interfaces and retain other blockers; do not infer platform enforcement or provider support from synthetic conformance.

## Verification

- Run contract fixtures through a fake adapter with capabilities toggled
- Verify malformed requests and incompatible versions fail before execution
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Assuming an open spec guarantees equal capability or subscription access for every model.

## Linked dependencies

- [FMT-01](FMT-01.md) — must satisfy its relevant contract before this feature is Ready.
