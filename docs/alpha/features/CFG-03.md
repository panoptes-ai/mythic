# CFG-03: Export and reopen version-pinned product explanations

## Outcome

The user can share a reproducible explanation of product change without requiring recipients to run Mythic.

## Context

Sharing understanding is one of the four alpha requirements.

Epic: [CFG](../epics/CFG/README.md). Release: [Alpha](../README.md).

## Moat contribution

Daily use validates that understanding and control scale with agent throughput rather than becoming a bottleneck. This feature contributes by delivering: the user can share a reproducible explanation of product change without requiring recipients to run Mythic.

## Scope

- Export a readable summary plus machine-readable records and source references
- Include decisions, relevant architecture, evidence, confidence/freshness, and limitations
- Support reimport or standalone inspection

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A recipient can trace exported claims to exact evidence and see unavailable resources
- [ ] **AC-02:** Reopening the bundle preserves stable identities and version context

### Edge cases / unhappy paths

- [ ] **AC-03:** Redaction removes private data without falsely claiming complete evidence
- [ ] **AC-04:** Expired external references remain recognizable and unavailable rather than silently replaced

### Cross-cutting requirements

- [ ] **AC-05:** Exports declare included, redacted, unavailable, and omitted evidence, with version-pinned identities.
- [ ] **AC-06:** A recipient can inspect the explanation without provider access or a private Mythic database.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of MAP-03, ACT-03, GIT-01.

**Outputs:** The user can share a reproducible explanation of product change without requiring recipients to run Mythic.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/CFG/README.md
- docs/alpha/features/CFG-03.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- ACT-03 remains pending. Review sharing, redaction and bundle rules before pickup.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- The maintainer [accepted MAP-03](conductor://workspace?id=6f843dcd-979e-4c4b-bb8b-19ae66c82964&session=209de9f3-4e74-4064-83a5-13212b9e6a35) for the fixed Dispatch sample with [documented limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/03edb3b8f72121348eb34b43946769b1d96bd8cc). The [core comparison](https://api.github.com/repos/panoptes-ai/mythic/git/trees/15e1a9384222dcf9446ad32798dc1eaae1283399) holds integrated change 40 r2 independently of each working source. Preserve the selected branch, exact targets and uncertainty. A missing suffix, conflict or capacity limit fences the affected branch until verified replay. The [RUN-04 replay fixture](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/91426b3253531359d77d5c2dca504779a057ad87) binds synthetic facts to complete event identities. Neither fixture defines a portable schema or grants export authority.
- ACT-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- GIT-01 received [user acceptance](conductor://workspace?id=cfe96c60-1385-4a9c-949d-41a3ed011bc1&session=b1420f1d-d770-4103-a6d1-d6b875ae3834) at `89dbdd58ae9057285f46018a0656fcdeccb51fef` for the [v0 storage tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/bda9a8df9cd4fce21618d5df6b5d8f97a4e4cb0a). See the [layout and recovery rules](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/edad350d42f3255b3ead407bdacaa5deaaa04f38) and [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/66d67eb5d01e9966f4610a25a821be840c502ea7). Use `Snapshot::export` for a local v0 array limited to 256 records and 1 MiB. Check exact revisions with `Snapshot::evidence`. Missing bytes, redactions and digest mismatches leave the original claims intact. A local export grants no sharing permission. Run `cargo test --manifest-path crates/mythic-store/Cargo.toml --locked --test persistence` for the [clone and fault tests](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/fd05cdf95a69dda7ad451bd5019566ef545db8e5) with the [linked records](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/6e1860dc12158f6725aa0fcd807d0607761ae1ca).

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-02, REL-03

## Verification

- Export to a clean machine/session and validate with FMT-03
- Scan a seeded-sensitive fixture and verify provenance survives redaction markers
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Live multiplayer or publishing private project data automatically.

## Linked dependencies

- [MAP-03](MAP-03.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-03](ACT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [GIT-01](GIT-01.md) — must satisfy its relevant contract before this feature is Ready.
