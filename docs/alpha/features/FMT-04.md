# FMT-04: Migrate portable record versions safely

## Outcome

The standalone format tool can preview and apply supported schema migrations with recoverable originals.

## Context

Validation/inspection can ship before migration tooling; separating the work preserves one clear ownership boundary.

Epic: [FMT](../epics/FMT/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools.

## Scope

- Implement explicit version migration registration and dry-run/apply modes
- Preserve stable identities, unknown fields according to the accepted schema policy, and originals
- Document interruption recovery

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Dry-run enumerates semantic changes without modifying input
- [ ] **AC-02:** A supported migration preserves identities and reference integrity
- [ ] **AC-03:** The tool reports which schema transitions are supported and how to restore originals

### Edge cases / unhappy paths

- [ ] **AC-04:** Unsupported/future versions refuse unsafe writes
- [ ] **AC-05:** Interrupted migration leaves either the original or a recoverable fully described staged state
- [ ] **AC-06:** Conflicting records are not silently normalized into agreement

### Cross-cutting requirements

- [ ] **AC-07:** Migration never launches agents or executes record contents
- [ ] **AC-08:** Historical evidence and source revision attribution survive the supported transition

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-01, FMT-03.

**Outputs:** The standalone format tool can preview and apply supported schema migrations with recoverable originals.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/FMT/README.md
- docs/alpha/features/FMT-04.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Consume exact version matching, immutable record revisions and non-destructive unknown-version rejection. Supported migration transitions, staging/restore and interruption recovery still require an explicit design; v0 does not invent a future migration.
- A reviewer must still supply exact owned output paths, runnable feature-specific commands and expected results, decision limits, and a reviewed factory scope before Ready.

### Prerequisite artifacts

- FMT-01 v0 schema accepted by the user on 2026-12-08 in the implementing Conductor session (conductor://workspace?id=6e3f79eb-7593-4570-83f7-07e966a84884&session=ed9895ed-f4b8-42ef-ac92-64136f58af9d), following review of candidate 1999443d6451ddac6d1572f7e970c0a2a0d58710. Immutable schema Git blob: [e55816fe85c8ff0fb8ef4279c77dae732c7ba18a](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/e55816fe85c8ff0fb8ef4279c77dae732c7ba18a). The final PR retains these exact schema bytes; acceptance is not inferred from merge or issue closure.

Accepted companion artifacts (semantics include the approval-status annotation): [semantics blob](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/025584c1ee767a886bc4077ff60c9af4a06bd4fa), [fixture tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/dc7c4be7c1613ce38e86f949d20dda64ea6426b0), and [checker tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/3546bd2c1a9868f9b7f32c8c914f8ef9b2df50fc). Git tree/blob references pin content independently of the final squash commit.

- FMT-03 v0 [inspector tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac01f396b49bdfafcef9322b73d6587ddfc6addd) at `58d49635ac308aafb9dc6efcd4abd8de5f824adc` received [user acceptance](conductor://workspace?id=bf26eecc-35fb-44f8-8606-0bdec04e8067&session=fb542b50-e0ce-42cf-9f18-04389ae9f05d) on 2026-12-12. Use `mythic-inspect inspect --json -` for a record array or `request` and `offer` for one envelope each. See the [CLI codes](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b9515cb0567bc75860cbaf8ee7ca13c63b090ed4) and [JSON and text goldens](https://api.github.com/repos/panoptes-ai/mythic/git/trees/24f08b1bcd58cf2b2838b3beca6f8305a552a2eb). Exit 0 includes partial exports, 1 rejects input and 2 signals a usage or operational failure. Verify `unsupported_version` preserves original bytes. FMT-04 still owns dry-run, apply, restore and interruption tests.

Entry points: docs/spec/mythic-format/v0/schema/record.json; docs/spec/mythic-format/v0/README.md; fixtures/mythic-format/v0/{valid,invalid}/; tools/format-fixtures/src/main.rs. Run cargo run --manifest-path tools/format-fixtures/Cargo.toml --locked -- (22 declared outcomes) and cargo test --manifest-path tools/format-fixtures/Cargo.toml --locked (2 regression tests). Full AC evidence is in the format README and the PR verification record.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: GIT-01, CFG-01, REL-02

## Verification

- Apply and reverse/restore a documented fixture migration and compare semantic identity/reference sets
- Inject write interruption, corruption, unsupported versions, and repeated application
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

General validation ownership, inventing future schema migrations, or assuming any schema can be losslessly transformed.

## Linked dependencies

- [FMT-01](FMT-01.md) — must satisfy its relevant contract before this feature is Ready.
- [FMT-03](FMT-03.md) — must satisfy its relevant contract before this feature is Ready.
