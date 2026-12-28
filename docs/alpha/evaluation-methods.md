# Alpha evaluation methods

## Surveys for one developer

On 2026-12-28 the [maintainer](conductor://workspace?id=7d9e8be5-55db-4fd7-82cb-7b25b2469425&session=8ea4c863-1bdb-40e2-9cfd-9152016855a1)
approved the completed guided walkthroughs and chose to be the sole human
for all future Mythic surveys and UX studies. The maintainer may run the
exercise, answer, score and approve disclosure. No other participant,
facilitator or scorer is required. Reuse only approved observations within
their disclosure limits. Ask only for new evidence.

This replaces the [independent terminal study](https://github.com/panoptes-ai/mythic/blob/19bb5b95d6d869d9047f8c8ad90f88f1f2e3b2ac/docs/alpha/features/UX-08.md)
and earlier requirements for fresh participants or matched groups. UX-08
documents the existing [guided extract](#approved-input-for-ux-05) as a
reference for later work. The decision is retrospective. It supplies no
missing scores or evidence of improvement. The original
[UX-01 protocol](../research/alpha-evaluation/README.md), its inputs,
rubric and provisional budgets remain available for reproduction.

| Method | Question | Permitted use |
| --- | --- | --- |
| UX-01 B2, key-aware agent | Can the fixtures and checks run? | Reproduction only |
| [UX-05](features/UX-05.md), guided HTML | Could someone finish the guided review and in what order did the interface reveal evidence? | Inform UX-02 exploration |
| [UX-08](features/UX-08.md), maintainer reference | What did the guided session establish and what is still unknown? | Method and timing limits for UX-07 and REL-03 |
| Guided chat | Which questions merit investigation? | Exploratory hypotheses for UX-03 only |
| [UX-07 paired exercise](product-judgment.md#compare-the-same-history), proposed | Do links between decisions, architecture and behavior improve a later choice given the same facts? | Report separately from the study of accumulated history and the UX-04 delayed test |

The [product judgment study](product-judgment.md) gives UX-04 and UX-07
a worked example. The REL-03 release checks still apply. A live comparison with Delta is optional.

## Everyday work and product engineering

Use two separate questions when reviewing the [self-development
exercise](features/REL-03.md).

- **Did Mythic get in the way?** Compare routine work with the developer’s
  usual setup, such as Conductor and Cursor. On matched tasks, start work,
  switch away, return to an edit, run a check and review a diff. Record
  time, errors, lost context and repeated instructions. Flag any extra
  bookkeeping. Describe the setup and mark missing comparisons unmeasured.
- **Did Mythic improve the product decision?** Record what the developer
  initially intended, which evidence changed or confirmed the plan, and
  what they verified across the combined changes. Separate observed system
  behavior from evidence of user benefit. Keep unsupported outcomes unknown.

Report regressions in either area independently. This exploratory comparison
leaves UX-04 scoring and release gates unchanged.

## Guided review

Identify the HTML revision and input blobs. Record deviations from the original
prompts, assistance, exposure and restarts separately. In N, E and C, lock the
initial response and confidence before displaying any source. Record a second
lock after inspection. For each scenario use its own prompt as time zero.
Check event order as well as elapsed time because two events can share a
millisecond. Keep incomplete phases, errors and timeouts visible. Missing
observations stay unmeasured. Stop on input drift or an ambiguous lock order.

For C, check the sequence from attention entry through failure, unrelated
progress, the visit to U, revocation, return to the same evidence and action
submission. Use failure delivery as zero for these offsets. Showing a message
does not prove it was noticed. Submitting an action does not establish safety.
Do not use automatic file displays as independent retrieval times.

### Approved input for UX-05

The following is the permitted extract for the version 3 handoff. It is
sufficient to document the session without distributing the private export.
Keep raw responses, confidence, scores, consent, identifiers and absolute
timestamps out of the handoff, issues and ledger.

- Change review HTML v3, SHA-256 `f10d37d3177883f17b59a417bc8d5f14bcc512048b801d51b0c7f3acc9120fa9`.
- Starting revision `6960ea2c8e619cd5e9cba75a119f65fc6539b304`. All nine
  [B2 blob IDs](../research/alpha-evaluation/baseline.md#inputs) matched.
- The interface paraphrased the opening questions, offered the original
  wording on demand, grouped files by topic and allowed pinning citations.
  Some files opened automatically. Prior exposure is unresolved.
- One session completed N → E → C with six locks, each initial lock before
  evidence in log order. No timeout was recorded.

| Scenario | Initial lock (ms) | Assisted lock (ms) |
| --- | ---: | ---: |
| N | 40466 | 112195 |
| E | 68917 | 93042 |
| C | 23192 | 65350 |

In C the attention entry preceded the failure in the same millisecond.
Offsets from failure were +1351 ms for routine progress, +2209 ms for the
visit to U, +2784 ms for revocation, +3409 ms for return to a1, +4275 ms
for return to E2 and +15125 ms for action submission. This is event replay.
Independent lookup, keyboard-only operation, live focus, concurrency,
recognition of revocation and time to safe action remain unmeasured.

## Independent comparison

For a new scored comparison, use fresh equivalent cases with the same
maintainer. Set the order, time limits and rubric before testing. Record
familiarity, prompts, assistance and possible practice effects. Lock the
answer and confidence before showing evidence, and lock the assisted
response before opening the key. Label self-scoring. Record mistakes,
timeouts and authority violations independently of totals.

Exposure to an answer limits that observation. Use an unseen variation
when testing transfer. Keep guided work, unaided judgment and assisted
lookup separate. Never pool methods, fill gaps from another attempt or
generalize one developer’s findings to new users. Share only approved
de-identified results. These rules do not change engineering reviews,
security checks, UI approval or UX-04 testing on the release build.

## Provisional direction and release validation

The [previous gate](https://github.com/panoptes-ai/mythic/blob/b2019c663565195f2d4a4ff1c1927c193276b897/docs/alpha/features/UX-03.md#remaining-blockers)
required an independent baseline before the first interaction decision.
This amendment supersedes that timing in the historical UX-02 and UX-06
handoffs. Their accepted findings and limitations remain unchanged.
The accepted UX-02 recordings and UX-06 walkthrough can expose tradeoffs
in focus, evidence and control before a matched comparison is available.
Use them to propose reversible choices in UX-03. For each choice, identify
the supporting observation, uncertainty and what would cause a revision.

The guided chat used follow-up questions, supplied evidence and summarized
state on return. These change the retrieval task. Treat the session as
exploration only. Ask, for example, whether people can identify the current
revision before acting and distinguish attention settings from permission.
Check any recommendation against the accepted studies. No private transcript
is required. Keep answers private. Neither independent timings nor scores can be
inferred from the chat.

UX-07 and [REL-03](features/REL-03.md) require accepted UX-08 evidence.
At release, check task equivalence, prior exposure, assistance, timing
and scoring before comparing results. Record failed or inconclusive
comparisons and request a revised experiment. A provisional decision or
guided run cannot establish improvement or replace the UX-04 evaluation.
This amendment grants no participant outreach or application UI approval.
