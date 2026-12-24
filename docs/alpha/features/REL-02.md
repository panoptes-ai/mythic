# REL-02: Verify recovery, portability, and authority end to end

## Outcome

The alpha can recover from realistic failures while preserving user work and truthful history.

## Context

The open-format and local-control promises must hold beyond happy paths.

Epic: [REL](../epics/REL/README.md). Release: [Alpha](../README.md).

## Moat contribution

Daily use validates that understanding and control scale with agent throughput rather than becoming a bottleneck. This feature contributes by delivering: the alpha can recover from realistic failures while preserving user work and truthful history.

## Scope

- Exercise crash, disconnect, disk-full, metadata corruption, credential expiry, and external edits
- Validate fresh-clone portability and version-pinned exports
- Audit permission enforcement and credential leakage

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Fresh checkout and restart recover coherent state without requiring private chat history
- [ ] **AC-02:** Documented recovery paths preserve source changes and report unknown execution honestly

### Edge cases / unhappy paths

- [ ] **AC-03:** Damaged evidence is not presented as verified
- [ ] **AC-04:** Recovery cannot escalate authority or execute stored repository instructions

### Cross-cutting requirements

- [ ] **AC-05:** Fault results identify exact build, platform, authority mode, and expected/actual effects, including unresolved gaps.
- [ ] **AC-06:** Recovery never silently deletes user work, grants broader authority, or marks unverifiable history intact.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of CFG-01, CFG-02, CFG-03, CDX-02, CLD-02, SEC-03, SEC-05, SEC-06, ACT-05, RUN-05, FMT-04.

