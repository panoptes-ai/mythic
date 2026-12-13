# CFG-02: Configure attention, delegation, and operating preferences

## Outcome

The user can control interruptions and autonomy independently using useful defaults.

## Context

Mythic must not impose one operating style or get in the way of parallel work.

Epic: [CFG](../epics/CFG/README.md). Release: [Alpha](../README.md).

## Moat contribution

Daily use validates that understanding and control scale with agent throughput rather than becoming a bottleneck. This feature contributes by delivering: the user can control interruptions and autonomy independently using useful defaults.

## Scope

- Implement user/project/task settings with explicit precedence and effective-value inspection
- Configure notification batching, resource limits, and delegated authority
- Separate local secrets from portable preferences

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Quiet mode reduces interruptions without increasing execution authority
- [ ] **AC-02:** A task override displays its effective policy and restores broader defaults when removed

### Edge cases / unhappy paths

- [ ] **AC-03:** Invalid or conflicting configuration is diagnosed without silently weakening restrictions
- [ ] **AC-04:** Imported project settings cannot grant privileges beyond local user authority

### Cross-cutting requirements

- [ ] **AC-05:** The effective-value view explains provenance/precedence for notification, authority, and resource settings separately.
- [ ] **AC-06:** Quiet mode never escalates authority, and stricter imported settings cannot silently become broader privileges.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of SEC-01, RUN-03, DSK-03, RUN-06.

**Outputs:** The user can control interruptions and autonomy independently using useful defaults.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/CFG/README.md
- docs/alpha/features/CFG-02.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- SEC-01 v0 received [user acceptance](conductor://workspace?id=1a3f4eec-544e-4b8d-b6a5-7f86c757a40f&session=75ef229c-7e59-47c3-a940-6fd91068467f) at `66f93e53d9ba428ec6c6cdd971c312f0b4fa7017`. Use the [policy and decision table](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac24d8375613c1368113a26830fad6fe147a6402) and [denial fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/c106b67d437ac15f8d49003ab5e358060a8d4bf9). Native enforcement remains unproven on macOS and Linux. Intersect adopted settings with the grant. Check that `quiet` and `observe` produce identical decisions.
- RUN-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- DSK-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-06 received [user acceptance](conductor://workspace?id=82727131-3460-4778-b9df-408ef6dd3c3b&session=0d379dfc-4456-43c3-8b11-18ced6319bba) at `92935d5c50a336647b4cb4aa129bf1e5d3a31834` for the [headless scheduler](https://api.github.com/repos/panoptes-ai/mythic/git/trees/d124f6fc94bc5729d1bbd3f28588625553cc6203). See `crates/mythic-scheduler/src/lib.rs` and the [budget, metrics and soak evidence](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/4f5933b4e3942bf1f5d89f3f4b7cab1ce1bd36b1). Run `cargo test --manifest-path crates/mythic-scheduler/Cargo.toml --locked --test scheduling`. FIFO admission preserves budget provenance. Only confirmed termination frees a started slot. Mandatory OS limits are unsupported. Supply `Budget` from trusted settings with source ID and increasing revision. Lower limits retain existing work. Raising concurrency drains eligible work immediately. Keep authority and attention settings separate. RUN-03 and DSK-03 remain pending.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-02

## Verification

- Test precedence and permission matrices plus notification burst behavior
- Verify keyboard access, reset-to-default, and portable export behavior
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Enterprise policy administration or forcing approvals for all operations.

## Linked dependencies

- [SEC-01](SEC-01.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-03](RUN-03.md) — must satisfy its relevant contract before this feature is Ready.
- [DSK-03](DSK-03.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-06](RUN-06.md) — must satisfy its relevant contract before this feature is Ready.
