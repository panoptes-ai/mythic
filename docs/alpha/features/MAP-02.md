# MAP-02: Connect decisions to architecture, changes, and product behavior

## Outcome

The user can traverse why a product change occurred and how its implementation relates to architecture.

## Context

This bidirectional connection is the alpha value, not a decorative graph of files.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: the user can traverse why a product change occurred and how its implementation relates to architecture.

## Scope

- Implement typed many-to-many decision/change/responsibility/behavior links
- Allow human correction and attributed agent proposals
- Preserve unknown rationale and superseded decisions

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A decision opens its affected changes and architecture; a change opens its supporting decisions
- [ ] **AC-02:** A corrected relationship retains its previous interpretation and reason
- [ ] **AC-03:** A rationale link identifies whether the underlying decision was explicit, delegated under authority, or merely proposed; these categories survive correction and export

### Edge cases / unhappy paths

- [ ] **AC-04:** A change lacking rationale remains unknown instead of receiving invented intent
- [ ] **AC-05:** Contradictory decisions remain visible rather than resolving by last write wins

### Cross-cutting requirements

- [ ] **AC-06:** Navigation preserves relationship identity and exposes whether evidence supports location, flow, responsibility, or authority.
- [ ] **AC-07:** Relationship corrections preserve source provenance and cannot promote a proposed decision to accepted implicitly.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of MAP-01, SEC-03, MAP-04, MAP-05, MAP-07, MAP-08.

