# MAP-06: Correlate observed execution with architecture claims

## Outcome

The operator can follow an actual executed flow and distinguish observations from inferred architecture.

## Context

Following behavior was one of three confirmed modes of doing. Passing test output alone does not explain where an action traveled.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. The operator can follow an actual executed flow and distinguish observations from inferred architecture.

## Scope

- Define an open observation-import contract for spans/events and source mappings
- Capture a bounded instrumented fixture execution and support externally supplied trace evidence
- Navigate observed events against the matching revision and architecture model

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An action in a running fixture yields an ordered or causally linked trace navigable to components and decision links
- [ ] **AC-02:** Trace evidence identifies build/source revision, environment, collector, and collection interval
- [ ] **AC-03:** Observed calls/data transitions are shown separately from unobserved inferred edges

### Edge cases / unhappy paths

- [ ] **AC-04:** Missing spans, clock skew, and unsupported instrumentation show incomplete coverage rather than a fabricated total order
- [ ] **AC-05:** Events from another revision or concurrent workspace cannot be attached as current evidence
- [ ] **AC-06:** Sensitive payloads are excluded/redacted at collection, with coverage impact visible

### Cross-cutting requirements

- [ ] **AC-07:** Trace collection is opt-in/configurable, bounded, and subject to local execution and provider-egress policy
- [ ] **AC-08:** The import format is project-independent; unsupported auto-instrumentation must not block opening or modeling a project

## Delivery boundary

**Inputs:** Accepted, versioned outputs of MAP-05, ACT-03, MAP-07, MAP-08.

**Outputs:** The operator can follow an actual executed flow and distinguish observations from inferred architecture.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-06.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- ACT-03 remains pending. Review opt-in collection, revision correlation and redaction before opening a factory scope.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- MAP-05 received [user acceptance](conductor://workspace?id=e492ca49-5a93-4679-8b56-e1e679f4205a&session=b82003ac-f0c0-4214-b48e-e3a2e59e25fa) at `059fd714286a75c42ea44bc3e37d933c9aac9db3` for [semantic relationships v1](https://api.github.com/repos/panoptes-ai/mythic/git/trees/06bc9f59db7b49ddbfc8a9914b9141d18476a2ca). Use [Context::validate](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/2aa75ca9f018231db45653a48611b47f66a34978) with the matching report and v0 snapshot. For `observed_flow`, bind approved bytes independently to the exact assertion using `InputKind::Observation`. Require current explicit, available, observed or verified evidence with matching digest. See [evidence validation](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/993a7d80c5dcbea8b1521d7408f7fdbf4745256e). Only synthetic observations were tested. MAP-06 owns actual capture and correlation. Run `cargo test --manifest-path crates/mythic-relationships/Cargo.toml --locked --test relationships` for [23 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/88c693a5e706c55ac6f9c7f08424fe0179b85098) on macOS and Linux.
- ACT-03: pending accepted artifact, interface, and revision; issue closure is insufficient.
- MAP-07 received [user acceptance](conductor://workspace?id=42cd79e6-c66a-4479-8d9c-a099159dfa17&session=81dc5150-f289-4283-ae58-fb39fe7cfb38) at `2533c4d90bfe08d61312f5ee734a04e8d3b54008` for the [headless analysis library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ed9ecd114071ae101d76467ab090ad2378aeed56). See [Analysis::draft and Draft::validate](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/de237af3cdf1ceb5f078745461f7645dc430e658) and the [rules and limits](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/f832a5a08bee46ef6cfdf9642202d499ef9fcf25). Run `cargo test --manifest-path crates/mythic-analysis/Cargo.toml --locked --test analysis` for [22 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/02f026bf8436346437e0406435916214797c517b) on macOS and Linux. Keep the rule and directed UTF-8 spans with each inferred flow. Neither a declaration nor a statement can supply observed execution. Correlate independent runtime evidence at the inspected revision.
- The maintainer [accepted MAP-08](conductor://workspace?id=24f1d29f-e02e-4af1-a0d7-b16031a5f313&session=35d52d77-bc5b-474a-98c9-77700d04af4d) for the [native Dispatch preview](https://api.github.com/repos/panoptes-ai/mythic/git/trees/75c600ece919c7cde4b17905861909723afab4f2). In the [window-local model](https://api.github.com/repos/panoptes-ai/mythic/git/trees/0a2ace6c6de5b68a59d85beb61b5e1d5719720a0), record 27 r1 is a low-confidence inference from an include. Record 28 r1 refers to synthetic event 7, one transfer from Gateway to Spool. Neither establishes queue ownership, wait time or expiry. Inspect both with `cargo run --release --locked -p mythic-desktop -- --architecture`. The preview collects no live events.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-03

## Verification

- Run a fixture across two components, drop/reorder spans, and verify navigation and coverage warnings
- Import a trace for a prior revision and verify it stays attached there while live work advances
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Universal auto-instrumentation, production observability hosting, or treating every runtime as instrumentable.

## Linked dependencies

- [MAP-05](MAP-05.md) — must satisfy its relevant contract before this feature is Ready.
- [ACT-03](ACT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-07](MAP-07.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-08](MAP-08.md) — must satisfy its relevant contract before this feature is Ready.
