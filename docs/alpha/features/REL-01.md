# REL-01: Validate performance budgets under mixed parallel workloads

## Outcome

Alpha performance claims are supported by reproducible measurements on the supported platforms.

## Context

Fast rendering alone does not prove orchestration preserves agent throughput.

Epic: [REL](../epics/REL/README.md). Release: [Alpha](../README.md).

## Moat contribution

Daily use validates that understanding and control scale with agent throughput rather than becoming a bottleneck. This feature contributes by delivering: alpha performance claims are supported by reproducible measurements on the supported platforms.

## Scope

- Apply UX-01 budgets for latency, memory, reconciliation lag, and execution overhead
- Compare harness baseline with Mythic using equivalent task workloads
- Publish environment and variance

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Mixed-provider runs report UI latency and task throughput relative to baseline
- [ ] **AC-02:** A long event-stream soak demonstrates bounded memory and queue behavior

### Edge cases / unhappy paths

- [ ] **AC-03:** Provider/network variability is separated from local orchestration overhead
- [ ] **AC-04:** Exceeded budgets block the readiness gate and identify accountable follow-up scope

### Cross-cutting requirements

- [ ] **AC-05:** Benchmarks include versioned workloads, platform/harness versions, raw results, and predeclared budgets.
- [ ] **AC-06:** Report orchestration overhead separately from provider latency and fail readiness on unexplained budget breaches.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of DSK-02, RUN-04, CDX-02, CLD-02, MAP-03, RUN-06.

**Outputs:** Alpha performance claims are supported by reproducible measurements on the supported platforms.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/REL/README.md
- docs/alpha/features/REL-01.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- DSK-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-04: pending accepted artifact, interface, and revision; issue closure is insufficient.
- CDX-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- CLD-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- MAP-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-06 received [user acceptance](conductor://workspace?id=82727131-3460-4778-b9df-408ef6dd3c3b&session=0d379dfc-4456-43c3-8b11-18ced6319bba) at `92935d5c50a336647b4cb4aa129bf1e5d3a31834` for the [headless scheduler](https://api.github.com/repos/panoptes-ai/mythic/git/trees/d124f6fc94bc5729d1bbd3f28588625553cc6203). See `crates/mythic-scheduler/src/lib.rs` and the [budget, metrics and soak evidence](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/4f5933b4e3942bf1f5d89f3f4b7cab1ce1bd36b1). Run `cargo test --manifest-path crates/mythic-scheduler/Cargo.toml --locked --test scheduling`. FIFO admission preserves budget provenance. Only confirmed termination frees a started slot. Mandatory OS limits are unsupported. Replay `bounded_soak` with seeds 17 and 83. Each run released 210 jobs with three slots, depth eight and 7 ms maximum simulated local wait. Measure provider and network latency separately. No product threshold follows from these samples. DSK-02, RUN-04, CDX-02, CLD-02 and MAP-03 remain pending.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-03

## Verification

- Run recorded workloads on macOS and Linux and retain raw metrics
- Repeat runs to identify variance and verify no authoritative evidence loss
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Zero-overhead claims or cherry-picked renderer-only benchmarks.

## Linked dependencies

- [DSK-02](DSK-02.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-04](RUN-04.md) — must satisfy its relevant contract before this feature is Ready.
- [CDX-02](CDX-02.md) — must satisfy its relevant contract before this feature is Ready.
- [CLD-02](CLD-02.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-03](MAP-03.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-06](RUN-06.md) — must satisfy its relevant contract before this feature is Ready.
