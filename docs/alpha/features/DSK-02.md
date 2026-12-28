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

**Ownership:** Own the inspection model, native replay and desktop evidence in the paths below. Keep the existing toolchain and GPUI pins. RUN-04 owns durable events. DSK-03 owns general text and accessibility primitives.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/DSK/README.md
- docs/alpha/features/DSK-02.md
- CONTRIBUTING.md
- src/README.md
- docs/development/desktop.md
- docs/research/interaction-decision/README.md
- docs/research/alpha-evaluation/README.md
- crates/mythic-revocation/README.md

### Approved experience

The maintainer [approved Mythic Workbench revision 5 and accepted its native implementation](conductor://workspace?id=e6383bd4-94de-407d-98cb-3a3555b76a2b&session=ba4423a7-fd77-4d61-bbf4-f91c1631fe61). Conductor artifact `7760d6fd-8921-40dd-80f9-acad32c3b961`, SHA-256 `03ff2a79d638508359e42e27ffa536538011b17b7569a02c7a05d85fa22671bf`, replaces [agent-review revision 3](../prototypes/agent-review-v3.html). Approval covers the light native workbench, keyboard navigation and history, cancellation replay, linked source, recorded output, proposed label comparison, simulated edit, selectable evidence and in-memory draft. See the [desktop guide](../../development/desktop.md#dsk-02-verification) for accepted trees, measurements and platform limits. Material departures require a new rendered artifact and approval.

### Owned deliverables

- Keep revision identity, selection, return targets and bounded replay independent of GPUI in `crates/mythic-core/src/` with headless cases in `crates/mythic-core/tests/`.
- Start at `FoundationView` in `crates/mythic-desktop/src/host.rs`. Own `crates/mythic-desktop/src/` and `crates/mythic-desktop/tests/`. Use `crates/mythic-desktop/Cargo.toml` and Cargo-generated `Cargo.lock` only to link the local core. Preserve startup diagnostics and keyboard exit.
- Record reproduction, platform limits, workload and AC-01 through AC-06 results in `docs/development/desktop.md`.

### Startup steps

- Claim DSK-02 on main containing this packet. Record HEAD. Compare the accepted trees below and the [replay inputs](https://github.com/panoptes-ai/mythic/tree/45dfad242b47992bb64f2c3cf4f8c64916837e41/crates/mythic-revocation) with planning revision `45dfad242b47992bb64f2c3cf4f8c64916837e41`. Resolve drift before using the recorded assertions.
- Use only the reviewed revocation fixture. Distinguish the introducing change `375677b` from the recorded run at `45dfad2` on macOS arm64. The 18 passing tests cover controlled helpers and local Git. The proposed UI labels and simulated edit are untested by that run.
- Bind each result to its case, source revision, evidence and replay generation. Reject late results. Process bursts off the UI thread. Retain ordered input independently of rendering, coalesce only derived snapshots and own worker shutdown through window close. Render visible lines from prepared state.

### Behavior examples

- Select Access revoked. The parent exited, the child remains and escalation was denied. Compare Parent exit with Verified exit. Only the proposed label changes. Fresh permission and independent observation precede verified exit.
- Step with the arrow keys. Follow `tests/revocation.rs:455` to `src/lib.rs:379`, pin the source, switch scenarios and return from task isolation. Preserve the selected moment, position, focus and draft. Jump to a symbol or line and inspect recorded output in the resizable split.
- Simulate removal of the verification branch at `src/lib.rs:376–377`. Show both revisions, the missing check and unknown current outcome. Keep the old run inspectable. An unavailable function or late result cannot silently replace the original anchor.
- Use UX-03 EX-1, EX-2 and EX-4 as regression cases. Cover a missing baseline, invalidated source, and b1 selected while E2 stays on a1. Returning from U restores E2 with current revocation. No write follows a display preference.

### Verification commands and procedures

- Run `git rev-parse HEAD:docs/research/interaction-decision HEAD:crates/mythic-revocation`. Expect `b58d527091ea7710843fd57efcf42aee7ae2d976` and `179a35c55bb5e098ce10b21fe1c10cf6fa387d1c`. Compare the DSK-01 inputs with `git diff --exit-code 2c982d1fb24cd19c525e8161d18a0365dde8a85d HEAD -- Cargo.toml Cargo.lock rust-toolchain.toml crates/mythic-core crates/mythic-desktop` before edits.
- Run `cargo fmt --all -- --check`, `cargo check --workspace --locked --all-targets`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo build --workspace --locked` and `cargo test --workspace --locked`. Require exit 0. Exercise stalled rendering, update ordering, stale completion, removal, denial, cancellation and recovery deterministically.
- Run `cargo run --release -p mythic-desktop --locked` on macOS Metal and Linux X11 and Wayland. Follow the examples above. Check keyboard return, composition, Unicode, scaling, assistive roles and actions, startup failure and exit. Verify the selectable brief excludes draft text and simulated results. Record unavailable environments as outstanding.
- Implement a reproducible release workload alongside the replay. Compare the same input without a viewer, with inspection held and during navigation. After warmup deliver 100 numbered records every 100 ms for ten minutes. Verify all 600,000 IDs in order against a sequential reference. Bound pending derived state to one snapshot and one wakeup. Sample queue depth, processed counts and RSS each second.
- Report hardware, renderer, scale, revisions and input-to-display and frame-time p95/p99 using at least 1,000 timestamped actions and 1,000 active frames where applicable. Compare with the [provisional UX-01 budgets](../../research/alpha-evaluation/README.md#predeclared-provisional-budgets). Report missing measurements. Replay cannot establish provider throughput.

### Prerequisite artifacts

- DSK-01: The workspace user accepted the [desktop foundation](https://github.com/panoptes-ai/mythic/tree/2c982d1fb24cd19c525e8161d18a0365dde8a85d) at `2c982d1fb24cd19c525e8161d18a0365dde8a85d` on 2026-12-12. [Rust 1.100.1 and GPUI 0.3.0](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/Cargo.toml) were tested on macOS Metal and software-rendered Linux X11 and Wayland. Physical Linux GPU verification remains with REL-04. Start with [FoundationView](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/crates/mythic-desktop/src/host.rs) and the [headless core](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/crates/mythic-core/src/lib.rs). Run `cargo check --workspace --locked` and `cargo test -p mythic-core --locked`.
- UX-03 received maintainer approval for the [provisional direction](../../research/interaction-decision/README.md#provisional-choices) only. The [decision and review evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/b58d527091ea7710843fd57efcf42aee7ae2d976) at `b58d527091ea7710843fd57efcf42aee7ae2d976` leave the proposed change view and application UI open. Use EX-1, EX-2 and EX-4 to hold the selected case and its evidence through edits and bursts. Keep the latest state discoverable. Check removal, precise return, freshness and performance separately.

### Decision authority

Use native GPUI and fixed local data. Treat source and draft text as data. Bound the draft to 1,200 UTF-16 units and keep it private to the window. No runtime checkout reads, commands, process control, provider access, persistence, automatic copying, transmission or authority changes. Use only reviewed recorded evidence for the selectable brief.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Reserve `handoffs` separately. Give RUN-04 the accepted projection interface, coalescing and loss tests. Give REL-01 the same revision, reproducible workload, measured limits and platform gaps. Keep both blocked pending separate review.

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
