# MAP-03: Incrementally reconcile evidence freshness and competing states

## Outcome

The model remains truthful as parallel and external changes arrive.

## Context

A stale diagram must not continue looking like verified current architecture.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: the model remains truthful as parallel and external changes arrive.

## Scope

- Implement dependency-driven invalidation and incremental refresh
- Distinguish proposed, working, tested, integrated, and observed states
- Expose competing branches and analysis backlog

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An edit invalidates affected claims and preserves unaffected evidence
- [ ] **AC-02:** The user can compare a held state with latest state and inspect differences

### Edge cases / unhappy paths

- [ ] **AC-03:** Delayed analysis is labeled stale/pending with its source revision
- [ ] **AC-04:** Conflicting branch observations do not collapse into a nonexistent combined architecture

### Cross-cutting requirements

- [ ] **AC-05:** Every displayed claim identifies the state/revision it describes and whether analysis is current, pending, or stale.
- [ ] **AC-06:** Refresh scheduling observes UX-01 resource budgets and does not stop unrelated agents to make the model appear current.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of MAP-02, RUN-04.

**Outputs:** The model remains truthful as parallel and external changes arrive.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-03.md
- CONTRIBUTING.md
- src/README.md
- docs/development/desktop.md
- docs/alpha/features/MAP-02.md
- crates/mythic-events/README.md
- docs/research/alpha-evaluation/README.md

### Approved design

