# Maintainer walkthrough reference

[UX-08](../../alpha/features/UX-08.md) · [Issue #118](https://github.com/panoptes-ai/mythic/issues/118)

**Approved for reuse.** The [maintainer’s decision](https://github.com/panoptes-ai/mythic/blob/36dae26e498feaf8458d16e5ab12306411904417/docs/alpha/evaluation-methods.md#surveys-for-one-developer)
accepts the completed walkthroughs. The maintainer is the only participant
needed in future surveys and may self-score. No repeat session is needed.

This report uses the [permitted v3 extract](https://github.com/panoptes-ai/mythic/blob/19bb5b95d6d869d9047f8c8ad90f88f1f2e3b2ac/docs/alpha/evaluation-methods.md#approved-input-for-ux-05).
It describes the same session as UX-05. Count it once. The guided chat
provides qualitative context only. No independent terminal study took place.

## What the walkthrough establishes

One developer finished N → E → C with no recorded timeout. In each scenario
the log places the initial submission before evidence release and the
assisted submission after inspection. Times start at each scenario’s prompt.
Subtract the first lock from the second and divide milliseconds by 1,000
to reproduce the last column.

| Scenario | Initial lock (s) | Assisted lock (s) | Between locks (s) |
| --- | ---: | ---: | ---: |
| N · New product | 40.466 | 112.195 | 71.729 |
| E · Existing stack | 68.917 | 93.042 | 24.125 |
| C · Conflict | 23.192 | 65.350 | 42.158 |

The interface paraphrased the prompts, offered the original wording,
grouped files and supported pinned citations. Some files opened automatically.
The intervals include reading and writing. They cannot measure independent
lookup speed. Prior exposure is unresolved. Correctness, errors in judgment
and scores remain unmeasured here.

### Conflict replay

The attention entry came first in log order, in the same millisecond as
failure delivery. Use delivery as zero and divide the recorded offsets by
1,000. The sequence distinguishes seeing an event on the tape from acting
safely in response.

| Seconds from failure | Recorded event |
| ---: | --- |
| 0.000 | Attention entry, then E2 failure |
| 1.351 | Routine progress on unrelated work |
| 2.209 | Visit to U |
| 2.784 | Revocation while at U |
| 3.409 | Return to a1 |
| 4.275 | Return to E2 |
| 15.125 | Action submitted |

Recognition of revocation, action safety and time to a safe intervention
remain unknown. Replay cannot verify live focus, keyboard-only operation,
concurrency or enforcement.

## Reproduction

| Input | Revision |
| --- | --- |
| Guided HTML v3 | SHA-256 `f10d37d3177883f17b59a417bc8d5f14bcc512048b801d51b0c7f3acc9120fa9` as recorded in the extract |
| Session checkout | `6960ea2c8e619cd5e9cba75a119f65fc6539b304` |
| Reproduction checkout | `36dae26e498feaf8458d16e5ab12306411904417` · macOS 27.3.1 arm64 · rustc 1.100.1 |
| UX-01 revision 2 | `296d789d22845cf04e3d91c44ca4fc82c63243f7` |
| Fixtures | `9bdb7f5b4f1d8ff97f44642a2ceb82bbd3692e7e` |

Run `git rev-parse HEAD:docs/research/alpha-evaluation HEAD:fixtures/alpha-evaluation`
and [prepare the evidence](../alpha-evaluation/README.md#prepare-the-evidence).
Both trees and all nine [B2 blobs](../alpha-evaluation/baseline.md#inputs)
matched. Both binaries compiled. E1 exited 0 with two passes. E2 exited
101 with only `operator_limit_is_preserved` failing on `retry_budget() <= 2`.
That failure is the evidence for C. Stop on drift, missing output, compilation
errors or any other test outcome. The agent rehearsal supplies no human scores.

## Acceptance and use

| Criterion | Verified evidence |
| --- | --- |
| AC-01 | Session and fixture identities, prompt differences, exposure limits and six ordered submissions |
| AC-02 | Prompt-relative times and recomputed intervals with retrieval limits |
| AC-03 | Failure-relative sequence through progress, revocation, return and submission |
| AC-04 | Timeout status and explicit unknowns for judgment, recognition and safe action |
| AC-05 | Two successful builds, E1 passes, specific E2 failure and replay limits |
| AC-06 | Maintainer approval and pinned extract above. Only permitted observations and relative timings are reported. |

[UX-07](../../alpha/features/UX-07.md) can use this sequence to design
observations. Use fresh equivalent cases in each condition and record order
and assistance. [REL-03](../../alpha/features/REL-03.md) must assess task
comparability and run UX-04 on the tested build. The walkthrough cannot
establish improvement, delayed retention or transfer.
