# DSK-02: Implement responsive model-to-view updates and navigation primitives

## Outcome

The selected experience remains responsive while background state changes arrive.

## Context

A live representation must not force human attention to match every agent event.

Epic: [DSK](../epics/DSK/README.md). Release: [Alpha](../README.md).

## Moat contribution

Human judgment and retained understanding remain connected to the actual product rather than disposable agent transcripts. This feature contributes by delivering: the selected experience remains responsive while background state changes arrive.

## Scope

- Implement selected navigation, selection, and stable-context primitives
- Separate background processing from UI updates with bounded queues
- Support inspecting a pinned revision while latest state advances

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Selection and inspected revision remain stable during unrelated updates
- [ ] **AC-02:** Returning to current state reveals changes since the inspected version

### Edge cases / unhappy paths

- [ ] **AC-03:** Event bursts coalesce derived rendering without dropping authoritative records
- [ ] **AC-04:** A removed or changed object is explained without silently selecting a different identity

### Cross-cutting requirements

- [ ] **AC-05:** Rendering shows inspected and current revisions explicitly; a displayed relationship cannot silently switch its evidence revision.
- [ ] **AC-06:** Input latency, queue bounds, and retained-event completeness are measured against UX-01 budgets under event bursts.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of DSK-01, UX-03.

**Outputs:** The selected experience remains responsive while background state changes arrive.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/DSK/README.md
- docs/alpha/features/DSK-02.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Review the navigation and update scope, including the native event workload and resource budgets.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- DSK-01: The workspace user accepted the [desktop foundation](https://github.com/panoptes-ai/mythic/tree/2c982d1fb24cd19c525e8161d18a0365dde8a85d) at `2c982d1fb24cd19c525e8161d18a0365dde8a85d` on 2026-12-12. [Rust 1.100.1 and GPUI 0.3.0](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/Cargo.toml) were tested on macOS Metal and software-rendered Linux X11 and Wayland. Physical Linux GPU verification remains with REL-04. Start with [FoundationView](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/crates/mythic-desktop/src/host.rs) and the [headless core](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/crates/mythic-core/src/lib.rs). Run `cargo check --workspace --locked` and `cargo test -p mythic-core --locked`.
- UX-03 received maintainer approval for the [provisional direction](../../research/interaction-decision/README.md#provisional-choices) only. The [decision and review evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/b58d527091ea7710843fd57efcf42aee7ae2d976) at `b58d527091ea7710843fd57efcf42aee7ae2d976` leave the proposed change view and application UI open. Use EX-1, EX-2 and EX-4 to hold the selected case and its evidence through edits and bursts. Keep the latest state discoverable. Check removal, precise return, freshness and performance separately.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: RUN-04, REL-01

## Verification

- Replay a deterministic event burst while recording input latency and queue growth
- Test revision switching and selected-object deletion against UX-03 examples
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

A prescribed canvas or requiring users to pause agents to inspect state.

## Linked dependencies

- [DSK-01](DSK-01.md) — must satisfy its relevant contract before this feature is Ready.
- [UX-03](UX-03.md) — must satisfy its relevant contract before this feature is Ready.