The maintainer [approved revision 3](conductor://workspace?id=6f843dcd-979e-4c4b-bb8b-19ae66c82964&session=209de9f3-4e74-4064-83a5-13212b9e6a35) on 2027-01-02. Conductor artifact `retry-evidence` (`b6b8c5fb-937f-4967-9b51-e60efd9c0d55`), SHA-256 `bb6653cf37b22b1f70eba489b707f7ffd945f1de69ded428fe3eec0fa7dfebbb`. Approval covers the Dispatch comparison. Native verification remains separate.

- From Changes, compare the held integrated revision against one branch at a time. Show the deadline prediction, affected and unchanged records, the alternative branch and the pending count. Keep the selected claim, revision and status visible above the white inspector. Preserve the underlying link, draft, reading position and focus on return.
- Use aligned 25–26 px desktop rows, a neutral selection with a separate marker and visible keyboard focus. Keep labels and glyphs legible without color. Use `#1B1B1B` for the held line, `oklch(83.7% 0.128 66.29)` for the extended line, `oklch(80.8% 0.114 19.571)` for deletions and `oklch(87.1% 0.15 154.449)` for additions. Pending and stale use orange icons, current uses green.
- Up and Down select evidence, B switches branches, P pins the exact revision and F6 switches panes. Left and Right fold and unfold independent sections. Preserve text editing and composition. Below 640 logical pixels use one pane with a return action. Give icon buttons accessible names and tooltips on focus and hover.
- **Try a change** simulates analysis completion, another edit, missing events, no changes, loading, revocation and reset. On denial remove restricted content, pins, derived details and controls from the screen and accessibility tree. **Check access** restores only freshly authorized sample content.

### Owned deliverables

- Declare the GPUI-independent comparison in `crates/mythic-core/src/architecture.rs`. Implement it and its bounded synthetic histories in `crates/mythic-core/src/architecture/freshness.rs` and optional `freshness/` submodules. Test incremental results against an independent full recomputation in `crates/mythic-core/tests/freshness.rs`.
- Exercise the same comparison with RUN-04 in `crates/mythic-events/tests/freshness.rs` using the existing core dev-dependency. Leave the journal, fixtures, manifests and stream tests unchanged.
- Extend `crates/mythic-desktop/src/host/architecture/links.rs` and its `links/` modules. Test in place or in `crates/mythic-desktop/tests/freshness.rs`. Record AC-01 through AC-06, revisions, workloads and platform limits in `docs/development/desktop.md`.

### Startup steps

- After the reviewed scope lands on main and issue #43 and Project status match, claim MAP-03 on current main. Record HEAD and compare the prerequisite trees with planning baseline `c58aeba5c55f6efe38dc0aba575345b3da4bdde2`. Resolve drift before edits.
- Start with `architecture::links::Sample::current`, `Links::inspection` and `inspection::Inspection::advance` in core. Trace `Trace::key` and `Trace::render` in the desktop. Preserve the held target independently of branch progress. Track dependencies by exact source and claim revisions, including corrections. Invalidate only affected dependents. Recheck the branch, source, inspection generation and access after waits and before publishing.
- Read `Snapshot::point` in `crates/mythic-events/src/view.rs` and the held inspection test in `tests/stream.rs`. A lifecycle event alone says nothing about a source edit, test or deployment. Pair verified points with explicit synthetic facts by full identity. Recover skipped cursors in order. Keep an unverifiable suffix unknown. Bound memory and concurrent work, coalesce only derived updates and surface overflow. Keep blocking work off the UI thread.

### Behavior examples

- Hold `main r2`. With a one-hour limit and a 09:45 retry, the 09:00 job would expire at 10:00. Working `retry r4` suggests 10:45. Show pending analysis and the stale passing test from `retry r3`. Finishing analysis leaves the test stale. The decision 31 r2, proposal 33 r1 and observed transfer 28 r1 stay current in their own contexts.
- Switch to `keep-time r3`. Its 10:00 test applies only there. Return to `retry`, edit to r5 and deliver the r4 analysis last. Reject it even after navigating away and back. Preserve both branch histories in either delivery order. Event 7 proves only a transfer.
- Retry an exact event without duplicating work. Reject a divergent copy in either order. Replay a skipped cursor from the verified prefix. If history is missing, retain the held point, show incomplete history and require verified replay to recover. Revoke access during refresh and reject late results.

### Verification commands and procedures

- In Bash or Zsh run `git rev-parse HEAD:crates/{mythic-core,mythic-desktop,mythic-events}` and match the three trees below. Run both prerequisite test commands before editing.
- After implementation require exit 0 from `cargo fmt --all -- --check`, `cargo check --workspace --locked --all-targets`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo build --workspace --locked`, `cargo test --workspace --locked` and `cargo test --manifest-path crates/mythic-events/Cargo.toml --locked --test stream --test freshness`. Compare incremental results after each prefix against full recomputation. Exercise parallel histories, conflicts, delayed results, cancellation, capacity, denial and recovery deterministically.
- Run `cargo run --release --locked -p mythic-desktop -- --architecture` on macOS Metal, Linux X11 and Wayland. From Dispatch expiry open Changes and compare the examples. Check focus, keyboard shortcuts, screen reader output, Unicode and IME drafts on return, both layouts and 1× and 2× scaling. Verify the no-flag cancellation replay separately.
- For AC-06 repeat identical RUN-04 bursts with and without comparison in release mode on the same machine. Record completions per second, queue depth, event rate and RSS each second for ten minutes after warmup. Capture at least 1,000 input and frame samples under load. Compare with the [provisional UX-01 budgets](../../research/alpha-evaluation/README.md#predeclared-provisional-budgets). Report stalls, gaps and unmeasured targets explicitly. A sample replay cannot establish live provider throughput.

### Prerequisite artifacts

- The maintainer [accepted MAP-02](conductor://workspace?id=648870a4-f91d-4aa2-ad23-3f3a76055535&session=e9196192-8d93-44d5-ab50-23e318b92b54) for the fixed Dispatch sample with the [documented platform limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/eeaedcc929ba6a436a28a0be4befdfc9c363f4fe). See the [core links and tests](https://api.github.com/repos/panoptes-ai/mythic/git/trees/9de7b7e1f0390281a3b502272752a19ea2c9ad88) and [native inspector](https://api.github.com/repos/panoptes-ai/mythic/git/trees/99acb91ed6abf895d89bbd7e767403bfa6df3c16). In `architecture::links`, preserve each `Link`, both exact endpoints and the correction revision. Links 60 r1 and 65 r1 share decision 31 r2 across changes 40 r2 and 41 r1. Keep 7 r1 and 33 r1 in conflict, 34 r3 superseded and 42 r1 unexplained. Revisit, reload and revocation invalidate old inspections. Reject divergent copies of one revision in either order. A missing reference and unavailable evidence are different gaps. Run `cargo test --locked -p mythic-core --test decision_links`.
- RUN-04 received [user acceptance](conductor://workspace?id=519a669c-9376-48ef-8a63-5f61ac16ac62&session=5ab36bde-a8b1-47d6-a0f1-b37a56d3cc86) for the [headless stream and evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/89a69fa44b4cc3c9de0e4860793834658b7ec53f) at `89a69fa44b4cc3c9de0e4860793834658b7ec53f`. Read `Replay::open` and `inspect_prefix` in `crates/mythic-events/src/journal.rs`. Bind each event to its history, sequence, task, operation revision and record. Keep the inspected point fixed as current support advances. Recover skipped view cursors from the verified prefix. Preserve unknown suffixes and reject stale lookup generations. Run `cargo test --manifest-path crates/mythic-events/Cargo.toml --locked --test stream`. The 17 regular cases use a fake adapter and in-memory checkpoint holders. The Linux disk-full test requires a separate 8 KiB tmpfs.

### Decision authority

Use the fixed Dispatch sample and window-local comparison only. Choose internal types, indexes and bounded refresh scheduling. Use the existing RUN-04 fake adapter in disposable tests. No new dependencies, project access, persistent storage, provider calls, changes to execution or authority, portable schema changes or edits to predecessor contracts. A comparison cannot adopt a decision or merge a branch.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Reserve `handoffs` before updating all five successors with accepted revisions, fixtures and remaining blockers. Give ACT-03 the stale verification cases, CFG-03 the held evidence and gaps, REL-01 the workload and measurements, ACT-04 the conflict and late-result rules and ACT-06 the separate branch identities. Keep each successor blocked pending its own review.

Direct successors: ACT-03, CFG-03, REL-01, ACT-04, ACT-06

## Verification

- Replay parallel source events and verify freshness against a full recomputation
- Test stale results arriving after newer analysis and ensure they cannot replace it
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Unbounded real-time guarantees or assuming tested means deployed.

## Linked dependencies

- [MAP-02](MAP-02.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-04](RUN-04.md) — must satisfy its relevant contract before this feature is Ready.
