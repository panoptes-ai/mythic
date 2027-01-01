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

**Ownership:** Own the native architecture inspector and its window-local model, tests and evidence. Preserve the accepted relationship contracts and cancellation replay.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-08.md
- CONTRIBUTING.md
- src/README.md
- docs/development/desktop.md
- docs/research/interaction-decision/README.md
- crates/mythic-relationships/README.md
- crates/mythic-analysis/README.md

### Approved design

The maintainer [approved revision 3 for implementation](conductor://workspace?id=24f1d29f-e02e-4af1-a0d7-b16031a5f313&session=35d52d77-bc5b-474a-98c9-77700d04af4d) on 2027-01-01. Conductor artifact `41631a01-2132-403d-980b-73cd279f79c2`, SHA-256 `a48c49d4abc14e0c6b82496c05c6cd062e674824d5ee216bc3a066c0ba96fceb`, asks “Where do jobs wait?” Keep the Dispatch map, compact inspector, collapsible evidence and related items, search, history, one-step pinning, optional list naming, separate suggestion and acceptance, undo and simulated changes. Below 761 logical pixels, show one pane at a time with a return path. Material departures require renewed approval.

The maintainer [accepted the native preview](conductor://workspace?id=24f1d29f-e02e-4af1-a0d7-b16031a5f313&session=35d52d77-bc5b-474a-98c9-77700d04af4d) at desktop tree [`75c600ece919c7cde4b17905861909723afab4f2`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/75c600ece919c7cde4b17905861909723afab4f2) and core tree [`0a2ace6c6de5b68a59d85beb61b5e1d5719720a0`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/0a2ace6c6de5b68a59d85beb61b5e1d5719720a0). The [verification record](../../development/desktop.md#map-08-verification) distinguishes tested keyboard and accessibility behavior from the remaining platform checks.

### Owned deliverables

- In `crates/mythic-core/src/lib.rs`, expose a GPUI-independent `architecture.rs` and optional `architecture/` submodules for the checked fixture, revision-bound navigation, corrections and refresh. Test alongside them or in `crates/mythic-core/tests/architecture.rs`. Limit `crates/mythic-core/Cargo.toml` and Cargo-generated `Cargo.lock` changes to the accepted local libraries and already locked dependencies needed for the fixture and its checks.
- In `crates/mythic-desktop/src/host.rs`, route `--architecture` to native `host/architecture.rs` and optional `host/architecture/` modules. Share existing input and icons through `host/field.rs` and `host/icons.rs`. Keep tests beside the code or in `crates/mythic-desktop/tests/architecture.rs`. Preserve default startup, the recording and the measurement modes.
- Document the launch, input, evidence limits and AC-01 through AC-08 results in `docs/development/desktop.md`.

### Startup steps

- Claim MAP-08 from accepted main after Ready review. Record HEAD and compare the four trees below to the planning baseline `4c0e8e9b9db5ef3cec1375f3c3fbf89542f33770`. Stop on unexplained drift.
- Start with `crates/mythic-relationships/tests/relationships.rs` and its sibling `fixtures/`. Bind the exact records, statements, source spans and synthetic observation. Check the projection against `Context::validate` and `Checked::assertions`. Keep a pin on an exact revision distinct from an architectural assertion. Follow MAP-07 proposal rules. Never infer a decision or an observed call from an include.
- Trace desktop `host::run`, `FoundationView::key`, `Field` and the focus return in `host/panels.rs`. Prepare data outside render. Bound inputs and history, recheck the inspection and access after waits, and discard late results without taking focus.

### Behavior examples

- Follow Gateway through Relay to Dispatch. The header include suggests a connection. Event 7 shows one transfer. Review 12 supports Spool as the queue owner and names Relay for expiry. Return from the source to the same inspected revision.
- Pin 23 r1 and 25 r1. Suggest Relay with a reason. Cancel acceptance, then explicitly accept and undo. Preserve the original, the competing suggestion 24, supersession 23 r2 and the attributed edit. Reload the fixture within the same window and add a competing suggestion. Neither may replace a human choice.
- Rename `north/queue.h` in the simulation. Flag the pin and retain the unresolved path even if the new file has identical bytes. Historical inspection requires the original approved bytes. Denial hides even prior excerpts. Restore access and revalidate before showing them again.

### Verification commands and procedures

- Run `git rev-parse HEAD:crates/mythic-relationships HEAD:crates/mythic-analysis HEAD:docs/research/interaction-decision HEAD:crates/mythic-desktop` before edits. Compare in prerequisite order. Run both locked suites below.
- Run `cargo fmt --all -- --check`, `cargo check --workspace --locked --all-targets`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo build --workspace --locked`, `cargo test --workspace --locked` from the root. Require exit 0. Include tests for replay, missing or redacted evidence, wrong revisions, conflicting updates, stale delivery, invalid input and undo.
- After implementation, run `cargo run --release --locked -p mythic-desktop -- --architecture`. Repeat the examples on macOS Metal and Linux X11 and Wayland. Check Tab, arrows, F6, Escape, search and history across the pane breakpoint, at 1× and 2× and with higher contrast. Verify Japanese composition, Unicode selection, focus return and actual VoiceOver or Orca names, states and actions. Keep untested combinations open.
- Run `cargo run --release --locked -p mythic-desktop` and repeat the cancellation inspection and input checks in the desktop guide. Reopen the architecture view after restart. No private notes or pins should persist. Confirm no code, provider, permission or project changes follow from any action.

### Prerequisite artifacts

- MAP-05 received [user acceptance](conductor://workspace?id=e492ca49-5a93-4679-8b56-e1e679f4205a&session=b82003ac-f0c0-4214-b48e-e3a2e59e25fa) at `059fd714286a75c42ea44bc3e37d933c9aac9db3` for [semantic relationships v1](https://api.github.com/repos/panoptes-ai/mythic/git/trees/06bc9f59db7b49ddbfc8a9914b9141d18476a2ca). Use [Context::validate](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/2aa75ca9f018231db45653a48611b47f66a34978) with the matching report and v0 snapshot. Inspect [competing interpretations](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/7f83eb42cf0247c58000c4850d746d1717ef2c48) alongside [v0 records](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/d2f353a8926ef1fca41f5dfe42690a8ce58d5463). Retain proposal 23, competitor 24, correction 25 and revision 2 of 23. Preserve the inspection revision through refresh. `View::Historical` requires the original approved evidence. Run `cargo test --manifest-path crates/mythic-relationships/Cargo.toml --locked --test relationships` for [23 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/88c693a5e706c55ac6f9c7f08424fe0179b85098) on macOS and Linux.
- MAP-07 received [user acceptance](conductor://workspace?id=42cd79e6-c66a-4479-8d9c-a099159dfa17&session=81dc5150-f289-4283-ae58-fb39fe7cfb38) at `2533c4d90bfe08d61312f5ee734a04e8d3b54008` for the [headless analysis library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ed9ecd114071ae101d76467ab090ad2378aeed56). See [Analysis::draft and Draft::validate](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/de237af3cdf1ceb5f078745461f7645dc430e658) and the [rules and limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/f832a5a08bee46ef6cfdf9642202d499ef9fcf25). Run `cargo test --manifest-path crates/mythic-analysis/Cargo.toml --locked --test analysis` for [22 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/02f026bf8436346437e0406435916214797c517b) on macOS and Linux. Preserve competing owners and distinguish unmapped cues, skipped files and unsupported syntax. Recheck authority and rescan after waits. Withhold stale or unknown results. Correction and adoption remain separate actions.
- UX-03 received maintainer approval for the [provisional direction](../../research/interaction-decision/README.md#provisional-choices) only. The [decision and review evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/b58d527091ea7710843fd57efcf42aee7ae2d976) at `b58d527091ea7710843fd57efcf42aee7ae2d976` leave the proposed change view and application UI open. Use EX-1 through EX-3 for tracing claims to source and back. Distinguish responsibility, data flow and authority. Test correction of a disputed relationship and removal of its anchor without rebinding evidence.
- The maintainer [accepted](conductor://workspace?id=93eed60d-ca24-41da-8037-5606c9632753&session=87770b53-1133-4c7f-ae34-aff90c4569ba) the [DSK-03 desktop](https://api.github.com/repos/panoptes-ai/mythic/git/trees/a293f89312e227b4c367d84160cd5998318a6db1). Inspect `src/host/editor.rs`, `src/host/inspector.rs` and `src/host/panels.rs` for selected names, lookup status and error recovery. Verify focus and the inspected revision survive a late result. Test actual announcements separately from AT-SPI state. See [platform limits and recovery](../../development/desktop.md#platform-limits-and-recovery).

### Decision authority

Use only the fixed sample and explicit preview actions. Keep proposals, their provenance, acceptance, pins and undo in memory for the window. Reloading the fixture preserves them. Closing the window discards them. No external project reads, automatic clipboard use, export, shell or provider actions, live analysis, execution grants, schema changes or GPUI upgrades. Keep unavailable evidence explicit.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Reserve `handoffs` separately. Give MAP-02 the accepted revision and correction history, MAP-06 the exact distinction between inferred and observed flow and REL-03 the keyboard and refresh checks. Pin the accepted artifacts and outstanding limits for all three without promoting them.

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
