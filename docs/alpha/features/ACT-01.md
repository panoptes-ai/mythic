# ACT-01: Author scoped change proposals across abstraction levels

## Outcome

The user can author and revise a change proposal through direct action or delegated interpretation while preserving intent and scope.

## Context

The alpha must not require choosing between code, architecture, natural language, and delegation.

Epic: [ACT](../epics/ACT/README.md). Release: [Alpha](../README.md).

## Moat contribution

Human judgment and retained understanding remain connected to the actual product rather than disposable agent transcripts. This feature contributes by delivering: a user can express a precise edit or higher-level intent and switch control levels without losing context.

## Scope

- Implement proposal-authoring interactions selected by UX-03 for code, application/system architecture, behavior, and English intent
- Record base state, target responsibilities, constraints, and delegated scope
- Support edits and transitions between direct authoring and agent-proposed interpretation; ACT-04 owns execution and reconciliation

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A direct code edit becomes observable change evidence
- [ ] **AC-02:** An architectural or behavior request becomes a proposal linked to intent and affected sources
- [ ] **AC-03:** Application-level and system-level edits preserve distinct intended effects rather than becoming an untyped text request
- [ ] **AC-04:** Switching between English, model manipulation, and direct code interaction retains the same proposal identity and scope

### Edge cases / unhappy paths

- [ ] **AC-05:** Ambiguous meaning stays explicit and asks only for consequential missing decisions
- [ ] **AC-06:** A stale base or conflicting direct edit prevents silent application

### Cross-cutting requirements

- [ ] **AC-07:** Proposal authoring does not itself authorize execution, modify accepted intent, or imply verified implementation.
- [ ] **AC-08:** Direct/delegated transitions preserve user focus and expose consequential ambiguity without demanding approval for already-delegated choices.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of UX-03, DSK-03, MAP-02, RUN-02.

**Outputs:** The user can author and revise a change proposal through direct action or delegated interpretation while preserving intent and scope.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/ACT/README.md
- docs/alpha/features/ACT-01.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Review proposal identity, interaction and stale input handling before opening a factory scope.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- UX-03 received maintainer approval for the [provisional direction](../../research/interaction-decision/README.md#provisional-choices) only. The [decision and review evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/b58d527091ea7710843fd57efcf42aee7ae2d976) at `b58d527091ea7710843fd57efcf42aee7ae2d976` leave the proposed change view and application UI open. Use EX-2 and EX-3. Keep one proposal through read-only analysis and direct edits. Resume on draft 2. The UX-06 replay cannot verify either draft. Exercise late answers and changed bases before applying anything.
- The maintainer [accepted](conductor://workspace?id=93eed60d-ca24-41da-8037-5606c9632753&session=87770b53-1133-4c7f-ae34-aff90c4569ba) the [DSK-03 desktop](https://api.github.com/repos/panoptes-ai/mythic/git/trees/a293f89312e227b4c367d84160cd5998318a6db1). Use `Field::replace` and `FieldInput::current` in `src/host/field.rs` for focused input. Reject edits from an old session. Keep the proposal base and backward selection on resume. Test composition in a directly opened draft and after Jump, where X11 input has stalled. See [platform limits and recovery](../../development/desktop.md#platform-limits-and-recovery).
- The maintainer [accepted MAP-02](conductor://workspace?id=648870a4-f91d-4aa2-ad23-3f3a76055535&session=e9196192-8d93-44d5-ab50-23e318b92b54) for the fixed Dispatch sample with the [documented platform limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/eeaedcc929ba6a436a28a0be4befdfc9c363f4fe). See the [core links and tests](https://api.github.com/repos/panoptes-ai/mythic/git/trees/9de7b7e1f0390281a3b502272752a19ea2c9ad88) and [native inspector](https://api.github.com/repos/panoptes-ai/mythic/git/trees/99acb91ed6abf895d89bbd7e767403bfa6df3c16). In `architecture::links`, link 60 r1 connects explicit decision 31 r2 to change 40 r2. Link 61 r1 connects 32 r2 under grant 52 r1 for timestamp format only. Links 62 r1 and 63 r1 keep the competing durations proposed. Change 42 r1 has unknown rationale. A `Correction` preserves the agent source. Neither a correction, a pin nor an adoption claim authorizes execution. Recheck the exact inspection after navigation or a wait. Run `cargo test --locked -p mythic-core --test decision_links`.
- RUN-02 received [user acceptance](conductor://workspace?id=ccb28adb-3729-4d7f-a39a-c3a6ce4314d7&session=3f1e9eea-43bb-4222-ac30-a616d4137f9b) at `5fa18694fa7473d1e6e09fcadf5a44e64f16ffdb` for the [managed workspace library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/0cc2e9a61a40546f69245337814e61fb37163f40). See the [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/6b78b0d5e73eab022d6196bf6ab06b6de14dec62) and [host and recovery rules](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/3e830a9a6e7ea7e72bd23798beb86dc3b7473b41). Keep `Job` and the exact base, candidate and target from `Project::inputs` with the proposal. `Stale` requires inspection of new inputs. Source conflicts and metadata conflicts preserve both histories. Authoring or retaining a candidate grants no integration authority. Run `cargo test --manifest-path crates/mythic-workspace/Cargo.toml --locked --all-features` for [24 integration cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/65ba97eb5f4113c738369cbcd2d72011bc6004d9) and [two fault tests](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/fbe71f234e1139c9a3c6ccd09664f858712c6fa3).

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: ACT-02, ACT-03, ACT-04

## Verification

- Run UX-03 examples end to end with deterministic fake adapters
- Verify direct/delegated transitions preserve IDs, constraints, and unresolved assumptions
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Applying/validating a proposal (ACT-04), undo (ACT-05), runtime previews (ACT-06), or a universal visual programming language.

## Linked dependencies

- [UX-03](UX-03.md) — must satisfy its relevant contract before this feature is Ready.
- [DSK-03](DSK-03.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-02](MAP-02.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-02](RUN-02.md) — must satisfy its relevant contract before this feature is Ready.
