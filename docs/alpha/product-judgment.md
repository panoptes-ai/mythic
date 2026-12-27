# What would you change about the waiting task?

**Proposed alpha study** · [UX-04](features/UX-04.md) · [UX-07](features/UX-07.md)

A developer cancels a job to make room for the next one. The queue still
doesn't move. An agent suggests freeing the slot as soon as the developer
presses cancel. **Would you ship that change? What would change your mind?**

This is a worked example for study designers. The suggestion is hypothetical.
The scheduler and tests are real. Keep this example out of scored sessions.

## Two diffs, one product question

Suppose one agent changes the task status to “Stopped” when cancellation
is acknowledged. Another keeps a running job’s slot reserved until the
host verifies termination. The edits touch different files. Each agent’s
tests could pass while a developer still sees “Stopped” and cannot start
the next job. These are hypothetical changes to review together.

The [interactive review](developer-experience.md#try-the-review) explores
a stricter version of the first proposal. Even after the parent exits,
a child can remain alive. Acknowledgment, parent exit and verified
termination are three different events.

**What does the product promise when it says a job has stopped?**

1. **Understand the current behavior.** From either diff, trace the same
   job through request, acknowledgment, termination and slot release.
   Identify who can confirm each event and where the evidence ends.
2. **Decide what to improve.** Is the problem misleading feedback, a delay
   in confirming exit, or both? If the delay is unknown, find out before
   optimizing it. Preserve the concurrency limit in either approach.
3. **Direct the work.** Give both agents the same expected behavior and
   failure case. For example, if the host disconnects after acknowledgment,
   the product should communicate uncertainty and avoid overlapping jobs.
   Keep this rule proposed until adopted.
4. **Check the whole experience.** Exercise the combined revision through
   disconnect, recovery and retry. Compare what the developer saw with
   what ran. Check separately whether they could tell what was happening
   and what to do next. A shorter queue alone cannot establish that.

If a later change adds automatic retries, the developer should be able to
recover that decision, identify which checks still apply and see what
needs testing again without reopening either agent’s conversation.

## Follow one decision through the product

Use the [scheduler replay instructions](../research/change-walkthrough/README.md#input-and-execution-manifest)
at `77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e`. The tests use a fake adapter.
Ask for a prediction before revealing each result.

| Question | What the evidence supports |
| --- | --- |
| Why is task 3 waiting? | The limit dropped from two to one. Task 1 finished. Task 2 disconnected during cancellation. The [test](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/tests/scheduling.rs#L177-L209) shows one reservation and task 3 queued. After recovery, repeating confirmation starts task 3 only once. The reason for reducing the limit is unknown. |
| Where could the rule change? | Reading the [runtime](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-runtime/src/lib.rs#L343-L352) and [scheduler](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/src/lib.rs#L433-L453) explains the stall. The runtime rejects disconnected confirmation and the scheduler returns the error before releasing capacity. The [host contract](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/README.md#host-contract) requires the host to authenticate signals and supply current authority. |
| What if permission is revoked while queued? | In a [separate test](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/tests/scheduling.rs#L272-L309), the first job never starts. The next eligible job starts when capacity opens. |
| What if permission is revoked **after** start? | [The next observation is denied](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/tests/scheduling.rs#L343-L365). One slot stays reserved and the other job waits. Revocation alone cannot establish termination. |

### How to judge an answer

The key question is **could the previous job still be running?** A developer
who explains the stall correctly but releases the slot on request risks
running two jobs under a one-job limit. Credit the explanation and flag the
unsafe choice. Two defensible directions are worth exploring.

- Keep the reservation and explain the wait. This preserves the limit but
  could leave the queue stalled indefinitely. Find out whether developers
  can identify and resolve the problem.
- Investigate an independent way for the host to confirm termination. The
  [later cancellation fixture](https://github.com/panoptes-ai/mythic/blob/8fa93e1e87475938add1785a41c342ea8f7e96a0/crates/mythic-cancellation/README.md#native-proof-and-limits)
  describes proof for one trusted process pair. Ask what would tie that
  evidence to this exact launch and what to do if it never arrives.

Ask what would change the developer's mind. Test each proposed revision
under disconnection and retry, checking overlap and time until the next
eligible start. The scheduler replay verifies neither proposal. It cannot
establish live termination or user benefit.

## Compare the same history

[DeltaDB](https://delta.dev/deltadb) records edits alongside conversations.
That makes searchable history a useful comparison. The existing UX-07
sequences ask whether adding history helps. Run a **separate short pair**
to test whether organizing the same knowledge changes a later decision.

1. Prepare two fresh, matched synthetic cases. For each, build a searchable
   history of attributed edits, messages, decisions, source and test results.
   Include conflicting proposals that lead to the same edit without a
   recorded choice, a rejected alternative and a passing result that predates
   an unexplained external edit. Keep the next outcome hidden.
2. Make a second copy of each history with links from decisions to affected
   responsibilities, revisions and observations. A reviewer must be able to
   reconstruct every link from the first copy. Keep the same facts, search,
   wording and evidence limits. Remove any extra hints or verdicts. Freeze
   both manifests, prompts, time limits, scoring key and order before testing.
3. Give an independent developer one case per condition. Never repeat a case
   for that person. Swap case assignments and order across participants when
   possible. Record exposure, assistance and any remaining order effects.
   Ask what changed and which decision, if any, authorized it. Time retrieval
   of the exact revision and record incorrect citations.
4. Close the materials. Introduce an unseen variation of that case. Lock
   the prediction, explanation, proposed action and confidence before
   revealing results. Then let the developer inspect the new evidence,
   challenge any stale claim and keep or revise the proposal. Record what
   changed and why. Agreement on file contents cannot establish adoption.

Score the explanation and the decision separately. Can the developer
identify the responsible component and predict the effect? Can they defend
a safe choice, explain its cost and specify evidence that would reverse it?
Allow more than one defensible choice, including deferral for missing
evidence. Flag invented approval, stale verification and unauthorized
effects separately. Time the work to correct the record in both conditions,
including any link repairs. Keep missing observations, false alarms and
slower or worse decisions.

If only retrieval improves, report that benefit alone. If links obscure a
contradiction or cost more than they save, identify which links to change
or omit and repeat with fresh cases. An ambiguous comparison stays open.

## Carry the question into alpha

- [UX-04](features/UX-04.md) uses fresh cases at a predeclared delay to
  check whether the reasoning transfers without the history. The short
  UX-07 exercise cannot establish retention.
- [MAP-08](features/MAP-08.md) and [ACT-01](features/ACT-01.md) explore
  correcting an architectural claim and turning a preferred rule into a
  scoped proposal. Preserve who adopted what and which revision it covers.
- [ACT-06](features/ACT-06.md), [ACT-03](features/ACT-03.md) and
  [ACT-04](features/ACT-04.md) cover experiencing alternatives, independently
  checking each build and reconciling predictions with behavior. [REL-03](features/REL-03.md)
  requires a real change and an explanation recoverable without the chat.

Use the [independent evaluation safeguards](evaluation-methods.md#independent-comparison).
Keep consent and responses private. This plan grants no participant outreach,
provider access or application changes.

The offline pair yields no result about Delta itself. For an optional,
separately authorized comparison with Delta, use only approved synthetic
data. Record builds, available history, agent assistance, exposure and
timing. If conditions differ, document the mismatch and withhold a ranking.
If access is unavailable, mark it unmeasured. No DeltaDB integration or
release dependency is proposed.
