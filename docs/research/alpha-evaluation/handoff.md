# UX-01 candidate handoff

[UX-01](../../alpha/features/UX-01.md) · Refs #18. Starting main
`28d4a3b71248ea58a4f9cedbe4062dea611d630f`. [Revision 2](README.md) supersedes
revision 1 for future runs. [Baseline B2](baseline.md) pins the prompts and
fixtures by Git blob and retains the earlier run separately.

| Criterion | Evidence | Limit |
| --- | --- | --- |
| AC-01 | [Manifest](README.md#scenario-manifest), six hashed inputs and [common rubric](README.md#fixed-scoring-rubric) exercised in B2 | Author had seen the keys |
| AC-02 | [Assisted answers](baseline.md#assisted-answers) trace what, how and why to specific revisions | Unaided recall unmeasured |
| AC-03 | [E](scenarios/existing-stack.md) separates predicted IDs from missing revenue evidence and approval | No Elixir execution |
| AC-04 | E uses existing Elixir code. [C](scenarios/conflict.md) retains competing proposals and [observed E2 failure](baseline.md#executed-evidence) | Operator unfamiliarity and live concurrency untested |
| AC-05 | [Fixed budgets](README.md#predeclared-provisional-budgets) and [scores](baseline.md#author-scoring) preserve failure and uncertainty | No comparison or product-lead budget approval |
| AC-06 | [C delivery](README.md#c-event-delivery) sets attention before E2 and requires keyboard return to a1 after U and revocation | B2 replayed the order only |

## Decisions and successors

Revision 2 removes answer summaries from participant inputs, supplies captured
Rust results and stages C. It keeps the five scoring dimensions and numerical
targets. The targets remain proposals for product-lead review. No application UI,
runtime contract or product direction is selected.

Both successors remain blocked. After maintainer acceptance, reserve `handoffs`
and record the actor, review evidence and immutable artifact links in both
successor packets, the roadmap and corresponding GitHub issues.

| Successor | Inputs to carry forward | Remaining blockers |
| --- | --- | --- |
| [UX-02](../../alpha/features/UX-02.md) (#19) | Revision 2 prompts, fixtures, captured outputs, C sequence, scoring and provisional budgets | Accepted UX-01, independent human baseline, reviewed concept scope, paths, procedures and decision limits. Application UI edits require separate HTML approval |
| [UX-04](../../alpha/features/UX-04.md) (#55) | Same keys and rubric, with B2 limitations on assisted retrieval | Accepted UX-01 and UX-03, reviewed scope and a Ready packet for independent and delayed testing |
