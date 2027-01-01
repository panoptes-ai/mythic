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

**Ownership:** Own the native input and accessibility changes, tests and platform evidence listed below. Preserve the accepted inspection model and fixed replay.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/DSK/README.md
- docs/alpha/features/DSK-03.md
- CONTRIBUTING.md
- src/README.md
- docs/development/desktop.md
- docs/alpha/developer-experience.md
- docs/research/interaction-decision/README.md
- docs/research/interaction-concepts/recordings/compare-c.txt

### Approved input design

The maintainer [approved Workbench input revision 1](conductor://workspace?id=93eed60d-ca24-41da-8037-5606c9632753&session=87770b53-1133-4c7f-ae34-aff90c4569ba) for visible focus, keyboard traversal and return, text selection, higher contrast, draft feedback and read-only evidence behavior. Conductor artifact `30fced00-e0c0-4b36-bc95-12803f5c61c4`, SHA-256 `f0f32c35a30a5eb6bbe28a62c0da1dce0a01c44caec1799016f5d0ddded9b89a`, uses lines 434–466 and a simulated lookup. Preserve the [accepted native layout](../../development/desktop.md#inspect-a-cancellation-dsk-02), full navigation and responsive panes. The maintainer accepted the [native implementation](https://api.github.com/repos/panoptes-ai/mythic/git/trees/a293f89312e227b4c367d84160cd5998318a6db1) and confirmed completing the platform checks. See the [observations and support limits](../../development/desktop.md#dsk-03-verification).

### Owned deliverables

- In `crates/mythic-desktop/src/host.rs`, start at `FoundationView::key`, action routing and shared controls. In `src/host/`, own `field.rs` for selection and native input, `panels.rs` for dialog return and evidence, and `workspace.rs`, `editor.rs` and `inspector.rs` for traversal, contrast and accessible states.
- Add focused tests alongside those modules or under `crates/mythic-desktop/tests/`. Limit changes to `crates/mythic-desktop/Cargo.toml` and Cargo-generated `Cargo.lock` to direct use of the already locked `unicode-segmentation` if needed after dependency review.
- Record AC-01 through AC-06 results, fallback steps and remaining platform blockers in `docs/development/desktop.md`.

### Startup steps

- After Ready review, claim DSK-03 and record HEAD. Compare with planning baseline `6bd2d9f12bc356be2b6f95e98c6a91d64f297dd3`. The [current host](https://github.com/panoptes-ai/mythic/tree/9c182953e26c8d1fc9376bb343d6122d649ffebc/crates/mythic-desktop/src) supersedes the static DSK-01 window. Check the [platform observations](../../development/desktop.md#platform-observations), including the unresolved short input on X11.
- Replay the focus sequence in `compare-c.txt` against UX-03 EX-4 and use EX-3 for draft continuity. Keep delegation and the retry scenario outside the native replay. Inspect GPUI 0.3.0 examples `input.rs` and `a11y.rs` and the platform handlers. Trace `Field::replace`, `move_cursor`, `EntityInputHandler`, `open`, `close` and `brief`. Distinguish UTF-16 input ranges, UTF-8 byte offsets and user-perceived characters. Validate active field identity before applying edits or copying a selection.

### Behavior examples

- At the Access revoked checkpoint, move between source and inspector with F6. Tab between groups and use arrows within them. Changing Parent exit to Verified exit changes only the proposed label. The child remains present at `revocation.rs:456`. Focus stays visible without hover.
- Edit a follow-up, select part of a line, dismiss, switch proposals and resume. Restore selection, scroll and original base. Keep focus in the dialog until dismissal, then return to its caller. A removed target must leave an explained route to its parent. A late lookup must never replace a newer result or steal focus.
- An empty draft cannot be kept. At 1,199 UTF-16 units, inserting a two-unit emoji without a selection must leave the draft and selection intact. Replacing a selected unit with that emoji can succeed. In Evidence, select only the tested revision and copy it. Cut and paste cannot edit the recording.

### Verification commands and procedures

- Before edits run `git diff --exit-code 9c182953e26c8d1fc9376bb343d6122d649ffebc HEAD -- Cargo.toml Cargo.lock rust-toolchain.toml crates/mythic-core crates/mythic-desktop` and `git rev-parse HEAD:docs/research/interaction-decision`. Expect no diff and the UX-03 tree below. Reconcile drift before proceeding.
- Run `cargo fmt --all -- --check`, `cargo check --workspace --locked --all-targets`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo build --workspace --locked` and `cargo test --workspace --locked`. Require exit 0. Include reversed and invalid ranges, stale input after closing a panel, over-limit replacement and the existing EX-4 return test.
- Use a graphical macOS session with VoiceOver and Japanese input and graphical Linux sessions with Orca and a Japanese input method on both X11 and Wayland. Arrange a separate test desktop for any unavailable combination. Keep completion blocked on missing evidence. Software rendering alone cannot establish hardware support.
- AC-01 and AC-03. Run `cargo run --release -p mythic-desktop --locked` on macOS Metal and Linux X11 and Wayland. Repeat the [inspection steps](../../development/desktop.md#inspect-a-cancellation-dsk-02) keyboard-only at 1× and 2× and with higher contrast. Tab and reverse Tab through dialogs, resize across 760 logical pixels, then dismiss. Repeat during `cargo run --release -p mythic-desktop --locked -- --measure-held`. Check focus, selection, pinned source and keyboard exit.
- AC-02. With a real IME, compose, change, cancel and commit 東京 in both Jump and Draft. Candidate keys must stay with the IME. Exercise combining accents, joined emoji, backward selection and multiline paste. Verify exact text and caret after an update and retry at the 100 and 1,200 UTF-16 unit limits respectively. Retain failed trials.
- AC-04 and AC-05. With VoiceOver on macOS and Orca on each Linux backend, inspect names, roles, states and actions. Confirm the selected checkpoint, disabled Keep, read-only evidence, pending lookup, unavailable function and recovery are conveyed without focus theft. Record versions and actual announcements using synthetic data. For each unsupported path give a tested alternative and linked blocker. Keep missing evidence open.
- AC-06. In an isolated session use distinct synthetic markers for the draft and unrelated content. Check the clipboard remains unchanged on selection alone. After explicit copy compare exact selected text with the fixed recording, excluding both markers and simulated results. Verify no stale copy after dismissal and no draft after restart. Never inspect a personal clipboard.

### Prerequisite artifacts

- DSK-01: The workspace user accepted the [desktop foundation](https://github.com/panoptes-ai/mythic/tree/2c982d1fb24cd19c525e8161d18a0365dde8a85d) at `2c982d1fb24cd19c525e8161d18a0365dde8a85d` on 2026-12-12. [Rust 1.100.1 and GPUI 0.3.0](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/Cargo.toml) were tested on macOS Metal and software-rendered Linux X11 and Wayland. Physical Linux GPU verification remains with REL-04. Inspect [FoundationView](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/crates/mythic-desktop/src/host.rs) with `cargo run -p mythic-desktop --locked`. Check focus and Cmd-W or Ctrl-W. The static heading and label leave editable input and assistive technology verification open.
- UX-03 received maintainer approval for the [provisional direction](../../research/interaction-decision/README.md#provisional-choices) only. The [decision and review evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/b58d527091ea7710843fd57efcf42aee7ae2d976) at `b58d527091ea7710843fd57efcf42aee7ae2d976` leave the proposed change view and application UI open. Use EX-3 and EX-4 for resuming direct editing and keyboard return. Replay compare-c.txt in UX-02. Keep focus on U until explicit return to the E2 heading for a1 with b1 selected. Native focus, composition and assistive technology remain untested.

### Decision authority

Keep text window-local. Only explicit user actions may read or write clipboard text. Treat pasted content as data. No persistence, automatic export, shell execution, provider access or changes to authority, the recording, GPUI pins or core model. Material design departures require renewed approval.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Reserve `handoffs` separately. Give ACT-01 and ACT-07 the accepted editing, composition and return behavior, CFG-01 and CFG-02 the keyboard, contrast and platform matrix, and ACT-06 and MAP-08 the focus, selection and accessible state checks. Link exact revisions, fallback limits and remaining blockers in all six handoffs without promoting them.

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
