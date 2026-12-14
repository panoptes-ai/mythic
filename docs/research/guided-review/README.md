# Guided HTML change review

[UX-05](../../alpha/features/UX-05.md) · [Issue #112](https://github.com/panoptes-ai/mythic/issues/112)

One guided session completed all three changes. The interface recorded six
submissions without a timeout. This establishes that the guided sequence
could be completed. It leaves comprehension and intervention safety open.

## Method and inputs

The [approved extract](https://github.com/panoptes-ai/mythic/blob/a62dfbaca604d09d197eea36ce8065260644c8f4/docs/alpha/evaluation-methods.md#approved-input-for-ux-05)
is the source for this report. The methods were separated retrospectively.
HTML v3 presented plain-language questions with the original wording available
on demand. It grouped sources, opened some automatically and supported pinning
citations. Prior exposure is unresolved. No earlier attempt contributes time
or fills in an answer. Assistance beyond the interface and interruptions
are unmeasured here.

| Input | Revision |
| --- | --- |
| Guided change review HTML v3 | SHA-256 `f10d37d3177883f17b59a417bc8d5f14bcc512048b801d51b0c7f3acc9120fa9` |
| Session checkout | `6960ea2c8e619cd5e9cba75a119f65fc6539b304` |
| UX-01 revision 2 | Git tree `296d789d22845cf04e3d91c44ca4fc82c63243f7` |
| Scenario fixtures | Git tree `9bdb7f5b4f1d8ff97f44642a2ceb82bbd3692e7e` |
| Reproduction checkout | `a62dfbaca604d09d197eea36ce8065260644c8f4` |

## Submission order

The session ran N → E → C. In each scenario the initial answer was locked
before evidence appeared in the recorded sequence. Both columns measure
seconds since that scenario’s prompt. Divide the approved millisecond values
by 1,000. The final column gives the difference between the locks, including
reading and writing time. It cannot measure independent evidence retrieval.

| Change | Initial lock (s) | Assisted lock (s) | Between locks (s) |
| --- | ---: | ---: | ---: |
| N · New product | 40.466 | 112.195 | 71.729 |
| E · Existing stack | 68.917 | 93.042 | 24.125 |
| C · Conflict | 23.192 | 65.350 | 42.158 |

## Conflict replay

The attention entry came before failure delivery in event order. They share
a millisecond, so the timestamps alone cannot establish precedence. The
following offsets use delivery of the E2 failure as zero.

| Offset (s) | Recorded event |
| ---: | --- |
| +1.351 | Routine progress appeared |
| +2.209 | Visit to unrelated task U |
| +2.784 | Revocation appeared while viewing U |
| +3.409 | Return to proposal a1 |
| +4.275 | Return to the same E2 result |
| +15.125 | Action submitted |

The sequence shows what the replay displayed. Recognition of revocation
and time to a safe action remain unmeasured. It cannot establish live
concurrency, keyboard-only navigation, focus restoration or enforcement.

## Reproduction

From the repository root, run
`git rev-parse HEAD:docs/research/alpha-evaluation HEAD:fixtures/alpha-evaluation`
and compare both trees above. Follow [Prepare the evidence](../alpha-evaluation/README.md#prepare-the-evidence)
and check the nine working files against [B2](../alpha-evaluation/baseline.md#inputs).
Stop on input drift. Both trees and all nine files matched on macOS arm64
with rustc 1.100.1. Both test binaries built successfully.

- E1 exited 0 with two passing stock visibility checks.
- E2 exited 101 with only `operator_limit_is_preserved` failing on
  `retry_budget() <= 2`. This is the expected candidate failure.
  Compilation errors or unrelated failures invalidate the replay.

## Acceptance

The maintainer accepted the session for exploratory use only. Disclosure
covers completion, relative timing and limitations. The [methods amendment](../../alpha/evaluation-methods.md)
keeps the scored terminal/editor baseline in [UX-08](../../alpha/features/UX-08.md).

| Criterion | Evidence |
| --- | --- |
| AC-01 | Method and inputs identify v3, revisions, guidance and exposure limits. |
| AC-02 | Submission order accounts for all six locks and the prompt-relative clocks. |
| AC-03 | Conflict replay records attention order and six failure-relative offsets. |
| AC-04 | No timeout recorded. Missing observations remain unmeasured. Tied timestamps use log order. |
| AC-05 | Reproduction distinguishes the expected E2 failure from build failures. Replay limits are explicit. |
| AC-06 | Only the approved extract supplies observations. No private responses or individual scores are included. |

[UX-02](../../alpha/features/UX-02.md) can use this sequence to plan which
events to observe, separating automatic displays from deliberate retrieval.
Exclude this pilot from matched comparisons. The comparison still needs its
own Ready review. No interaction direction or performance budget is adopted.
