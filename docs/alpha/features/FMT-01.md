# FMT-01: Specify portable identity and versioned record schemas

## Outcome

Mythic records have stable identities, explicit schema versions, and documented interoperable representations.

## Context

Commit hashes and provider chats cannot be the identity of product decisions or responsibilities.

Epic: [FMT](../epics/FMT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: mythic records have stable identities, explicit schema versions, and documented interoperable representations.

## Scope

- Define decision, intent, responsibility, change, evidence, and relationship record schemas
- Define lifecycle, schema versioning, and deterministic encoding rules
- Publish human-readable examples and machine-readable fixtures

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A decision survives a changed Git commit reference without changing its identity
- [ ] **AC-02:** Explicit, inferred, proposed, accepted, and superseded information remains distinguishable
- [ ] **AC-03:** Decision acceptance and delegation provenance, source classification, and operation/compensation identity are representable without depending on a provider chat format

### Edge cases / unhappy paths

- [ ] **AC-04:** Duplicate identities with incompatible content are reported as conflicts
- [ ] **AC-05:** Unknown schema versions are preserved and rejected for unsafe mutation rather than silently rewritten

### Cross-cutting requirements

- [ ] **AC-06:** Identity and record semantics are independent of Git hash, provider, language, and application process.
- [ ] **AC-07:** The schema distinguishes unavailable/redacted evidence from absent evidence and never requires secret payloads for validity.

## Delivery boundary

**Inputs:** Confirmed alpha constraints and the repository baseline; this task owns its initial contract decisions.

**Outputs:** Mythic records have stable identities, explicit schema versions, and documented interoperable representations.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** contract-discovery

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/FMT/README.md
- docs/alpha/features/FMT-01.md
- CONTRIBUTING.md
- src/README.md

### Owned deliverables

- docs/spec/mythic-format/v0/README.md — identity, source/revision, lifecycle, versioning, and relationship semantics
- docs/spec/mythic-format/v0/schema/ — machine-readable schema files with a pinned validation dialect
- fixtures/mythic-format/v0/valid/ and invalid/ — annotated fixtures with expected outcomes
- tools/format-fixtures/ — isolated Rust fixture-validator crate with its own manifest, lockfile and documented dependencies; not the production FMT-03 CLI
- docs/spec/mythic-format/v0/decisions.md — alternatives, rationale, unresolved questions, and accepted/proposed status

### Startup steps

- Start from the open portable-format requirement; no domain records or schema are implemented yet. This task is authorized to propose the first concrete representation.
- Specify decision, intent, responsibility, change, evidence, and relationship identity independently of commits/provider sessions. Distinguish record identity, record version, source content identity, and observation time.
- Define explicit/proposed/delegated/accepted/superseded meanings and unavailable/redacted evidence semantics; capture authority references without building an enforcement engine.
- Choose a machine-readable encoding/dialect and provide the fixture checker. State version compatibility and unknown-field behavior; do not design Git persistence or provider execution as part of this task.

### Behavior examples

- The same decision is referenced before and after a rebased commit: decision identity remains stable while evidence revision changes.
- An agent proposes an idea and the user continues talking: accepted status without an adoption/authority basis fails validation.
- Two records reuse an identity incompatibly: validator reports conflict, not last-write-wins.
- Unavailable/redacted evidence keeps a reference and availability marker; it cannot validate as observed/verified content.
- A future schema version is inspectably unsupported and must not be silently rewritten.

### Verification commands / procedures

- cargo run --manifest-path tools/format-fixtures/Cargo.toml --locked -- — supply/document the command and pinned install prerequisites in this task
- The checker must accept all valid fixtures and reject each invalid fixture for its declared reason; deliberately misclassifying a fixture must make the check fail.
- cargo run --manifest-path tools/factory/Cargo.toml --locked -- validate-roadmap

### Prerequisite artifacts

None. This feature owns its bounded initial discovery/foundation outputs.

### Decision authority

May design and justify v0 encoding, identifiers, reference rules, and compatibility semantics. Major product ambiguities remain explicit; do not claim v0 adopted solely because a PR exists. Do not add a database, Git replacement, provider-specific record shape, or production migration engine.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.
FMT-02/03 receive accepted schema/semantics/fixtures at an immutable revision after review. Their Ready packets must name the actual interfaces and unresolved schema questions; a proposed schema PR is not an accepted contract.

Direct successors: FMT-02, FMT-03, FMT-04

## Verification

- Validate positive and negative fixtures with an independent schema reader
- Round-trip Unicode, optional fields, and references without semantic loss
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Selecting a database vendor or requiring Git for identity.

## Linked dependencies

None. This feature can begin independently.