**Outputs:** The user can traverse why a product change occurred and how its implementation relates to architecture.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-02.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Review the links between decisions, architecture and observed behavior before opening a factory scope.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- MAP-01 received [user acceptance](conductor://workspace?id=75046179-ff8f-4450-94cd-9391e27d4b74&session=eddbdde6-324a-4a77-a2e3-38ad676a3df9) at `288d55047ef3c98114fa17db980794e248482aad` for the [inventory library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/7ca15f6030fb75800e60bd27f074f369aed7a8ec). See the [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b89d89a0349d76b37b8bf1895f3669174c83eb6f) and [limits and recovery](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/f22d5c2371c6d86468eef2e37a5c83c4b421abc9). Keep each `Span` with its `Report`, relative path, digest and byte range. Check `Report::freshness` after rescanning. An `unknown_reference` names a missing revision. An `unavailable_evidence` claim concerns the payload. Neither establishes observed behavior. Run `cargo test --manifest-path crates/mythic-inventory/Cargo.toml --locked --test inventory` for the [24 macOS and 25 Linux cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/497421dec007128eb79a89bbc3edee6705518f2b).
- SEC-03 received [user acceptance](conductor://workspace?id=1da0763b-2c1a-4cfd-ad8d-7858570c62d3&session=c1f58391-9038-4fe9-aff8-5cd6d933ab85) at `c907b0342bf339be795a84b562c1ddc4b07f1041`. In [`crates/mythic-audit`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/87cbc334d6ee5f73d9ae72a7e03067d6abf30af0), `Writer::append` returns a checkpoint the host must retain independently. `History::verify` covers only the anchored prefix, `recover` trims only a torn tail and `export` returns up to 256 covered entries. A complete unanchored frame blocks writes. See `src/lib.rs` and run `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history` for provenance, integrity and recovery cases. Trace links to the exact operation and evidence revisions in the covered range. Keep provider claims, local results and independent checks distinct. A redacted export leaves verification unknown.
- MAP-04 received [user acceptance](conductor://workspace?id=76e6ad04-e5c4-4bd0-aa0b-6df5deed3fd9&session=f7f5bce4-db85-45d0-9492-217c63f130c4) at `20e58b657e39c5cf7aba90ffb6682252cc0cddb5` for [`crates/mythic-decisions`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/26fd18f9dea605c6e363b2856f900ca8cad77f93). Use `Decisions::history`, `Revision::lifecycle`, `Change` and `Authorization` in `src/lib.rs` to preserve exact decision and source revisions, attribution corrections, unknown rationale and the difference between explicit adoption and delegation. A disputed head returns `Error::Conflict`. Run `cargo test --manifest-path crates/mythic-decisions/Cargo.toml --locked --test capture` for 16 passing cases including forks and redaction. The [v0 sample](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/e2f8971a4b4d5b3a60c9f1a09bafc4d91d3dec8e) supersedes decision …0010 with …0012 revision 2. The [inspector procedure](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/51428d5013b4abcb819be8d725e6245de5094c4a) accepts all 15 records and leaves three external references unknown. Only the trusted host can authenticate actions, recheck delegation and approve disclosure.
- MAP-05 received [user acceptance](conductor://workspace?id=e492ca49-5a93-4679-8b56-e1e679f4205a&session=b82003ac-f0c0-4214-b48e-e3a2e59e25fa) at `059fd714286a75c42ea44bc3e37d933c9aac9db3` for [semantic relationships v1](https://api.github.com/repos/panoptes-ai/mythic/git/trees/06bc9f59db7b49ddbfc8a9914b9141d18476a2ca). Use [Context::validate](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/2aa75ca9f018231db45653a48611b47f66a34978) with the matching report and v0 snapshot. Follow `Assertion::record`, subject, object and basis at exact revisions in the [relationship history](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/7f83eb42cf0247c58000c4850d746d1717ef2c48). Preserve unknown rationale, claimed adoption and supersession separately. A `decides` edge grants no authority. Run `cargo test --manifest-path crates/mythic-relationships/Cargo.toml --locked --test relationships` for [23 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/88c693a5e706c55ac6f9c7f08424fe0179b85098) on macOS and Linux.
- MAP-07 received [user acceptance](conductor://workspace?id=42cd79e6-c66a-4479-8d9c-a099159dfa17&session=81dc5150-f289-4283-ae58-fb39fe7cfb38) at `2533c4d90bfe08d61312f5ee734a04e8d3b54008` for the [headless analysis library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ed9ecd114071ae101d76467ab090ad2378aeed56). See [Analysis::draft and Draft::validate](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/de237af3cdf1ceb5f078745461f7645dc430e658) and the [rules and limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/f832a5a08bee46ef6cfdf9642202d499ef9fcf25). Run `cargo test --manifest-path crates/mythic-analysis/Cargo.toml --locked --test analysis` for [22 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/02f026bf8436346437e0406435916214797c517b) on macOS and Linux. Link each checked assertion to its exact subject, object, evidence and report revision. An inferred owner or flow remains a proposal. Decision authority requires a separately attributed statement and never grants execution rights.
- The maintainer [accepted MAP-08](conductor://workspace?id=24f1d29f-e02e-4af1-a0d7-b16031a5f313&session=35d52d77-bc5b-474a-98c9-77700d04af4d) for the [native Dispatch preview](https://api.github.com/repos/panoptes-ai/mythic/git/trees/75c600ece919c7cde4b17905861909723afab4f2). Use [`Map` and `Note`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/0a2ace6c6de5b68a59d85beb61b5e1d5719720a0) to trace the first scan (23 r1), competing suggestion (24 r1), human correction (25 r1) and supersession (23 r2). Each saved note keeps its target revision, proposed owner and reason. Accepting or undoing a choice changes only this window. Keep the original evidence and decision history separate from that choice. Run `cargo test --locked -p mythic-core architecture`.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: MAP-03, ACT-01

## Verification

- Traverse known fixture mappings both ways and compare with expected evidence
- Correct and supersede links, then verify history and external validation
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Automated proof that a subjective product decision is correct.

## Linked dependencies

- [MAP-01](MAP-01.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-03](SEC-03.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-04](MAP-04.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-05](MAP-05.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-07](MAP-07.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-08](MAP-08.md) — must satisfy its relevant contract before this feature is Ready.
