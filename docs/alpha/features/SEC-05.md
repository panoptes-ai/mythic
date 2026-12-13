# SEC-05: Revoke and re-evaluate authority during execution

## Outcome

Permission changes take effect for running work with an explicit account of actions already in flight.

## Context

Launch-only checks leave a gap when users narrow authority while agents continue operating.

Epic: [SEC](../epics/SEC/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. Permission changes take effect for running work with an explicit account of actions already in flight.

## Scope

- Version effective policy and recheck privileged operations at execution boundaries
- Define revocation behavior for active commands, subprocesses, and integration
- Expose stop acknowledgment, pending actions, and enforcement limitations

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Revocation blocks newly requested operations outside the updated authority
- [ ] **AC-02:** A running operation is stopped where enforceable or explicitly reported as not yet stopped with available containment actions
- [ ] **AC-03:** A change produced under earlier authority cannot integrate after integration authority is revoked

### Edge cases / unhappy paths

- [ ] **AC-04:** Revocation racing with an action records the ordering and actual side effects without claiming retroactive prevention
- [ ] **AC-05:** A disconnected or uncooperative harness cannot be marked contained without evidence
- [ ] **AC-06:** Tasks with separate valid authority continue unaffected

### Cross-cutting requirements

- [ ] **AC-07:** Permission changes and denial decisions are linked to the applicable policy version in audit history
- [ ] **AC-08:** Authority cannot be restored by agent instructions, stale retries, or imported project records

## Delivery boundary

**Inputs:** Accepted, versioned outputs of SEC-02, SEC-03, RUN-03.

**Outputs:** Permission changes take effect for running work with an explicit account of actions already in flight.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-05.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- SEC-02 [accepted by the workspace user](conductor://workspace?id=41ff7093-6d23-4e26-b453-a0acd88abbac&session=a84a559e-3584-4c70-8649-f288808fb86b) at `851027493512a979948b7f101f41d6f32f3a1f84` for the fixed offline marker only. The [crate, AC evidence and failure fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/36f0993e92eb5af8c78f615afe738dd5122ee730) cover Debian 13 arm64 in a disposable container and macOS 27.2.1 arm64 with an explicit exception for local disposable directories. General native commands remain blocked. Use `src/marker.rs` and `tests/native.rs` for `MarkerTest::launch` and `commit` checks. Serialize admission against policy changes and check again after waiting. Revocation fences the marker. Live stop acknowledgement remains open. RUN-03 and Ready review remain pending.
- SEC-03 received [user acceptance](conductor://workspace?id=1da0763b-2c1a-4cfd-ad8d-7858570c62d3&session=c1f58391-9038-4fe9-aff8-5cd6d933ab85) at `c907b0342bf339be795a84b562c1ddc4b07f1041`. In [`crates/mythic-audit`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/87cbc334d6ee5f73d9ae72a7e03067d6abf30af0), `Writer::append` returns a checkpoint the host must retain independently. `History::verify` covers only the anchored prefix, `recover` trims only a torn tail and `export` returns up to 256 covered entries. A complete unanchored frame blocks writes. See `src/lib.rs` and run `cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history` for provenance, integrity and recovery cases. Append each effect recheck separately. A revocation keeps the requested authority, no resolved revision and an empty scope. Preserve prior observations and unknown outcomes. The host must still link SEC-02’s changing `policy_revision` to each event. `Entry::policy_version` identifies only the v0 contract.
- RUN-03: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: CDX-02, CLD-02, REL-02

## Verification

- Inject revocation before dispatch, during commands, during subprocess spawn, and immediately before integration
- Check audit ordering and compare documented containment behavior with observed OS/provider behavior
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Reversing already-completed external effects or claiming instantaneous universal containment.

## Linked dependencies

- [SEC-02](SEC-02.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-03](SEC-03.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-03](RUN-03.md) — must satisfy its relevant contract before this feature is Ready.
