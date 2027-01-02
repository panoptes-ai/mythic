# REL-03: Use Mythic to deliver a real Mythic change and evaluate understanding

## Outcome

The intended user demonstrates the alpha value while using Mythic to build Mythic.

## Context

The defining outcome is understanding product change, architecture, and decision provenance while agents build.

Epic: [REL](../epics/REL/README.md). Release: [Alpha](../README.md).

## Moat contribution

Daily use validates that understanding and control scale with agent throughput rather than becoming a bottleneck. This feature contributes by delivering: the intended user demonstrates the alpha value while using Mythic to build Mythic.

## Scope

- Execute a real nontrivial Mythic feature through both providers and the selected interaction
- Evaluate understanding against UX-01 before/after work
- Record decisions, evidence, usability problems, and remaining limitations

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** The user explains what changed, how affected architecture works, and which decisions drove it with evidence
- [ ] **AC-02:** They intervene at more than one abstraction level and export the resulting explanation
- [ ] **AC-03:** A fresh decision is captured during work without promoting an unaccepted suggestion; its implemented effect is traced through an exercised runtime behavior
- [ ] **AC-04:** Link the approved UX-08 walkthrough and assess comparability with the maintainer’s release run. The finalized UX-04 immediate/delayed explanation and transfer protocol must pass its predeclared rubric with assisted lookup scored separately.
- [ ] **AC-05:** The user compares actual product alternatives, adopts a judgment, completes a higher-level change, and reverses a reversible effect with retained history

### Edge cases / unhappy paths

- [ ] **AC-06:** Missing rationale and failed verification are correctly identified
- [ ] **AC-07:** Failure to meet the rubric leaves the alpha gate open with specific follow-up issues

### Cross-cutting requirements

- [ ] **AC-08:** Retain unsuccessful interventions and uncertainty alongside successes; the evaluator must distinguish understanding from evidence lookup.
- [ ] **AC-09:** The demonstration uses the same released contracts and enforcement as normal users, with no undocumented manual repair.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of ACT-02, ACT-03, CFG-03, REL-01, REL-02, UX-04, MAP-06, ACT-04, ACT-05, ACT-06, MAP-07, MAP-08, ACT-07, UX-08.

**Outputs:** The intended user demonstrates the alpha value while using Mythic to build Mythic.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/REL/README.md
- docs/alpha/features/REL-03.md
- CONTRIBUTING.md
- src/README.md
- docs/alpha/evaluation-methods.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- ACT-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- ACT-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- CFG-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- REL-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- REL-02: pending accepted artifact, interface, and revision; issue closure is insufficient.
- UX-04: pending accepted artifact, interface, and revision; issue closure is insufficient.
- MAP-06: pending accepted artifact, interface, and revision; issue closure is insufficient.
- ACT-04: pending accepted artifact, interface, and revision; issue closure is insufficient.
- ACT-05: pending accepted artifact, interface, and revision; issue closure is insufficient.
- ACT-06: pending accepted artifact, interface, and revision; issue closure is insufficient.
- MAP-07 received [user acceptance](conductor://workspace?id=42cd79e6-c66a-4479-8d9c-a099159dfa17&session=81dc5150-f289-4283-ae58-fb39fe7cfb38) at `2533c4d90bfe08d61312f5ee734a04e8d3b54008` for the [headless analysis library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ed9ecd114071ae101d76467ab090ad2378aeed56). See [Analysis::draft and Draft::validate](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/de237af3cdf1ceb5f078745461f7645dc430e658) and the [rules and limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/f832a5a08bee46ef6cfdf9642202d499ef9fcf25). Run `cargo test --manifest-path crates/mythic-analysis/Cargo.toml --locked --test analysis` for [22 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/02f026bf8436346437e0406435916214797c517b) on macOS and Linux. Replay the [catalog, pipeline and unfamiliar assembly](https://api.github.com/repos/panoptes-ai/mythic/git/trees/adf69ca0f9543451819a826d76bbb9bad4c27af3). Expect five proposals, including two competing owners and an attributed decision statement. The offline context simulation supplies no live provider or self-hosting evidence.
- The maintainer [accepted MAP-08](conductor://workspace?id=24f1d29f-e02e-4af1-a0d7-b16031a5f313&session=35d52d77-bc5b-474a-98c9-77700d04af4d) for the [native Dispatch preview](https://api.github.com/repos/panoptes-ai/mythic/git/trees/75c600ece919c7cde4b17905861909723afab4f2). Repeat the [keyboard and refresh checks](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/13a833cd5ad61b3306c7bab442b276f9daf0a693) with `--architecture`. Pin 23 r1 and 25 r1, save and accept a suggestion, then simulate a competing suggestion, rename and denial. Check focus, exact revisions, undo and source recovery. This fixed sample supplies no evidence of real delivery. Verify Mac keyboard and VoiceOver, Orca announcements, Wayland composition and physical graphics separately.
- ACT-07: pending accepted artifact, interface, and revision; issue closure is insufficient.
- UX-08 received [maintainer approval](https://github.com/panoptes-ai/mythic/blob/36dae26e498feaf8458d16e5ab12306411904417/docs/alpha/evaluation-methods.md#surveys-for-one-developer) for the [guided reference](../../research/human-baseline/README.md) at [tree `4b1dbdf42f4634ccbcc1dd86d65299c6dc17b322`](https://api.github.com/repos/panoptes-ai/mythic/git/trees/4b1dbdf42f4634ccbcc1dd86d65299c6dc17b322). Use the six lock times and conflict replay as observations from one session. Prior exposure is unresolved. Automatic displays and action submission cannot establish independent retrieval, recognition or safety. The maintainer is the sole participant and may self-score. Check comparability against the release task. Keep UX-04 immediate and delayed testing on the actual build. Other release prerequisites remain pending.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-04

## Verification

- Retain an end-to-end recording, linked revisions, verification, and evaluation results
- Report routine workflow friction separately from the product decision. Trace the user need, affected components, tradeoff and observed outcome on the combined revision. Identify any unverified benefit.
- Reproduce the explanation from a fresh checkout without the original agent chats
- Execute UX-04 without revealing agent explanations before independent answers; retain negative and inconclusive results
- Demonstrate the full capture → model → proposal → implementation → runtime verification → reconciliation → undo chain with original source references
- Verify the UX-08 revision and record prior exposure. Never use guided timings as unaided scores. Record any mismatch in tasks, timing or assistance and request a revised experiment if comparison fails or remains inconclusive.
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Generalized learning-science claims from one developer or adding live collaboration.

## Linked dependencies

- [ACT-02](ACT-02.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-03](ACT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [CFG-03](CFG-03.md) — must satisfy its relevant contract before this feature is Ready.
- [REL-01](REL-01.md) — must satisfy its relevant contract before this feature is Ready.
- [REL-02](REL-02.md) — must satisfy its relevant contract before this feature is Ready.
- [UX-04](UX-04.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-06](MAP-06.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-04](ACT-04.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-05](ACT-05.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-06](ACT-06.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-07](MAP-07.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-08](MAP-08.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-07](ACT-07.md) — must satisfy its relevant contract before this feature is Ready.
- [UX-08](UX-08.md) — must satisfy its relevant contract before this feature is Ready.
