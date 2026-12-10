# UX-01 candidate handoff

Refs #18. This is a proposed artifact packet awaiting maintainer acceptance, not
feature completion. Input baseline: d2599c7eaece86f9653572a860257950d63170b0.
Tested fixture blobs and commands: [baseline B1](baseline.md). The delivery commit
pins this document, the protocol, all scenarios and fixtures together.

| Criterion | Candidate evidence | Limit |
| --- | --- | --- |
| AC-01 | Three scenario files, original source/record fixtures, common rubric | Independent human run pending |
| AC-02 | Every prompt asks what/how/why; separate correctness/explanation/evidence scores | Author feasibility scores only |
| AC-03 | E key and B1 explicitly retain unknown rationale | No invented revenue rationale rewarded |
| AC-04 | Existing Elixir and C failed retry proposal/competing branch | Unfamiliar human and real concurrency untested |
| AC-05 | Revision 1 fixed scoring and provisional budgets; B1 retains failed E2 and unknowns | Product-lead budget acceptance pending; no comparison run |
| AC-06 | C combines attention, keyboard and independent progress in one task | Native execution pending |

## Decisions

Original fixture choice, wording and rubric fall within delegated discovery scope.
Numerical budgets are proposed, fixed for future comparisons, and require explicit
acceptance; they are not universal performance commitments. No application UI,
runtime format, authority mechanism or final interaction direction is selected.

## Direct successors — acceptance pending

Both successors remain blocked. After explicit acceptance, reserve `handoffs` and
record immutable delivery-commit links in **both** repository packets/roadmap and
GitHub issue bodies. FMT-01 currently owns that supplemental scope; no shared alpha
metadata was edited or acceptance fabricated in this candidate.

| Successor | Artifacts to consume after acceptance | Remaining blockers |
| --- | --- | --- |
| UX-02 (#19) | README revision 1, three scenarios, fixture blobs, baseline B1 and proposed budgets | Maintainer acceptance, independent human baseline, explicit concept deliverable paths/procedures and reviewed factory scope; HTML approval before application UI edits |
| UX-04 (#55) | Same rubric and unknown/conflict keys; B1 limitations distinguish lookup from retained understanding | Accepted UX-02/UX-03 direction and independently designed delayed-retention protocol; complete Ready packet and reviewed factory scope |

Acceptance must identify artifact revision, approving actor and evidence. Do not
mark successors Ready merely because these files exist or a PR merges. Integration
and completion remain blocked until truthful acceptance evidence and successor
updates exist. Keep this task owned or explicitly release it with a preservation
reference; stale ownership is not permission for another worker to take it.
