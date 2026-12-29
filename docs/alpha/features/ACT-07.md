# ACT-07: Annotate experienced alternatives with state and revision context

## Outcome

Critique of a real product experience is attached to the correct runtime state, revision, and decision.

## Context

Launching alternatives and recording subjective critique should be separate bounded implementations.

Epic: [ACT](../epics/ACT/README.md). Release: [Alpha](../README.md).

## Moat contribution

Human judgment and retained understanding remain connected to the actual product rather than disposable agent transcripts.

## Scope

- Capture annotations against candidate build/runtime/state identities
- Support optional captures with explicit live/recorded/simulated labels
- Return from critique to relevant decision/source/model context

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An annotation created while exercising a candidate preserves its revision and selected state
- [ ] **AC-02:** A capture is labeled by collection method and cannot be confused with a live runtime
- [ ] **AC-03:** The user returns to associated decision/model context without reconstructing the investigation

### Edge cases / unhappy paths

- [ ] **AC-04:** A restarted candidate does not silently rebind earlier annotations to new state
- [ ] **AC-05:** Unavailable recordings or source links retain provenance and availability markers
- [ ] **AC-06:** Private runtime payloads are omitted/redacted under configured capture policy

### Cross-cutting requirements

- [ ] **AC-07:** Annotations are keyboard accessible and remain subjective judgments rather than implementation truth
- [ ] **AC-08:** Capturing an opinion does not authorize execution or globally adopt it as a preference

## Delivery boundary

**Inputs:** Accepted, versioned outputs of ACT-06, MAP-04, UX-03, DSK-03.

**Outputs:** Critique of a real product experience is attached to the correct runtime state, revision, and decision.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/ACT/README.md
- docs/alpha/features/ACT-07.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- ACT-06 remains pending. Review annotation capture, disclosure and return to source.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- ACT-06: pending accepted artifact, interface, and revision; issue closure is insufficient.
- MAP-04 received [user acceptance](conductor://workspace?id=76e6ad04-e5c4-4bd0-aa0b-6df5deed3fd9&session=f7f5bce4-db85-45d0-9492-217c63f130c4) at `20e58b657e39c5cf7aba90ffb6682252cc0cddb5` for [`crates/mythic-decisions`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/26fd18f9dea605c6e363b2856f900ca8cad77f93). Pin the annotation to a `Reference` in `Decisions::history` and retain `Source::evidence` and optional `Source::audit` from `src/lib.rs`. Preserve conflicts and redacted or unavailable selections. Never rebind an annotation to the latest decision or infer adoption from critique. Run `cargo test --manifest-path crates/mythic-decisions/Cargo.toml --locked --test capture` for 16 passing cases including forks and redaction. The [v0 sample](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/e2f8971a4b4d5b3a60c9f1a09bafc4d91d3dec8e) supersedes decision …0010 with …0012 revision 2. The [inspector procedure](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/51428d5013b4abcb819be8d725e6245de5094c4a) accepts all 15 records and leaves three external references unknown. Only the trusted host can authenticate actions, recheck delegation and approve disclosure.
- UX-03 received maintainer approval for the [provisional direction](../../research/interaction-decision/README.md#provisional-choices) only. The [decision and review evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/b58d527091ea7710843fd57efcf42aee7ae2d976) at `b58d527091ea7710843fd57efcf42aee7ae2d976` leave the proposed change view and application UI open. Use EX-5 for annotations bound to an exact candidate, revision and observation. Exercise restart, missing media, redaction and denial of capture. The UX-02 selection replay alone cannot verify live annotations.
- The maintainer [accepted](conductor://workspace?id=93eed60d-ca24-41da-8037-5606c9632753&session=87770b53-1133-4c7f-ae34-aff90c4569ba) the [DSK-03 desktop](https://api.github.com/repos/panoptes-ai/mythic/git/trees/a293f89312e227b4c367d84160cd5998318a6db1). Trace `Field::suspend` in `src/host/field.rs` and `open` and `close` in `src/host/panels.rs`. Cancel preedit on dismissal. Preserve the original base and selection across preview changes. Only explicit copy exports the selected recording text. Check the X11 composition fallback before reusing this path. See [platform limits and recovery](../../development/desktop.md#platform-limits-and-recovery).

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: ACT-02, REL-03

## Verification

- Annotate two versions, restart one, and verify stable association after reload/export
- Test capture denial, unavailable media, keyboard navigation, and source return
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Process launch/cleanup, live team critique, global taste inference, or selecting an alternative automatically.

## Linked dependencies

- [ACT-06](ACT-06.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-04](MAP-04.md) — must satisfy its relevant contract before this feature is Ready.
- [UX-03](UX-03.md) — must satisfy its relevant contract before this feature is Ready.
- [DSK-03](DSK-03.md) — must satisfy its relevant contract before this feature is Ready.
