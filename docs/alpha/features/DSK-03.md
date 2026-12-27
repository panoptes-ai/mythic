# DSK-03: Provide text interaction, keyboard access, and accessible semantics

## Outcome

The core experience is operable with keyboard and assistive technology and supports normal text workflows.

## Context

Custom rendering cannot assume platform widgets supply input and accessibility behavior.

Epic: [DSK](../epics/DSK/README.md). Release: [Alpha](../README.md).

## Moat contribution

Human judgment and retained understanding remain connected to the actual product rather than disposable agent transcripts. This feature contributes by delivering: the core experience is operable with keyboard and assistive technology and supports normal text workflows.

## Scope

- Implement focus traversal, shortcuts, selection/copy/paste, IME, and accessible names/states
- Document tested platform accessibility paths
- Support scaling and contrast settings

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Core inspection and editing paths are keyboard operable with visible focus
- [ ] **AC-02:** Text entry handles composition and selection without corrupting Unicode

### Edge cases / unhappy paths

- [ ] **AC-03:** Focus survives view updates and returns predictably after dismissing transient UI
- [ ] **AC-04:** Unsupported assistive-technology combinations are disclosed with a fallback and tracked blocker

### Cross-cutting requirements

- [ ] **AC-05:** Accessible names/states reflect current selection and pending/error state; focus order does not depend on mouse hover.
- [ ] **AC-06:** Text copied from a view preserves intended content and never includes hidden credentials or unrelated private records.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of DSK-01, UX-03.

**Outputs:** The core experience is operable with keyboard and assistive technology and supports normal text workflows.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/DSK/README.md
- docs/alpha/features/DSK-03.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Review native keyboard, text composition and accessibility coverage on macOS and Linux.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- DSK-01: The workspace user accepted the [desktop foundation](https://github.com/panoptes-ai/mythic/tree/2c982d1fb24cd19c525e8161d18a0365dde8a85d) at `2c982d1fb24cd19c525e8161d18a0365dde8a85d` on 2026-12-12. [Rust 1.100.1 and GPUI 0.3.0](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/Cargo.toml) were tested on macOS Metal and software-rendered Linux X11 and Wayland. Physical Linux GPU verification remains with REL-04. Inspect [FoundationView](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/crates/mythic-desktop/src/host.rs) with `cargo run -p mythic-desktop --locked`. Check focus and Cmd-W or Ctrl-W. The static heading and label leave editable input and assistive technology verification open.
- UX-03 received maintainer approval for the [provisional direction](../../research/interaction-decision/README.md#provisional-choices) only. The [decision and review evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/b58d527091ea7710843fd57efcf42aee7ae2d976) at `b58d527091ea7710843fd57efcf42aee7ae2d976` leave the proposed change view and application UI open. Use EX-3 and EX-4 for resuming direct editing and keyboard return. Replay compare-c.txt in UX-02. Keep focus on U until explicit return to the E2 heading for a1 with b1 selected. Native focus, composition and assistive technology remain untested.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: ACT-01, CFG-01, CFG-02, ACT-06, MAP-08, ACT-07

## Verification

- Exercise keyboard-only, IME, scaling, and screen-reader cases on the declared OS matrix
- Retain reproducible checks and results for the primary alpha journey
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Claiming universal assistive-technology support without testing.

## Linked dependencies

- [DSK-01](DSK-01.md) — must satisfy its relevant contract before this feature is Ready.
- [UX-03](UX-03.md) — must satisfy its relevant contract before this feature is Ready.
