# MAP-04: Capture and revise decisions from ongoing work

## Outcome

Decisions emerging in conversation, direct manipulation, or delegated execution become inspectable records without silently promoting suggestions.

## Context

The initial discovery problem was decisions disappearing into chat. A storage schema alone does not supply decision capture or correct attribution.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. Decisions emerging in conversation, direct manipulation, or delegated execution become inspectable records without silently promoting suggestions.

## Scope

- Implement explicit decision creation and agent-proposed capture from selected source events
- Attach source excerpt/reference, actor, scope, alternatives, rationale, and authority
- Support accept, reject, amend, and supersede transitions with history

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A human can capture a decision from text or a direct action and later inspect its exact source and scope
- [ ] **AC-02:** An extracted suggestion remains proposed until explicitly adopted or legitimately made within recorded delegated authority
- [ ] **AC-03:** A delegated decision records the agent, responsible user, effective contract, and authority basis
- [ ] **AC-04:** Corrections preserve the earlier record and distinguish corrected attribution from changed intent

### Edge cases / unhappy paths

- [ ] **AC-05:** Silence, continuing a conversation, or closing a panel never counts as acceptance
- [ ] **AC-06:** Conflicting, duplicate, or ambiguous extracted decisions are surfaced for reconciliation without silently replacing an existing decision
- [ ] **AC-07:** An unavailable/private source retains a provenance/redaction marker without fabricating a quote

### Cross-cutting requirements

- [ ] **AC-08:** Capture is configurable; declining capture does not prevent unrelated execution, and missing rationale stays unknown
- [ ] **AC-09:** The standalone export preserves decision state, source identity, authority basis, and supersession history

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-03, SEC-03.

**Outputs:** Decisions emerging in conversation, direct manipulation, or delegated execution become inspectable records without silently promoting suggestions.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-04.md
- CONTRIBUTING.md
- src/README.md
- docs/spec/mythic-format/v0/README.md
- docs/spec/mythic-format/v0/schema/record.json
- fixtures/mythic-format/v0/valid/explicit-adoption.json
- fixtures/mythic-format/v0/valid/delegation.json
- tools/mythic-inspect/README.md
- crates/mythic-audit/README.md
- crates/mythic-audit/src/entry.rs

### Owned deliverables

- Own only `crates/mythic-decisions/`. Use Rust 1.100.1, a local `[workspace]`, local equivalents of the root package and lint settings, a Cargo-generated lockfile and a local `.gitignore` for `/target/`. Document the API and AC evidence in the crate README.
- Expose headless capture, adoption, rejection, amendment, supersession and portable export in `src/lib.rs`. Supply synthetic conversations, direct actions and export round trips in `tests/capture.rs`.

### Startup steps

- Claim MAP-04 from current main containing this packet. Record HEAD and verify the pinned inputs against planning baseline `9ba67b3764e1c58f5663ee19d0da0e072607f9a4` before editing.
- Accept selected source events with explicit capture settings. Preserve actor, source identity, scope, alternatives and rationale where known. Keep proposals separate from authenticated host actions. Link relevant SEC-03 observations by exact revision without inventing an execution for a human decision.
- Verify current actor, scope, provenance and delegation at adoption. Retain the responsible user, agent and effective contract for delegated decisions. Keep conflicting candidates for reconciliation and distinguish attribution corrections from changes of intent.
- Use the v0 lifecycle and revision references for export. Screen references and text for disclosure. For private or missing sources use redacted or unavailable evidence. Never fabricate a source digest, quotation or rationale.

### Behavior examples

- An inferred suggestion followed by silence remains proposed. Explicit adoption creates another revision with the same identity and inferred classification. A revoked delegation or imported acceptance claim cannot authorize adoption.
- Amending a direct action preserves earlier revisions. Replaying an identical record is idempotent. Different content at the same revision is a conflict in either order. Declining capture leaves unrelated work running.

### Verification commands and procedures

- Run `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history` and expect the checkpoint and recovery tests to pass.
- From the repository root run `cargo test --manifest-path tools/mythic-inspect/Cargo.toml --locked --test cli exact_replay_and_conflicts_in_both_orders` and expect one passing test.
- Once the crate exists, run `cargo fmt --manifest-path crates/mythic-decisions/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-decisions/Cargo.toml --locked --all-features --all-targets -- -D warnings`, `cargo test --manifest-path crates/mythic-decisions/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux and record the environment for each.
- Reopen the new decision exports and compare identities, lifecycle, source and adoption references and supersession history. Pipe each record array to `cargo run --manifest-path tools/mythic-inspect/Cargo.toml --locked -- inspect --json -`. Expect exit 0 for valid history and exit 1 with `revision_conflict` for divergent copies. Check that private source text is absent.

### Prerequisite artifacts

- FMT-03 v0 [inspector tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac01f396b49bdfafcef9322b73d6587ddfc6addd) at `58d49635ac308aafb9dc6efcd4abd8de5f824adc` received [user acceptance](conductor://workspace?id=bf26eecc-35fb-44f8-8606-0bdec04e8067&session=fb542b50-e0ce-42cf-9f18-04389ae9f05d) on 2026-12-12. Use `mythic-inspect inspect --json -` for a record array or `request` and `offer` for one envelope each. See the [CLI codes](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b9515cb0567bc75860cbaf8ee7ca13c63b090ed4) and [JSON and text goldens](https://api.github.com/repos/panoptes-ai/mythic/git/trees/24f08b1bcd58cf2b2838b3beca6f8305a552a2eb). Exit 0 includes partial exports, 1 rejects input and 2 signals a usage or operational failure. Inspect both decision revisions after export. A valid adoption record still requires independent authority checks.
- SEC-03 received [user acceptance](conductor://workspace?id=1da0763b-2c1a-4cfd-ad8d-7858570c62d3&session=c1f58391-9038-4fe9-aff8-5cd6d933ab85) at `c907b0342bf339be795a84b562c1ddc4b07f1041`. In [`crates/mythic-audit`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/87cbc334d6ee5f73d9ae72a7e03067d6abf30af0), `Writer::append` returns a checkpoint the host must retain independently. `History::verify` covers only the anchored prefix, `recover` trims only a torn tail and `export` returns up to 256 covered entries. A complete unanchored frame blocks writes. See `src/lib.rs` and run `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history` for provenance, integrity and recovery cases. Preserve the actor and revision links for both the original decision and its amendment. A provider claim, a matching checkpoint or a valid redacted export cannot establish adoption.

### Decision authority

Choose internal capture types and reconciliation diagnostics. Keep host authorization separate from portable claims. Stay within the accepted v0 schema. Stop for review if representation requires a new field. No UI, provider extraction, Git layout or audit format changes.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give MAP-02 and ACT-07 the accepted transition and provenance interfaces, decision revision examples, conflict and redaction fixtures, export results and unresolved authority limits.

Direct successors: MAP-02, ACT-07

## Verification

- Replay conversation fixtures with suggestions, explicit adoption, rejection, silence, and delegated decisions; assert states and attribution
- Capture a direct manipulation decision, amend it, export, reopen, and trace both versions
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Automatic inference of undocumented intent, hidden sentiment analysis, or team consensus workflows.

## Linked dependencies

- [FMT-03](FMT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-03](SEC-03.md) — must satisfy its relevant contract before this feature is Ready.
