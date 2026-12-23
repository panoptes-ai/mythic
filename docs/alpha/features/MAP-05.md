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

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-05.md
- CONTRIBUTING.md
- src/README.md
- crates/mythic-inventory/README.md
- crates/mythic-inventory/src/lib.rs
- crates/mythic-inventory/src/analysis.rs
- crates/mythic-inventory/tests/inventory.rs
- docs/spec/mythic-format/v0/README.md
- docs/spec/mythic-format/v0/schema/record.json
- tools/mythic-inspect/README.md
- tools/mythic-inspect/examples/partial.json
- tools/mythic-inspect/tests/golden/partial.json

### Readiness review

MAP-01 supplies report-scoped spans and inferred links. FMT-03 validates v0 records and resolves exact references. This ticket defines domain semantics over those inputs. Existing v0 predicates and fields remain closed.

### Owned deliverables

- Create `crates/mythic-relationships/Cargo.toml` with a local `[workspace]`, Rust 1.100.1 and root-equivalent lints. Include a Cargo-generated lockfile and a local `/target/` ignore rule.
- Implement the versioned relationship contract and structured validation in `src/lib.rs` and internal modules. Keep synthetic inputs in `fixtures/`, integration cases in `tests/relationships.rs` and limits, recovery and AC evidence in `README.md` within that crate.

### Startup steps

- Claim MAP-05 on current main containing this handoff. Record HEAD and check for drift from planning revision `b35e14dfebc7ccb09a68eaf29688b8a50481437d`. Run the prerequisite checks before implementation.
- Model responsibility ownership, data movement, interfaces and decision authority across component, application and system boundaries. Reuse FMT identity and immutable revision references for endpoints, assertions, evidence and supersession. Keep domain details separate from v0 wire fields. Document what a v0 export can preserve and reject unsupported projections.
- Validate MAP-01 `Span` paths and nonempty byte ranges against exact approved input bytes, digest and report revision. Require current evidence for current claims. Retain historical claims at their inspected revision. Never follow an opaque reference or infer moves from equal digests.
- Separate authorship, derivation rule, confidence, observation evidence and adoption. Preserve human groupings and corrections alongside competing inferences. Represent supersession without rewriting provenance. An assertion about authority grants no permission.
- Bound input sizes, nesting, traversal and diagnostics. Return structured errors for ambiguous identity, dangling anchors and incompatible endpoints. Distinguish unresolved references in partial exports from unavailable or redacted evidence. Do not use source text or private paths in errors.

### Behavior examples

- A human groups two components into an application and corrects an inferred owner. Keep both interpretations, their exact sources and the correction history. Replaying an identical revision adds no duplicate.
- A literal include can support an inference. Reject an observed runtime flow based solely on that include. Keep an independently evidenced flow distinct from decision authority.
- Two packages have identical files. A mismatched path, stale digest, invalid byte range or divergent payload for one identity and revision cannot silently resolve to either file.

### Verification commands and procedures

- Run `git rev-parse HEAD:crates/mythic-inventory HEAD:tools/mythic-inspect`. Match both accepted trees below and stop on drift. Run `cargo test --manifest-path crates/mythic-inventory/Cargo.toml --locked --test inventory` and `cargo test --manifest-path tools/mythic-inspect/Cargo.toml --locked --all-features`. Expect 24 macOS or 25 Linux inventory passes and nine inspector passes.
- After creating the crate, run `cargo fmt --manifest-path crates/mythic-relationships/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-relationships/Cargo.toml --locked --all-features --all-targets -- -D warnings`, `cargo build --manifest-path crates/mythic-relationships/Cargo.toml --locked --all-features` and `cargo test --manifest-path crates/mythic-relationships/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux. Record both environments.
- Run `cargo test --manifest-path crates/mythic-relationships/Cargo.toml --locked --test relationships` in the implementation. Round-trip hand-authored positive and negative fixtures for all relationship categories, boundaries, evidence, corrections, conflicts and supersession. Include a valid v0 record array at `fixtures/records.json`. Run `cargo run --manifest-path tools/mythic-inspect/Cargo.toml --locked -- inspect --json - < crates/mythic-relationships/fixtures/records.json` and expect exit 0. Verify domain failures separately even when the v0 records pass.

### Prerequisite artifacts

- MAP-01 received [user acceptance](conductor://workspace?id=75046179-ff8f-4450-94cd-9391e27d4b74&session=eddbdde6-324a-4a77-a2e3-38ad676a3df9) at `288d55047ef3c98114fa17db980794e248482aad` for the [inventory library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/7ca15f6030fb75800e60bd27f074f369aed7a8ec). See the [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b89d89a0349d76b37b8bf1895f3669174c83eb6f) and [limits and recovery](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/f22d5c2371c6d86468eef2e37a5c83c4b421abc9). Use the exact relative path and content digest within one report revision. Equal bytes cannot establish a move and observer generations are local. Keep observed file facts separate from filename heuristics and `Findings::inferred` relationships with their versioned rule. Run `cargo test --manifest-path crates/mythic-inventory/Cargo.toml --locked --test inventory` for the [24 macOS and 25 Linux cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/497421dec007128eb79a89bbc3edee6705518f2b).
- FMT-03 v0 [inspector tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac01f396b49bdfafcef9322b73d6587ddfc6addd) at `58d49635ac308aafb9dc6efcd4abd8de5f824adc` received [user acceptance](conductor://workspace?id=bf26eecc-35fb-44f8-8606-0bdec04e8067&session=fb542b50-e0ce-42cf-9f18-04389ae9f05d) on 2026-12-12. Use `mythic-inspect inspect --json -` for a record array or `request` and `offer` for one envelope each. See the [CLI codes](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b9515cb0567bc75860cbaf8ee7ca13c63b090ed4) and [JSON and text goldens](https://api.github.com/repos/panoptes-ai/mythic/git/trees/24f08b1bcd58cf2b2838b3beca6f8305a552a2eb). Exit 0 includes partial exports, 1 rejects input and 2 signals a usage or operational failure. Distinguish an `invalid_reference` from an absent target. A `resolved_reference` confirms identity and revision only.

### Decision authority

Choose internal Rust types, domain vocabulary, validation diagnostics and fixture encoding. Record consequential domain decisions for acceptance. No new store, v0 extensions, source analyzer, runtime observation, provider access, UI or changes to predecessors.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give MAP-02 exact evidence links, MAP-06 the observation requirements, MAP-07 the derivation and invalid anchor cases, and MAP-08 the competing interpretation and correction fixtures. Include accepted revisions, commands and remaining blockers for each. Reserve `handoffs` before editing shared metadata. Keep successors blocked for separate review.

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