**Outputs:** The alpha can recover from realistic failures while preserving user work and truthful history.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/REL/README.md
- docs/alpha/features/REL-02.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- CFG-01, CFG-02, CFG-03, CDX-02, CLD-02 and ACT-05 remain pending. Review end-to-end restart, retention and rollback evidence before opening a factory scope.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- CFG-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- CFG-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- CFG-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- CDX-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- CLD-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- SEC-03 received [user acceptance](conductor://workspace?id=1da0763b-2c1a-4cfd-ad8d-7858570c62d3&session=c1f58391-9038-4fe9-aff8-5cd6d933ab85) at `c907b0342bf339be795a84b562c1ddc4b07f1041`. In [`crates/mythic-audit`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/87cbc334d6ee5f73d9ae72a7e03067d6abf30af0), `Writer::append` returns a checkpoint the host must retain independently. `History::verify` covers only the anchored prefix, `recover` trims only a torn tail and `export` returns up to 256 covered entries. A complete unanchored frame blocks writes. See `src/lib.rs` and run `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history` for provenance, integrity and recovery cases. Repeat the writer race, tampering, interruption and disclosure cases with the actual checkpoint holder. Include rollback of both copies, which the log alone cannot detect. The Linux fixture run used a container.
- SEC-05 received [user acceptance](conductor://workspace?id=67ad465f-e8e3-41bc-931f-13130d5221cd&session=feb1663e-2cfb-4342-8316-48afe2fa84b4) at `91c4f69dbf5238680c1f37423368611960a6f46e` for the [fixture library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/179a35c55bb5e098ce10b21fe1c10cf6fa387d1c). See the [host API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/d9a9b6bc8829a620527827e1586b7a1626f9f71c) and [limits and evidence](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/7769d9bde7c18a12324123efb7dcafc5d15e3933). Serialize `Gate::replace` with each effect. Recheck the exact ticket and launch after waits. Keep stop permission independent of work, removal and publication. Require verified termination. Retain each host event with its effective revision and checkpoint. Only the fixed marker, trusted process pair and disposable Git target were tested. Run `cargo test --manifest-path crates/mythic-revocation/Cargo.toml --locked --all-features --test revocation` for [18 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/15445acaa1c44ca5ae3ccb2f631a9f75a98e712c) on macOS and Linux arm64. Reuse the publication race, lost wait ownership and retention failures with the end-to-end checkpoint holder. CFG-01, CFG-02, CFG-03, CDX-02, CLD-02 and ACT-05 remain pending.
- SEC-06 received [user acceptance](conductor://workspace?id=8328ec7d-1ce5-40ce-a482-81e36865e6ad&session=6f4c323f-5a06-46d8-8efe-e6bb8b0893d4) at `d80a6f779c0bbe2cbaea569d25286fb7c3aab796` for simulation only. In [mythic-context](https://api.github.com/repos/panoptes-ai/mythic/git/trees/8ae9fcc2c881e71eca61b31d59456847592f80ec), `Selector::inspect` reports eligibility and the collection evidence or denial. `select` requires every source and ancestor to be shareable and allowlisted at its exact revision. Call `replace` on changes. `simulate` rechecks the binding and policy before one in-memory release. Keep `Inspection`, `Denial` and `Disclosure` free of payloads. Run `cargo test --manifest-path crates/mythic-context/Cargo.toml --locked --test egress`. Replay both profiles with direct and nested exclusions, hostile text, provider errors and revocation at the send barrier. Verify zero releases on denial and preservation of prior disclosures. Live coverage remains unproven.
- ACT-05: pending accepted artifact, interface, and revision; issue closure is insufficient.
- RUN-05 received [user acceptance](conductor://workspace?id=44652ff6-b36e-4829-97d9-7291f5b2a254&session=343b4377-3c50-49a6-9627-0271c63ff90d) at `cb22f814373a10c04c3e7162c814ea229e79493c` for the [headless restart protocol](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ee739f088e81abff8fbdd41c27f2c7343bbb071a). Use the [reviewed correction](https://api.github.com/repos/panoptes-ai/mythic/git/trees/5a33892424d9631db12920ee23f763d55d291421) at `fec4ba65d9a83e0006aee4ad26b0eeb5a111037a`. [`recover`](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/ca6227f8f71f26b0f0fa97eab5679b1c0e339c76) rechecks journal and audit integrity after final peer confirmation. Run `cargo test --manifest-path crates/mythic-recovery/Cargo.toml --locked --test restart` for [37 test entries](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/1cc6163a2b60818c5af3b7f4d4696d9c49d058f9) on macOS and Linux. Reuse the host and provider interruption barriers, corruption fixtures and separate effect counter. Verify two fresh boots leave a single uncertain effect, uncovered audit bytes and unrelated dirty work intact. Test actual holder rollback separately. The synthetic Linux run used Docker.
- FMT-04 received [user acceptance](conductor://workspace?id=f1f36150-22d8-433a-a216-f428c027dc35&session=9080aecf-1ff8-4965-976c-b9c4ad6d7d29) at `acd5488b2c5127495c5a77e055d8e7e47d677cda` for the [fixture migration tool](https://api.github.com/repos/panoptes-ai/mythic/git/trees/82c1c65ad6538504ded373d7c444746dde07207f). `mythic-migrate transitions` lists zero production transitions. Only `--fixture` converts [fixture-a](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/473493fbef55e64efd465a8c12e2f8b52eaa7002) to v0. Save the `dry-run` plan digest separately. Apply binds the original bytes, schema and output. Verify the published bundle against that digest before restoring to a fresh name. See the [commands and recovery steps](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/246c5f95786046d95ed05ffb31420db7d4c9eb5c). Run `cargo test --manifest-path tools/mythic-migrate/Cargo.toml --locked --all-features` for the no-overwrite and interruption checks. Replay interruption, substitution and lost acknowledgement cases. A stop before rename left no destination. A stop after rename left a verifiable bundle. Physical power loss remains untested.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-03

## Verification

- Run a reproducible fault-injection matrix on both OSes
- Inspect artifacts and audit logs for correctness, secrets, and unresolved failures
- Run cross-adapter context-egress and mid-execution revocation tests, including hostile source and derived output
- Exercise undo after concurrent edits and record irreversible effects honestly
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Enterprise compliance or guarantees against compromised host administrators.

## Linked dependencies

- [CFG-01](CFG-01.md) — must satisfy its relevant contract before this feature is Ready.
- [CFG-02](CFG-02.md) — must satisfy its relevant contract before this feature is Ready.
- [CFG-03](CFG-03.md) — must satisfy its relevant contract before this feature is Ready.
- [CDX-02](CDX-02.md) — must satisfy its relevant contract before this feature is Ready.
- [CLD-02](CLD-02.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-03](SEC-03.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-05](SEC-05.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-06](SEC-06.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-05](ACT-05.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-05](RUN-05.md) — must satisfy its relevant contract before this feature is Ready.
- [FMT-04](FMT-04.md) — must satisfy its relevant contract before this feature is Ready.
