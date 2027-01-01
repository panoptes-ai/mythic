# MAP-08: Inspect, author, and correct semantic architecture relationships

## Outcome

The user can navigate and reshape an evidence-backed architecture explanation without losing corrections during refresh.

## Context

The human-authored model must survive analysis updates; this UI/editor responsibility is distinct from discovery and storage.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools.

## Scope

- Implement relationship inspection, concern navigation, grouping, correction, and candidate acceptance
- Record edit provenance and use existing schema/refresh contracts
- Expose revisions and unknowns in the selected UX

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A user traces a concern across behavior, application, system boundary, and source anchors
- [ ] **AC-02:** A correction preserves the previous interpretation and evidence while distinguishing human intent from observed behavior
- [ ] **AC-03:** User-authored groupings survive refresh unless their anchors become invalid, in which case they are flagged

### Edge cases / unhappy paths

- [ ] **AC-04:** New agent proposals cannot silently overwrite accepted human corrections
- [ ] **AC-05:** A renamed or missing anchor retains a visible unresolved reference
- [ ] **AC-06:** Unavailable source content remains inspectably unavailable rather than replaced with generated text

### Cross-cutting requirements

- [ ] **AC-07:** Keyboard operation and accessible relationship names are covered by DSK-03 integration checks
- [ ] **AC-08:** No UI edit grants execution permission or marks a proposed change implemented

## Delivery boundary

**Inputs:** Accepted, versioned outputs of MAP-05, MAP-07, UX-03, DSK-03.

**Outputs:** The user can navigate and reshape an evidence-backed architecture explanation without losing corrections during refresh.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-08.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Review correction and refresh behavior before opening a factory scope.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- MAP-05 received [user acceptance](conductor://workspace?id=e492ca49-5a93-4679-8b56-e1e679f4205a&session=b82003ac-f0c0-4214-b48e-e3a2e59e25fa) at `059fd714286a75c42ea44bc3e37d933c9aac9db3` for [semantic relationships v1](https://api.github.com/repos/panoptes-ai/mythic/git/trees/06bc9f59db7b49ddbfc8a9914b9141d18476a2ca). Use [Context::validate](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/2aa75ca9f018231db45653a48611b47f66a34978) with the matching report and v0 snapshot. Inspect [competing interpretations](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/7f83eb42cf0247c58000c4850d746d1717ef2c48) alongside [v0 records](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/d2f353a8926ef1fca41f5dfe42690a8ce58d5463). Retain proposal 23, competitor 24, correction 25 and revision 2 of 23. Preserve the inspection revision through refresh. `View::Historical` requires the original approved evidence. Run `cargo test --manifest-path crates/mythic-relationships/Cargo.toml --locked --test relationships` for [23 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/88c693a5e706c55ac6f9c7f08424fe0179b85098) on macOS and Linux.
- MAP-07 received [user acceptance](conductor://workspace?id=42cd79e6-c66a-4479-8d9c-a099159dfa17&session=81dc5150-f289-4283-ae58-fb39fe7cfb38) at `2533c4d90bfe08d61312f5ee734a04e8d3b54008` for the [headless analysis library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ed9ecd114071ae101d76467ab090ad2378aeed56). See [Analysis::draft and Draft::validate](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/de237af3cdf1ceb5f078745461f7645dc430e658) and the [rules and limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/f832a5a08bee46ef6cfdf9642202d499ef9fcf25). Run `cargo test --manifest-path crates/mythic-analysis/Cargo.toml --locked --test analysis` for [22 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/02f026bf8436346437e0406435916214797c517b) on macOS and Linux. Preserve competing owners and distinguish unmapped cues, skipped files and unsupported syntax. Recheck authority and rescan after waits. Withhold stale or unknown results. Correction and adoption remain separate actions.
- UX-03 received maintainer approval for the [provisional direction](../../research/interaction-decision/README.md#provisional-choices) only. The [decision and review evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/b58d527091ea7710843fd57efcf42aee7ae2d976) at `b58d527091ea7710843fd57efcf42aee7ae2d976` leave the proposed change view and application UI open. Use EX-1 through EX-3 for tracing claims to source and back. Distinguish responsibility, data flow and authority. Test correction of a disputed relationship and removal of its anchor without rebinding evidence.
- The maintainer [accepted](conductor://workspace?id=93eed60d-ca24-41da-8037-5606c9632753&session=87770b53-1133-4c7f-ae34-aff90c4569ba) the [DSK-03 desktop](https://api.github.com/repos/panoptes-ai/mythic/git/trees/a293f89312e227b4c367d84160cd5998318a6db1). Inspect `src/host/editor.rs`, `src/host/inspector.rs` and `src/host/panels.rs` for selected names, lookup status and error recovery. Verify focus and the inspected revision survive a late result. Test actual announcements separately from AT-SPI state. See [platform limits and recovery](../../development/desktop.md#platform-limits-and-recovery).

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: MAP-02, REL-03, MAP-06

## Verification

- Use accepted UX examples to navigate, group, correct, reload, and refresh a fixture
- Exercise changed/missing anchors and conflicting incoming proposals
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Implementing analyzers, the core relation schema, or executing architectural edits.

## Linked dependencies

- [MAP-05](MAP-05.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-07](MAP-07.md) — must satisfy its relevant contract before this feature is Ready.
- [UX-03](UX-03.md) — must satisfy its relevant contract before this feature is Ready.
- [DSK-03](DSK-03.md) — must satisfy its relevant contract before this feature is Ready.
