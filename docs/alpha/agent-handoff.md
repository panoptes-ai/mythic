# Agent pickup and Ready gate

A feature specification explains the desired result. A Ready handoff explains how an agent can start from the current repository without inventing missing product decisions or predecessor interfaces. Only features may be assigned for implementation; themes, epics, and Alpha are rollups.

## Initial pickup queue

| Feature | Work type | Independent outputs |
| --- | --- | --- |
| [UX-01](features/UX-01.md) | Discovery | Scenarios, original fixtures, rubric, baseline evidence, proposed measured budgets |
| [DSK-01](features/DSK-01.md) | Foundation implementation | Rust workspace, headless core, minimal GPUI host, macOS/Linux build checks |
| [FMT-01](features/FMT-01.md) | Contract discovery | Portable v0 schemas/semantics, valid/invalid fixtures, fixture checker, decision record |

These have complete bounded handoffs and may start in parallel in separate workspaces. Their owned paths are distinct. They are Ready to perform the assigned work, not declarations that their future design decisions are already accepted. Routine choices within each ticket's decision limits are delegated. Unavailable platform/provider access must be reported; it cannot be replaced by an invented pass.

## Source and checkout context

The specification is published in [PR #54](https://github.com/panoptes-ai/mythic/pull/54). Before merge, read the immutable specification links from the issue and use the PR's current commit as the planning baseline in an isolated branch/worktree. Do not reset an existing workspace or rewrite user changes to obtain it. After merge, use the current target branch and reconcile any later code before applying the proposed output paths. Pin the actual starting commit in the implementation PR.

Read the root Alpha document, this policy, the feature and epic, CONTRIBUTING.md, and src/README.md. The private conversation and `.context` generation scripts are not required inputs. The `.work` conversation files are not a prerequisite for implementation.

## Gate before moving a downstream feature to Ready

The issue and repository handoff must name:

1. **Starting context:** current baseline revision, current code entry points, and required documents.
2. **Accepted prerequisite artifacts:** each dependency's immutable contract/schema/fixture or merged implementation link, revision, and review/acceptance evidence. An issue being closed is insufficient.
3. **Owned outputs:** exact modules/files/interfaces or discovery deliverables; identify neighboring owners and expected consumption boundaries.
4. **Decision authority:** settled behavior, routine choices delegated to the agent, and remaining consequential questions. Unknown contracts block implementation; they do not license an agent to invent them.
5. **Behavior examples:** concrete valid/invalid inputs and observable expected results, including concurrency/failure examples where relevant.
6. **Verification:** runnable commands against actual tooling or precise manual steps, fixture locations, expected exit/results, and required OS/provider access. A command for a tool the ticket creates is labeled as such.
7. **Completion evidence:** an AC-to-result table, exact tested revision, logs/fixtures, known failures, and evidence needed for direct successors.

All mandatory input contracts must be accepted and linked, and implementation access must be sufficient for the planned work. If final platform verification requires another environment, identify how it will run and keep completion blocked until evidence exists. Discovery tickets can be Ready with product questions to answer when their bounded deliverable and decision authority are explicit.

The reviewer/maintainer records the readiness check in the issue and updates the manifest handoff state and GitHub Status together. No automated transition from closed prerequisites to Ready is implied. If code or contracts drift after readiness, return the ticket to Backlog or refresh the packet before pickup.

## Required completion handoff

Before a feature is marked Done:

- Link implementation/specification commit and PR, schema/interface versions, commands and outcomes, and one evidence row per acceptance criterion.
- Record new or changed decisions and their acceptance status. A proposal is not accepted merely because an agent authored it.
- For **every direct successor** listed in the ticket, replace that dependency's pending entry with the accepted artifacts and revision, identify code entry points and changed interfaces, and retain any other blockers.
- Revisit examples and verification commands affected by the new output; record incompatibilities rather than silently broadening scope.
- Run `cargo run --manifest-path tools/factory/Cargo.toml --locked -- validate-roadmap`, review the actual semantic handoff, and synchronize issue bodies/links. The validator checks completeness of metadata, not whether evidence is trustworthy.
- Do not mark a successor Ready until its entire packet passes the gate. Never mark a rolled-up epic complete solely because a feature is closed.

## Handoff data

Each feature in `roadmap.json` has a `handoff` object. `state` is `ready` or `blocked`; `kind` distinguishes discovery from implementation. Pending dependencies explicitly have no accepted artifact or revision. They must be filled using real predecessor outputs. Ready tickets include owned deliverables, actionable steps, examples, verification commands, decision limits, and a successor handoff. Runtime status and handoff state are different: a Ready packet can later be In progress/In review/Done.

Do not insert plausible-looking paths, API signatures, or successful test results just to satisfy the metadata gate. If acceptance changes, update the feature, coverage matrix, and dependencies with a recorded rationale first.
