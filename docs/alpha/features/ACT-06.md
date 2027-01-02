# ACT-06: Launch and identify revision-specific product alternatives

## Outcome

Two actual local candidate experiences can be launched or attached to with unambiguous build/runtime identity.

## Context

Taste and creative direction need access to the resulting product, not only metadata comparisons or static diagrams.

Epic: [ACT](../epics/ACT/README.md). Release: [Alpha](../README.md).

## Moat contribution

Human judgment and retained understanding remain connected to the actual product rather than disposable agent transcripts. The user can experience actual UI/UX changes and attach critique to the relevant behavior and revision.

## Scope

- Implement a configurable launch/attach contract with external native/browser handoff where appropriate
- Bind running processes/builds to candidates and expose live/recorded/simulated status
- Handle owned-process cleanup, isolated configuration, and actionable launch failures

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Two candidate revisions can be launched or attached to with clearly identified build/runtime state
- [ ] **AC-02:** A user can exercise real behavior in a browser-based and non-browser fixture using documented launch recipes
- [ ] **AC-03:** Returning to Mythic preserves the active candidate identity

### Edge cases / unhappy paths

- [ ] **AC-04:** Port collisions, failed builds, stale instances, and unsupported methods produce explicit status
- [ ] **AC-05:** A recorded capture cannot masquerade as a live product
- [ ] **AC-06:** Cleanup affects only Mythic-owned processes and preserves externally managed apps

### Cross-cutting requirements

- [ ] **AC-07:** Launching candidate code is an authorized execution with isolated data/configuration; previews cannot silently reuse production credentials
- [ ] **AC-08:** Launch recipes are project-independent and user-configurable; unavailable automation does not exclude a repository

## Delivery boundary

**Inputs:** Accepted, versioned outputs of UX-03, DSK-03, RUN-03, MAP-03.

**Outputs:** Two actual local candidate experiences can be launched or attached to with unambiguous build/runtime identity.

**Ownership:** Own candidate launch/attach, identity, and cleanup. ACT-07 owns annotations; ACT-02 owns comparison/adoption judgments.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/ACT/README.md
- docs/alpha/features/ACT-06.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Review ownership and recovery for launched and attached alternatives.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- UX-03 received maintainer approval for the [provisional direction](../../research/interaction-decision/README.md#provisional-choices) only. The [decision and review evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/b58d527091ea7710843fd57efcf42aee7ae2d976) at `b58d527091ea7710843fd57efcf42aee7ae2d976` leave the proposed change view and application UI open. Use EX-4 and EX-5 for alternative selection and return. Keep running instances distinct from replays. Test actual launch, missing evidence, restart and return without silently replacing a selected instance.
- The maintainer [accepted](conductor://workspace?id=93eed60d-ca24-41da-8037-5606c9632753&session=87770b53-1133-4c7f-ae34-aff90c4569ba) the [DSK-03 desktop](https://api.github.com/repos/panoptes-ai/mythic/git/trees/a293f89312e227b4c367d84160cd5998318a6db1). Follow the checkpoint and proposal groups in `src/host/inspector.rs` and the return path in `src/host/panels.rs`. Test F6, selection and focus after a delayed lookup and after removal of the opener. The replay does not establish ownership of a launched process. See [platform limits and recovery](../../development/desktop.md#platform-limits-and-recovery).
- RUN-03 received [user acceptance](conductor://workspace?id=e5e6f90a-e91e-42fd-bc06-e1660349882f&session=20f4a2f2-a6e0-40e3-9961-2b83a1dbf424) at `9f74fa9efd5c97396b48b9f978376ad94902806e` for the [trusted two-process fixture](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e13a283c73d8a2bb4db2954a571bd4ba0ff9707b) only. See the [host API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/286dc96f967eac6af8932358141342d15b16d64f) and [limits and recovery](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/db60abb4be61cd44fe33db7aa8948546410646ae). Track a separate `Launch` per owned candidate. Never signal an externally managed app based on a PID or path. Before `Tree::remove`, verify quiescence, review the retained revision and authorize both removal checks. On `Removal::Interrupted`, preserve edits and inspect `Project::remaining()`. Run `cargo test --manifest-path crates/mythic-cancellation/Cargo.toml --locked --test termination` for [12 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/93a9d5532c8874df534d6d84b709d2c8a5ee82c0) on macOS and Linux. The current test host serializes macOS fixture startup to prevent descriptor inheritance between concurrent tests.
- The maintainer [accepted MAP-03](conductor://workspace?id=6f843dcd-979e-4c4b-bb8b-19ae66c82964&session=209de9f3-4e74-4064-83a5-13212b9e6a35) for the fixed Dispatch sample with [documented limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/03edb3b8f72121348eb34b43946769b1d96bd8cc). The [core comparison](https://api.github.com/repos/panoptes-ai/mythic/git/trees/15e1a9384222dcf9446ad32798dc1eaae1283399) keys each source by branch and revision. Retry r4 predicts 10:45 while keep-time r3 retains 10:00. The [native inspector](https://api.github.com/repos/panoptes-ai/mythic/git/trees/895a04878cb054810e97f30061e8aea7d57914c6) pins an exact evidence target and inspects one alternative at a time. Preserve independent histories and freshness. No branch merge, launch or attachment authority follows from this sample.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: ACT-02, REL-03, ACT-07

## Verification

- Launch two fixture revisions through browser and non-browser handoffs and inspect actual build identity
- Test stale build, port collision, failed launch, permission denial, and owned/external process cleanup
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Annotation/capture linking (ACT-07), universal automatic previews, production deployment, or live team critique.

## Linked dependencies

- [UX-03](UX-03.md) — must satisfy its relevant contract before this feature is Ready.
- [DSK-03](DSK-03.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-03](RUN-03.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-03](MAP-03.md) — must satisfy its relevant contract before this feature is Ready.
