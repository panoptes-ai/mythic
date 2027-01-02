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

- CDX-02 and CLD-02 still need accepted outputs. Review the mixed-workload baseline, supported hardware and variance protocol before pickup.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- DSK-02 received [user acceptance](conductor://workspace?id=e6383bd4-94de-407d-98cb-3a3555b76a2b&session=ba4423a7-fd77-4d61-bbf4-f91c1631fe61) for the [inspection model and tests](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e7196bd29f50a06ae2b51cd737f38bb94da8102c) and [native workbench](https://api.github.com/repos/panoptes-ai/mythic/git/trees/484033ff5d3e92b9b3c816fca660d3297c3dc9ac). Use `crates/mythic-desktop/src/host/workload.rs` and the [measurement procedure and results](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/c2294a1dd96580a5f5474c55eaaf86d9641caccc). Build with `cargo build --release -p mythic-desktop --locked`. Run `--measure-quiet`, `--measure-held` and `--measure-navigation` separately on the same workload. Check 600,000 ordered IDs and at most one pending projection. The Debian arm64 software-rendered key trial measured 20.64 / 22.66 ms p95 / p99. With concurrent builds and GUI checks, p95 frames took 18.29 ms held and 19.03 ms navigating, above the provisional 16.7 ms target. Compare both trials in the report. Reproduce and explain the miss on supported hardware before release signoff. Measure mixed-provider throughput independently.
- RUN-04 received [user acceptance](conductor://workspace?id=519a669c-9376-48ef-8a63-5f61ac16ac62&session=5ab36bde-a8b1-47d6-a0f1-b37a56d3cc86) for the [headless stream and evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/89a69fa44b4cc3c9de0e4860793834658b7ec53f) at `89a69fa44b4cc3c9de0e4860793834658b7ec53f`. Run `cargo run --release --manifest-path crates/mythic-events/Cargo.toml --locked --example burst`. See the crate README for sampling. On macOS arm64 all 234,864 events matched replay. Attached and held terminal throughput reached 102.9% and 102.5% of detached. Investigate a 1.65 s held burst. Measure native rendering and real providers separately on both platforms. The UX-01 targets remain provisional. Run `cargo test --manifest-path crates/mythic-events/Cargo.toml --locked --test stream`. The 17 regular cases use a fake adapter and in-memory checkpoint holders. The Linux disk-full test requires a separate 8 KiB tmpfs.
- CDX-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- CLD-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- The maintainer [accepted MAP-03](conductor://workspace?id=6f843dcd-979e-4c4b-bb8b-19ae66c82964&session=209de9f3-4e74-4064-83a5-13212b9e6a35) for the fixed Dispatch sample with [documented limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/03edb3b8f72121348eb34b43946769b1d96bd8cc). Repeat the [RUN-04 replay fixture](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/91426b3253531359d77d5c2dca504779a057ad87) and the [native inspector](https://api.github.com/repos/panoptes-ai/mythic/git/trees/895a04878cb054810e97f30061e8aea7d57914c6) measurements separately. The ten-minute comparison retained 92.2% of quiet throughput with overlapping disk work. Across 1,100 samples, p95 input was 20.27 ms and GPUI submission 1.04 ms. The virtual presentation interval of 19.91 ms at p95 exceeded 16.7 ms. Recheck on supported displays under live load. Mac interaction, Wayland IME and spoken feedback remain unverified.
- RUN-06 received [user acceptance](conductor://workspace?id=82727131-3460-4778-b9df-408ef6dd3c3b&session=0d379dfc-4456-43c3-8b11-18ced6319bba) at `92935d5c50a336647b4cb4aa129bf1e5d3a31834` for the [headless scheduler](https://api.github.com/repos/panoptes-ai/mythic/git/trees/d124f6fc94bc5729d1bbd3f28588625553cc6203). See `crates/mythic-scheduler/src/lib.rs` and the [budget, metrics and soak evidence](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/4f5933b4e3942bf1f5d89f3f4b7cab1ce1bd36b1). Run `cargo test --manifest-path crates/mythic-scheduler/Cargo.toml --locked --test scheduling`. FIFO admission preserves budget provenance. Only confirmed termination frees a started slot. Mandatory OS limits are unsupported. Replay `bounded_soak` with seeds 17 and 83. Each run released 210 jobs with three slots, depth eight and 7 ms maximum simulated local wait. Measure provider and network latency separately. No product threshold follows from these samples.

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
