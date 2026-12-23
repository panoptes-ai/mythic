# MAP-05: Define semantic architecture relationship contracts

## Outcome

A versioned domain contract represents responsibilities, flows, interfaces, and authority with independently testable evidence semantics.

## Context

Architecture understanding requires connected meaning across code, application, and system boundaries; source location alone is insufficient.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. The model explains responsibilities, flows, interfaces, and decision authority beyond a file inventory.

## Scope

- Define relationship types, identity, derivation, confidence categories, conflict/supersession, and source-anchor contracts
- Provide valid/invalid domain fixtures and tests consumable by MAP-07 and MAP-08

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Responsibility ownership, data movement, and decision authority are distinct typed relationships with exact evidence references
- [ ] **AC-02:** The contract represents human-authored grouping/correction separately from source-derived candidates
- [ ] **AC-03:** A fixture can express component/application/system boundaries and conflicting interpretations without losing provenance

### Edge cases / unhappy paths

- [ ] **AC-04:** An import alone cannot be serialized as observed runtime communication without observation evidence
- [ ] **AC-05:** Dangling anchors, incompatible relationship types, and ambiguous identity produce structured validation failures

### Cross-cutting requirements

- [ ] **AC-06:** The domain model extends FMT identities rather than defining a second record store
- [ ] **AC-07:** Domain tests run headlessly without an agent provider or GPUI window

## Delivery boundary

**Inputs:** Accepted, versioned outputs of MAP-01, FMT-03.

**Outputs:** A versioned domain contract represents responsibilities, flows, interfaces, and authority with independently testable evidence semantics.

**Ownership:** Own the semantic domain contract only. MAP-07 owns derivation; MAP-08 owns UI correction/navigation; MAP-06 owns observation correlation.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-05.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Review relationship vocabulary, evidence requirements, portable identity and conflict fixtures. Inventory supplies no semantic contract. A separate factory scope is required.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- MAP-01 received [user acceptance](conductor://workspace?id=75046179-ff8f-4450-94cd-9391e27d4b74&session=eddbdde6-324a-4a77-a2e3-38ad676a3df9) at `288d55047ef3c98114fa17db980794e248482aad` for the [inventory library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/7ca15f6030fb75800e60bd27f074f369aed7a8ec). See the [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b89d89a0349d76b37b8bf1895f3669174c83eb6f) and [limits and recovery](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/f22d5c2371c6d86468eef2e37a5c83c4b421abc9). Use the exact relative path and content digest within one report revision. Equal bytes cannot establish a move and observer generations are local. Keep observed file facts separate from filename heuristics and `Findings::inferred` relationships with their versioned rule. Run `cargo test --manifest-path crates/mythic-inventory/Cargo.toml --locked --test inventory` for the [24 macOS and 25 Linux cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/497421dec007128eb79a89bbc3edee6705518f2b).
- FMT-03 v0 [inspector tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac01f396b49bdfafcef9322b73d6587ddfc6addd) at `58d49635ac308aafb9dc6efcd4abd8de5f824adc` received [user acceptance](conductor://workspace?id=bf26eecc-35fb-44f8-8606-0bdec04e8067&session=fb542b50-e0ce-42cf-9f18-04389ae9f05d) on 2026-12-12. Use `mythic-inspect inspect --json -` for a record array or `request` and `offer` for one envelope each. See the [CLI codes](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b9515cb0567bc75860cbaf8ee7ca13c63b090ed4) and [JSON and text goldens](https://api.github.com/repos/panoptes-ai/mythic/git/trees/24f08b1bcd58cf2b2838b3beca6f8305a552a2eb). Exit 0 includes partial exports, 1 rejects input and 2 signals a usage or operational failure. Distinguish an `invalid_reference` from an absent target. A `resolved_reference` confirms identity and revision only.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: MAP-02, MAP-06, MAP-07, MAP-08

## Verification

- Validate hand-annotated positive and negative relationship fixtures using the accepted FMT tooling
- Test identity preservation and conflict/supersession serialization without implementing an analyzer or UI
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Source analysis (MAP-07), user navigation/correction UI (MAP-08), and runtime observation collection (MAP-06).

## Linked dependencies

- [MAP-01](MAP-01.md) — must satisfy its relevant contract before this feature is Ready.
- [FMT-03](FMT-03.md) — must satisfy its relevant contract before this feature is Ready.
