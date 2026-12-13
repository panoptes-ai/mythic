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

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-04.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- FMT-03 v0 [inspector tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac01f396b49bdfafcef9322b73d6587ddfc6addd) at `58d49635ac308aafb9dc6efcd4abd8de5f824adc` received [user acceptance](conductor://workspace?id=bf26eecc-35fb-44f8-8606-0bdec04e8067&session=fb542b50-e0ce-42cf-9f18-04389ae9f05d) on 2026-12-12. Use `mythic-inspect inspect --json -` for a record array or `request` and `offer` for one envelope each. See the [CLI codes](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b9515cb0567bc75860cbaf8ee7ca13c63b090ed4) and [JSON and text goldens](https://api.github.com/repos/panoptes-ai/mythic/git/trees/24f08b1bcd58cf2b2838b3beca6f8305a552a2eb). Exit 0 includes partial exports, 1 rejects input and 2 signals a usage or operational failure. Inspect both decision revisions after export. A valid adoption record still requires independent authority checks.
- SEC-03 received [user acceptance](conductor://workspace?id=1da0763b-2c1a-4cfd-ad8d-7858570c62d3&session=c1f58391-9038-4fe9-aff8-5cd6d933ab85) at `c907b0342bf339be795a84b562c1ddc4b07f1041`. In [`crates/mythic-audit`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/87cbc334d6ee5f73d9ae72a7e03067d6abf30af0), `Writer::append` returns a checkpoint the host must retain independently. `History::verify` covers only the anchored prefix, `recover` trims only a torn tail and `export` returns up to 256 covered entries. A complete unanchored frame blocks writes. See `src/lib.rs` and run `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history` for provenance, integrity and recovery cases. Preserve the actor and revision links for both the original decision and its amendment. A provider claim, a matching checkpoint or a valid redacted export cannot establish adoption. Both prerequisites are accepted. Implementation still needs a reviewed scope and verification plan.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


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
