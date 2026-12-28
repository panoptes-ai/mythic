# [ALPHA] Mythic alpha

[GitHub project](https://github.com/orgs/panoptes-ai/projects/7) · [Alpha root issue](https://github.com/panoptes-ai/mythic/issues/1) · [Issue index](github-index.md)

## Outcome

A single developer can use Mythic to build Mythic while local agents execute in parallel. They can explain how a feature works today, decide how it should change and verify what users actually experience. Another developer can inspect that reasoning and its evidence from a clean checkout, even without Mythic or the original conversations.

## Developer experience

Keep everyday work at least as easy as it is in the developer’s familiar Conductor and Cursor workflows. Starting an agent, switching tasks, editing code, running a check and reviewing a diff should feel familiar. A small fix should stay small. No one should have to maintain a product model by hand to get work done.

Make the first useful action obvious and repeated work fast. Let developers learn shortcuts while using the visible controls, go straight to an exact location and return without losing their place. Keep the affected revision, the evidence behind a claim and the consequences of acting clear on every path.

Mythic’s value should become clear when a developer needs to answer two harder questions.

- **Product understanding.** How does this feature work across the product? Follow a user action through the responsible components to the decisions, constraints and runtime evidence behind it. Surface when concurrent changes undermine an earlier assumption, even if the files merge cleanly.
- **Product engineering.** What should we change for the user, and how will we know it helped? Compare approaches, identify what must keep working, direct the implementation and check the combined result against the intended outcome. Carry the decision and any remaining uncertainty into the next change.

Use the [developer experience guide](developer-experience.md) to refine the interaction on each change. Check first use, expert navigation and product judgment separately. The guide includes the offline prototype, research and repeatable checks.

## Planning authority and status

This is the **Alpha** root artifact and program issue. All themes, epics, and feature tickets in this plan roll up here through native GitHub parent/sub-issue relationships. The roadmap is capability-based, not date-based. Feature definitions are proposed delivery specifications derived from confirmed product direction; listing them does not imply their implementation or UX is already accepted. The [evaluation methods](evaluation-methods.md) use the maintainer as the sole survey participant and allow self-scoring. UX-08 records the approved guided walkthrough and its limits. UX-02 explores concepts and UX-06 tests a real change. UX-03 can propose a provisional direction from those two studies. UX-07 and the REL-03 release evaluation use the UX-08 reference. Fresh cases are required to measure unaided judgment.

## Confirmed alpha boundary

- Single user; local agent execution. Provider inference can be remote through user-owned access.
- Rust with GPUI; macOS and Linux. Exact supported OS/CPU/GPU matrix is established and tested during delivery.
- Codex and Claude first through supported bring-your-own-access mechanisms; an open contract enables other adapters without promising identical model capabilities.
- New and existing repositories with no language/framework gate. Semantic analysis depth and uncertainty remain explicit.
- Open, versioned Mythic format and contract mapped onto Git; .mythic is the proposed tracked layout to formalize in GIT-01.
- Direct and delegated control across abstraction levels, living evidence, inspectable authority, configurable interruptions, and portable product understanding.
- Shared/implied taste informs the model, but live multi-user collaboration is not in alpha.

## Moat contribution

Our hypothesis is that each verified change makes the next product decision easier to get right. In [the waiting task](product-judgment.md#two-diffs-one-product-question), two individually plausible changes can give users conflicting answers about whether a job has stopped. Can the developer catch that conflict, choose a remedy and verify it across both changes?

[Evaluate everyday usability and product judgment separately](evaluation-methods.md#everyday-work-and-product-engineering). Faster lookup alone leaves the judgment hypothesis open.

## Theme rollup

- [Understanding and creative control](themes/experience/README.md): Engineers understand and shape product evolution through evidence-backed participation, without a prescribed chat-first workflow.
- [Portable knowledge and trust](themes/knowledge/README.md): Intent, architecture, changes, authority, and evidence retain identity and history outside the app.
- [Local parallel agent execution](themes/execution/README.md): Codex and Claude execute locally through a common contract with configurable authority and reliable lifecycle control.
- [Configuration and alpha readiness](themes/readiness/README.md): One developer can use Mythic to build Mythic on macOS and Linux with recovery, portability, and understandable limits.

## Capability sequence

These are dependency-aware workstreams, not twelve mandatory serial phases. UX research, the Rust host, open schemas, and provider feasibility can start independently. Foundation prerequisites gate execution and evidence; the selected UX gates interactive delivery; end-to-end evidence gates release.

- **UX — [Discover a participatory interaction model](epics/UX/README.md):** Contrasting concepts and an immediate/delayed understanding protocol establish a provisional interaction direction and predeclared evaluation rubric without hard-coding a dashboard.
- **DSK — [Establish the Rust and GPUI desktop foundation](epics/DSK/README.md):** macOS and Linux hosts support the selected interaction primitives under recorded load and input/accessibility checks.
- **FMT — [Establish the open Mythic format and contract](epics/FMT/README.md):** Published schemas, fixtures, migrations, and a validator round-trip records without requiring the desktop app.
- **GIT — [Preserve product knowledge through Git and external change](epics/GIT/README.md):** A clean checkout recovers records, external edits invalidate affected claims, and concurrent metadata changes preserve conflicts.
- **SEC — [Enforce local authority and evidence integrity](epics/SEC/README.md):** Platform enforcement, credential isolation, running-task revocation, provider-egress controls, hostile-context handling, and audit integrity limits pass explicit adversarial fixtures.
- **RUN — [Operate independent local agent tasks](epics/RUN/README.md):** Parallel tasks remain isolated, observable, cancellable, and recoverable with explicit unknown states after interruptions.
- **CDX — [Integrate Codex through the open contract](epics/CDX/README.md):** A real Codex task can run, cancel, emit evidence, and report unsupported capabilities through the common contract.
- **CLD — [Integrate Claude through the open contract](epics/CLD/README.md):** A real Claude task passes the shared adapter conformance suite and records capability or authentication limitations honestly.
- **MAP — [Maintain living product and architecture understanding](epics/MAP/README.md):** Users can construct/correct semantic responsibility, flow, and authority models; capture decisions without false acceptance; trace actual execution; and navigate product changes with revision-specific evidence and freshness.
- **ACT — [Shape and verify changes across abstraction levels](epics/ACT/README.md):** A user authors a cross-layer change, experiences alternatives, delegates implementation, exercises independent checks, observes reconciled reality, and reverses a reversible change without losing history.
- **CFG — [Make daily operation configurable and portable](epics/CFG/README.md):** New and existing repositories are usable without framework gates; preferences and exports behave predictably outside the app.
- **REL — [Prove and distribute the self-hosted alpha](epics/REL/README.md):** Published alpha evidence covers the end-to-end outcome, declared compatibility matrix, installer checks, and remaining limitations.

## Alpha acceptance gates

- The user can explain a real product change, affected architecture, and decision rationale with inspectable evidence, including honest unknowns.
- Both new and existing projects reach that experience without framework exclusion.
- Codex and Claude execute real local tasks concurrently through the contract; authority, cancellation, and recovery are verified.
- Direct code changes and higher-level intervention converge on versioned proposals, implementation evidence, and verification without silently merging competing states.
- Records survive a clean checkout and are inspectable without the desktop or original chat; shared exports preserve provenance and explicit redactions.
- macOS and Linux input/accessibility, integrity, recovery, packaging, and measured performance gates pass on a documented support matrix.
- The operator can configure attention and autonomy separately; meaningful UI activity does not routinely stop unrelated execution.
- Decision capture distinguishes suggestions, explicit adoption, delegated authority, rejection, and silence; no implicit acceptance.
- Semantic architecture includes responsibilities, flows, and authority, with observed runtime traces distinguished from inference.
- Higher-level edits complete the proposal → implementation → independent verification → reconciliation loop, with reversible changes undoable through recorded compensation.
- Actual product alternatives can be experienced and critiqued; the user’s retained understanding is evaluated separately from assisted lookup.
- Running-task revocation and provider-bound context controls pass hostile-input and sensitive-data fixtures in supported harness modes.
- REL-03 demonstrates self-development using Mythic, with an accepted UX-08 reference, a comparability assessment and the UX-04 evaluation.

## Required ticket contract

Every feature includes outcome, context, moat contribution, scope, numbered acceptance criteria with happy and unhappy paths and cross-cutting requirements, verification, exclusions, and linked dependencies. A feature is independently deliverable once its declared dependencies are satisfied. Acceptance must have evidence; closing an epic requires its exit criteria, not just child counts.

## Traceability and execution rules

- Repository specifications and full GitHub issue bodies mirror one another. Stable IDs enable reconciliation without duplicate issues.
- Native hierarchy: Alpha → theme → epic/capability milestone → feature.
- All entries use the GitHub milestone `alpha` for release scope. Epic issues represent capability milestones; themes are product groupings, not dates.
- Backlog → Ready → In progress → In review → Done. Proposed planning state is distinct from execution status.
- Ready requires the complete [agent handoff gate](agent-handoff.md), not merely closed dependencies. UX-01, DSK-01, and FMT-01 are the initial Ready queue; others require enrichment against accepted predecessor artifacts. No automatic Ready promotion is assumed.
- Parallel tasks must respect dependency boundaries and avoid duplicate ownership. Tests and documentation belong to the feature that requires them; release-level verification does not replace feature checks.
- New implementation decisions must be recorded explicitly. Unresolved performance thresholds are established in UX-01 before evaluation, not chosen after seeing results.

## Requirement coverage

The [requirement-to-acceptance matrix](coverage.md) maps confirmed requirements to numbered criteria and verification owners. The [refinement notes](refinement.md) explain changed ownership and remaining discovery gates.

| Requirement | Primary delivery owners |
| --- | --- |
| Participate and understand, rather than skim summaries | UX-01–03, UX-05–08, DSK-02, ACT-01–03 |
| Product change ↔ architecture ↔ decision | MAP-01–03, ACT-03, REL-03 |
| Living versioned evidence and auditability | FMT-01–03, GIT-01–03, SEC-03, MAP-03 |
| Precise control and fluid delegation | FMT-02, SEC-01–02, ACT-01–02 |
| Parallel local Codex/Claude execution | RUN-01–04, CDX-01–02, CLD-01–02 |
| Taste and direction without mandatory formalization | UX-03, ACT-02 |
| Configurable defaults and non-interference | CFG-02, RUN-03–04, REL-01 |
| New/existing projects and flexible stack support | MAP-01, CFG-01 |
| Portable outside Mythic | FMT-03, GIT-01, CFG-03 |
| Rust/GPUI, macOS/Linux | DSK-01–03, REL-01–04 |

## Out of scope

Windows, live team collaboration, remote agent execution, additional first-party provider implementations, a replacement for Git, enterprise administration, and universal semantic certainty. An open adapter specification is in scope; universal model performance is not. No billing platform or marketplace is required for this alpha.

## Agent pickup

See the [pickup policy](agent-handoff.md) and each ticket’s Agent handoff section. Initial Ready work is UX-01, DSK-01, and FMT-01. All other feature packets are explicitly blocked until accepted prerequisite artifacts, concrete code boundaries, examples, and runnable verification are supplied. Each predecessor owns enrichment of its direct successors before completion.

## Open implementation decisions

Selected interaction model; exact schema/layout; supported provider harness versions and subscription access paths; OS/CPU/display/GPU support matrix; enforceable local policy mechanisms; quantitative performance budgets; evidence retention and redaction; packaging/signing availability. These are assigned to discovery or delivery tickets rather than hidden assumptions.

## Verification

The release root is accepted only with linked evidence from REL-01 through REL-04 and feature-specific checks. Retain failed or inconclusive evidence, declared limitations, and pending blockers. No dates or invented completion states are assigned.

## Linked dependencies

The root depends on completion of all twelve epic exit criteria. Native child relationships and linked feature dependencies provide the detailed graph.
