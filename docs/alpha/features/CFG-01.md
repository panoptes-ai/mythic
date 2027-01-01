# CFG-01: Onboard new and existing projects without framework gates

## Outcome

The user can start from product intent or an existing repository and converge on the same experience.

## Context

Both starting contexts are confirmed alpha scope.

Epic: [CFG](../epics/CFG/README.md). Release: [Alpha](../README.md).

## Moat contribution

Daily use validates that understanding and control scale with agent throughput rather than becoming a bottleneck. This feature contributes by delivering: the user can start from product intent or an existing repository and converge on the same experience.

## Scope

- Implement local create/open flows and provider setup guidance
- Preview metadata initialization and analysis scope
- Respect existing dirty work and repository permissions

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A new project records intent before source code exists
- [ ] **AC-02:** An existing unfamiliar stack opens with bounded discovery and explicit unknown history

### Edge cases / unhappy paths

- [ ] **AC-03:** Cancelled onboarding and read-only directories do not leave partial initialization
- [ ] **AC-04:** An existing .mythic schema mismatch invokes safe validation/migration rather than overwrite

### Cross-cutting requirements

- [ ] **AC-05:** Initialization previews tracked/local state changes and does not execute repository-provided instructions as trusted configuration.
- [ ] **AC-06:** Opening an unsupported analysis stack still exposes source evidence and precise limitations instead of rejecting the project.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of DSK-03, GIT-01, MAP-01, FMT-04.

**Outputs:** The user can start from product intent or an existing repository and converge on the same experience.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/CFG/README.md
- docs/alpha/features/CFG-01.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Review onboarding, cancellation and recovery before opening a factory scope.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- The maintainer [accepted](conductor://workspace?id=93eed60d-ca24-41da-8037-5606c9632753&session=87770b53-1133-4c7f-ae34-aff90c4569ba) the [DSK-03 desktop](https://api.github.com/repos/panoptes-ai/mythic/git/trees/a293f89312e227b4c367d84160cd5998318a6db1). Follow `FoundationView::key` in `src/host.rs` and `open` and `close` in `src/host/panels.rs`. Check Tab and Shift-Tab, Escape to the opener, and focus recovery when a resize removes it. Test high contrast at 1× and 2×. The replay grants no repository access. See [platform limits and recovery](../../development/desktop.md#platform-limits-and-recovery).
- GIT-01 received [user acceptance](conductor://workspace?id=cfe96c60-1385-4a9c-949d-41a3ed011bc1&session=b1420f1d-d770-4103-a6d1-d6b875ae3834) at `89dbdd58ae9057285f46018a0656fcdeccb51fef` for the [v0 storage tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/bda9a8df9cd4fce21618d5df6b5d8f97a4e4cb0a). See the [layout and recovery rules](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/edad350d42f3255b3ead407bdacaa5deaaa04f38) and [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/66d67eb5d01e9966f4610a25a821be840c502ea7). Preview tracked `.mythic/.gitignore` and contiguous batches separately from ignored `.pending` and `local/`. `Store::create` requires an absent layout. `Store::open` and `read` never repair existing data. Preserve partial initialization and unsupported input for review. No production migration is available. Run `cargo test --manifest-path crates/mythic-store/Cargo.toml --locked --test persistence` for the [clone and fault tests](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/fd05cdf95a69dda7ad451bd5019566ef545db8e5) with the [linked records](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/6e1860dc12158f6725aa0fcd807d0607761ae1ca).
- MAP-01 received [user acceptance](conductor://workspace?id=75046179-ff8f-4450-94cd-9391e27d4b74&session=eddbdde6-324a-4a77-a2e3-38ad676a3df9) at `288d55047ef3c98114fa17db980794e248482aad` for the [inventory library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/7ca15f6030fb75800e60bd27f074f369aed7a8ec). See the [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b89d89a0349d76b37b8bf1895f3669174c83eb6f) and [limits and recovery](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/f22d5c2371c6d86468eef2e37a5c83c4b421abc9). Run `Project::open` and `scan` on a blocking worker. Approve each `Access::List` and `Access::Read` independently. `Metadata::Skip` supports offline discovery without initializing a store or requiring login. Surface `Listing::omissions`, skipped paths and `Capture::limit()` with unknown Git freshness. Run `cargo test --manifest-path crates/mythic-inventory/Cargo.toml --locked --test inventory` for the [24 macOS and 25 Linux cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/497421dec007128eb79a89bbc3edee6705518f2b).
- FMT-04 received [user acceptance](conductor://workspace?id=f1f36150-22d8-433a-a216-f428c027dc35&session=9080aecf-1ff8-4965-976c-b9c4ad6d7d29) at `acd5488b2c5127495c5a77e055d8e7e47d677cda` for the [fixture migration tool](https://api.github.com/repos/panoptes-ai/mythic/git/trees/82c1c65ad6538504ded373d7c444746dde07207f). `mythic-migrate transitions` lists zero production transitions. Only `--fixture` converts [fixture-a](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/473493fbef55e64efd465a8c12e2f8b52eaa7002) to v0. Save the `dry-run` plan digest separately. Apply binds the original bytes, schema and output. Verify the published bundle against that digest before restoring to a fresh name. See the [commands and recovery steps](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/246c5f95786046d95ed05ffb31420db7d4c9eb5c). Run `cargo test --manifest-path tools/mythic-migrate/Cargo.toml --locked --all-features` for the no-overwrite and interruption checks. Leave unsupported imports intact. Onboarding must never infer fixture mode or retry a migration automatically.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-02

## Verification

- Exercise empty/new, dirty/existing, read-only, and unknown-stack fixtures
- Validate resulting metadata with the standalone CLI
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Hosted workspaces or mandatory framework scaffolding.

## Linked dependencies

- [DSK-03](DSK-03.md) — must satisfy its relevant contract before this feature is Ready.
- [GIT-01](GIT-01.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-01](MAP-01.md) — must satisfy its relevant contract before this feature is Ready.
- [FMT-04](FMT-04.md) — must satisfy its relevant contract before this feature is Ready.
