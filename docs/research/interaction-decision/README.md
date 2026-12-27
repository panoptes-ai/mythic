# How is the product changing?

[UX-03 · #20](https://github.com/panoptes-ai/mythic/issues/20) · **Provisional interaction decision**

An engineer should be able to **explain what the agents built and how it
works**, then **decide what they should build next and why**. Test those
abilities separately. Someone who can find a passing test may still miss
a broken constraint or have no reason to believe the change helped anyone.

On 2026-12-26 the maintainer approved the provisional direction in the
local draft at `2990570d18062faa0430ddffddfe205b09b74404`. Start with the
change and its evidence, allow deeper investigation on demand, preserve
context across delegation, keep evidence on its revision and configure
notifications independently of authority. The change view and additional
checks below are proposals for review. Layout, copy, shortcuts and
application UI approval remain open.

## A behavioral and architectural change view

Start with a question a developer cares about. **Why is the next task
still waiting after I requested cancellation?** Keep that question
in view across agents, files and revisions. Let someone start at a symptom,
a design decision or a line of code and follow the same change both ways.

Across parallel work, surface changes that call for judgment. Which
behavior changed? What constraint broke? Did responsibility, access or
data cross a security boundary? What might fail in operation? Which
claims lack evidence? Trace each answer to the implementation, including
contrary evidence. Keep routine work available for inspection.

The [scheduler change](../change-walkthrough/README.md#input-and-execution-manifest)
adds bounded admission to the existing runtime. The parent supplies no
equivalent scheduler run. Here is what a reviewer can establish at
`77aaf97` in the [cancellation case](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/tests/scheduling.rs#L177-L209).

| Question | Answer and basis |
| --- | --- |
| What changed for me? | After the limit drops from two to one and task 1 finishes, task 2 disconnects during cancellation. Confirmation fails. One slot stays reserved and task 3 waits. After recovery, confirming twice starts task 3 once. The Rust test checks these results with a fake adapter. |
| Who decides, and what crosses the boundary? | The [host](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/README.md#host-contract) must authenticate the signal and supply current authority. The [runtime](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-runtime/src/lib.rs#L343-L352) rejects disconnected confirmation. The [scheduler](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/src/lib.rs#L433-L453) propagates the error before releasing capacity. This is a reading of the contract and source. The test supplies no live process trace. |
| What needs judgment? | Releasing on request could overlap two jobs under a one-job limit. Waiting can stall the queue indefinitely. Try the alternative as a proposal in EX-3. A free slot alone cannot authorize dispatch. |
| Did it help? | The budget change has no recorded rationale here. Real process termination, waiting time and user benefit remain unknown. Check for overlapping work and time to resume in comparable runs, then ask whether developers could continue their work. A faster queue alone cannot answer that last question. |

The distinction generalizes. A client may assemble context, carry it to a
server or decide which context is authoritative. Evidence for one claim
cannot establish the other two. Let the engineer inspect and correct each
relationship before delegating a change to the boundary.

## Four checks against the original goals

The [scheduler walkthrough](../change-walkthrough/README.md#evidence-for-review)
shows why a question can help someone follow consequences across files.
Confidence in grouping changes this way is low. A summary could hide a
second constraint, especially across agents. Compare it with direct
revision inspection. Revisit the grouping if people miss a violation or
cannot recover the underlying evidence. Use the
[alpha acceptance gates](../../alpha/README.md#alpha-acceptance-gates)
to judge both approaches.

1. **Understand.** Hold a case while another agent edits its rule. Explain
   the change, what stayed the same, the path through the system and who
   may act. Return to the same case without losing the newer state. Try
   an unfamiliar variation and defend a different choice if warranted
   ([EX-1](#ex-1--inspect-a-change-directly), [UX-04](../../alpha/features/UX-04.md)).
2. **Verify.** Follow a claim to the exact source and exercise a boundary
   input against that build with permission. Separate predicted behavior,
   test assertions and [observed calls](../../alpha/features/MAP-06.md).
   Keep conflicting results. A claim about user benefit needs its own
   observation, with population, interval and limitations. Otherwise the
   effect remains unknown ([EX-2](#ex-2--trace-uncertainty-across-layers),
   [ACT-03](../../alpha/features/ACT-03.md)).
3. **Share.** Give a second engineer the pinned change, rationale or gap,
   rejected alternative, source, environment, replay steps, expected
   observations and limits. Can they reproduce the finding without Mythic
   or the chat? Label redacted, omitted and unavailable inputs, including
   what they prevent verifying. Never substitute a later run or export
   excluded content through a summary ([CFG-03](../../alpha/features/CFG-03.md)).
4. **Preserve agent throughput.** Repeat the same parallel workload with
   no viewer, a held view and active exploration. Unrelated authorized
   work must progress without an acknowledgement. Bound refresh work,
   coalesce disposable updates and preserve authoritative events. Compare
   throughput, latency, memory and queue growth against the harness
   baseline under [RUN-04](../../alpha/features/RUN-04.md) and
   [REL-01](../../alpha/features/REL-01.md). Dispatch order alone cannot
   establish the cost of observation.

## Provisional choices

A developer comparing two retry policies can select **b1**
while reading a failed test of **a1**. Keep both identities visible. The
test contradicts the report about a1. It says nothing about b1. Returning
from another task should recover the same evidence with the latest
authority, even if that authority changed during the visit.

Avoid requiring a developer to choose an investigation mode
up front, complete a prediction to inspect evidence, or follow an entire
claim chain to see one changed rule. Keep each path available on demand.
Confidence below describes the design inference from the studies.

| Provisional behavior | Evidence and tradeoff | Confidence and reason to revisit |
| --- | --- | --- |
| Compare the chosen behavior across revisions first when a base exists. Show missing evidence for each revision. | [Compare E](../interaction-concepts/recordings/compare-e.txt) exposed the boundary change directly. [Compare C](../interaction-concepts/recordings/compare-c.txt) risks suggesting equal support for two proposals when only one has source and a test. | Moderate. Revisit if people attribute one candidate’s evidence to another or cannot identify the affected behavior. |
| Offer a trace from a disputed claim with a direct return to the caller. | [Trace N](../interaction-concepts/recordings/trace-n.txt) kept the report available but the recorded route used 14 reverse tabs. Making that chain mandatory would add navigation to routine work. | Moderate. Test return to a precise location after background edits. Revisit if a shortcut obscures provenance. |
| Let people explore individual inputs and predictions on demand. | [Explore E](../interaction-concepts/recordings/explore-e.txt) made a wrong expectation inspectable but required separate passes over three inputs. The [operator summary](../change-walkthrough/README.md#approved-operator-summary) reports confusion with five steps and completion of the shorter study. It supplies no accuracy data. | Low. Check whether optional exploration leaves important edge cases undiscovered. Keep independent predictions mandatory in the UX-04 study. |
| Carry the draft and selection across changes of control. Preserve evidence on its original revision. | [Walkthrough v2](../change-walkthrough/README.md#full-investigation-rehearsal--v2) restored assertions and refused stale verification. [Compare C](../interaction-concepts/recordings/compare-c.txt) preserved b1 through the return to a1. The extra identities take attention. | Moderate for inspection, low for live delegation. Revisit if the developer loses track of who can act or which base is current. |
| Keep routine notifications configurable and surface failures and revocation without moving focus. | [Conflict replay](../interaction-concepts/recordings/compare-c.txt) kept U in view during revocation. A stable focus target can still leave an urgent event unnoticed. | Low. Test recognition, interruption and safe action separately. Never let a notification preference authorize an effect. |

The [guided chat](../../alpha/evaluation-methods.md#provisional-direction-and-release-validation)
suggests questions about orientation and control. The evidence above is
independently inspectable. Scripted key counts describe particular paths,
not speed or user preference.

## Acceptance examples

Use the [three scenarios](../interaction-concepts/README.md#what-was-exercised)
and [scheduler case](../change-walkthrough/README.md#evidence-for-review)
offline. Only the replay observations below have been exercised.

### EX-1 · Inspect a change directly

Open the new catalog (N). Compare n0 with n1 and inspect stock 0 and 1.
Zero changes from visible to hidden. One remains visible. Follow D1 to
the visibility rule. E1 covers those two cases. D2 is still a suggestion and silence
grants no deletion authority. Attempting deletion with the supplied scope
must leave the records unchanged. Returning from the source restores the
selected case and the point from which the trace began.

**Optional path.** Inspect just stock 0. Skip prediction and open its
evidence directly. Return without completing a sequence or entering a
guess. The omitted prediction remains unmeasured.

**First revision.** Repeat with only n1 and its matching evidence.
Show the rule and its result for stock 0. Identify the missing baseline.
There is no basis to say visibility changed. Both variations need a trial.

### EX-2 · Trace uncertainty across layers

Open the existing catalog (E) at e1. Follow `GET /catalog` to
`Catalog.visible` and the predicate. The inferred ordered IDs
change from `[b]` to `[a, b]`. Negative stock stays
excluded. No execution, approval, rationale or conversion metric is present.
Requesting a reason creates a question. It cannot turn the revenue claim
into a decision. If the source disappears, keep the original anchor and
show it as unavailable. Do not silently follow similarly named code.

**Freshness check.** Edit the predicate externally. Immediately withdraw
current support for every dependent claim, including the inferred API
result. Keep e1 inspectable as history and preserve unrelated evidence.
Show pending analysis until [recomputation](../../alpha/features/MAP-03.md)
for the matching state finishes. If the relationship can no longer be
established, show unknown and explain the gap. A late e1 result or a
different branch cannot restore it. Rebuilding a source link still leaves
execution and conversion unmeasured.

### EX-3 · Delegate a bounded question and take back control

From the [scheduler investigation](../change-walkthrough/README.md#evidence-for-review),
draft a rule to release the slot on request (draft 1). Retain the base,
tradeoff, prediction and rejected alternative. Delegate analysis of the
disconnection case with read-only access. Inspect the interpretation.
Resume direct editing in code or the model and switch to holding the slot
until confirmation (draft 2). Keep both revisions of the same proposal,
scope and original prediction. Further edits start from draft 2. The
returned analysis can inform the edit but cannot overwrite it.

If an answer for the earlier draft arrives late, retain its provenance
and mark the mismatch. If the base changed meanwhile, require reconciliation
before application. Checking draft 2 against the scheduler replay at
`77aaf97` must leave it unverified. A request to explain a policy never
grants permission to execute it.

**Judgment check.** Ask what would justify releasing earlier. Trace the
confirmation boundary, propose a rule, and exercise disconnection and
retry under separate execution authority. Compare the prediction with
the resulting evidence. Keep the alternative and its risks inspectable
even if rejected. Until the proposed revision runs, its behavior is unknown.

### EX-4 · Return by keyboard after an authority change

In the retry conflict (C), select b1. Set routine batching and immediate
failure delivery. Inspect failed E2 for a1. Three retries exceed the
limit of two. There is no test for b1. Visit the unrelated documentation
task U after routine progress, then deliver revocation there. Focus stays
on U’s current control. On explicit return, focus the E2 heading above
the same output with b1 still selected. Present D3 as revoked. A write
is denied even if it was proposed before the visit. Preserve both proposals
and the failed result. Offer a request for a fresh decision. U can continue.

**Attention check.** Let the developer choose which changes interrupt,
which are batched and why. Try a threshold that surfaces broken constraints,
authority changes and missing required evidence while grouping routine
progress. Lower it to include all activity. Both settings must expose the
same underlying authorized history on demand, including reasons for grouping.
An unresolved risk can block the affected action independently of
[notification settings](../../alpha/features/CFG-02.md).

Exercise the path without a mouse. Expose the selection, evidence revision,
failure and authority state to assistive technology. Preserve visible focus
and any in-progress text composition through updates. If a return target
is gone, explain the loss and offer an explicit route back to its parent.
Do not jump to another candidate. These native checks remain open.

### EX-5 · Keep alternatives and annotations on their source

Extend [the unequal evidence case](../interaction-concepts/recordings/compare-c.txt)
to a live alternative. Inspect a candidate, annotate its current state,
switch candidates and return. Recover the original candidate, revision
and observation. Distinguish a replay from a running instance. If the
instance restarted or the recording is missing, retain the original
reference and disclose the gap. Never attach the note to the replacement.
This extension needs a real launch and recovery test.

## Independent comparison remains open

No comparable human baseline is available. **No improvement is established.**
Run the comparison with fresh, unexposed developers under the
[amended method](../../alpha/evaluation-methods.md#independent-comparison).
Keep UX-08 on UX-01 protocol revision 2. Before testing the proposed experience,
freeze the build, tasks, prompts, disclosure order, assistance, clocks,
rubric and handling of missing data. Use separate fresh participants for
the same tasks across conditions to avoid rehearsal. Record differences
in familiarity and environment. Do not combine guided and independent runs.

Lock unaided explanations and confidence before revealing evidence.
Report unaided /8 and assisted /10 separately, with revision lookup time,
misattribution, missed revocation, time to safe intervention and authority
violations. Have a separate scorer check the locked responses. Compare
only matched conditions. A failed or inconclusive comparison calls for a
revised experiment. Preserve the result and revisit the implicated choice.
UX-04 owns delayed transfer. REL-03 requires the accepted UX-08 reference
and an explicit comparability assessment.

## Replay and review

Both accepted trees matched the [handoff](../../alpha/features/UX-03.md#prerequisite-artifacts)
at `efa8092f77250224b1c0811ddbe342c6ceb8e995`.
All three HTML files matched the SHA-256 values in the
[UX-02](../interaction-concepts/README.md#reproduce-the-evidence) and
[UX-06](../change-walkthrough/README.md#input-and-execution-manifest) manifests.

On macOS arm64, offline headless Chromium 159.0.8154.6 at 960 × 720,
scale 1, replay each linked UX-02 key sequence on a fresh page. Compare
the focus target after each key. The page boundary is labeled `start`.
An initial check treated it as body text and stopped on trace N. After
correcting the checker, all nine sequences matched, including denial,
proposal without effect, evidence inspection and reset. Each C return
restored identical E2 output after revocation.

| Route | N | E | C |
| --- | --- | --- | --- |
| Trace | [41 keys](../interaction-concepts/recordings/trace-n.txt) | [42](../interaction-concepts/recordings/trace-e.txt) | [56](../interaction-concepts/recordings/trace-c.txt) |
| Explore | [48](../interaction-concepts/recordings/explore-n.txt) | [58](../interaction-concepts/recordings/explore-e.txt) | [65](../interaction-concepts/recordings/explore-c.txt) |
| Compare | [40](../interaction-concepts/recordings/compare-n.txt) | [41](../interaction-concepts/recordings/compare-e.txt) | [55](../interaction-concepts/recordings/compare-c.txt) |

Targeted controls in UX-06 v2 reproduced the missing rationale, initial
empty prediction refusal, revision from release on request to holding for
confirmation, stale draft 2 refusal, and return with the prediction and
assertions intact. Choosing immediate start and skipping prediction in v3
retained “Unsure”. These were automated replays, with no participant or
native application, live task, process enforcement or performance test.

For the scheduler case, follow the [clean checkout procedure](../change-walkthrough/README.md#input-and-execution-manifest)
at `77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e`. The scheduler tree and
runtime source matched the manifest. On macOS 27.3.1 arm64 with Rust
1.100.1, `cargo test --offline --manifest-path crates/mythic-scheduler/Cargo.toml --locked --test scheduling`
exited 0. All 18 tests passed, including the cancellation case and
[held versus refreshed metrics](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/tests/scheduling.rs#L775-L800).
The latter compares dispatch order. Neither measures real agent throughput.

| Criterion | Review evidence and outstanding work |
| --- | --- |
| AC-01 | The provisional choices link to the studies and give a reason to revisit each tradeoff. |
| AC-02 | EX-1, EX-3 and EX-4 cover direct work, delegation and return. Live transfer remains untested. |
| AC-03 | Independent comparison gap and proposed repeat experiment above. |
| AC-04 | Alternatives, uncertainty and reasons to revisit are retained per behavior. |
| AC-05 | Maintainer approval covers the five provisional choices at the recorded revision. The additional checks remain proposals. |
| AC-06 | A fresh implementer mapped all five choices without the conversation. See the review below. |

### Independent mapping review

A separate agent read the local draft at
`196327b5f034521e200ec57c2d27b243aa2f66f0` and its linked evidence
without private context. It mapped comparison to EX-1, EX-2 and EX-4,
trace and return to EX-1 and EX-2, optional exploration to EX-1–3,
delegation and resumption to EX-3, and attention and focus to EX-4.
It identified draft 2 as editable, neither draft as verified, and E2
as a failure for a1 alone. It identified the E2 heading on return with
b1 selected, refusal of a pending write and permission to inspect,
request a fresh decision and continue unrelated authorized work.

The reviewer flagged missing checks for skipping prediction, trying
one input and opening a project without a baseline. EX-1 now specifies
those trials. This was a reading check. It supplies no human performance
or usability evidence.

### Successor handoff

| Successor | Examples to review | Remaining verification |
| --- | --- | --- |
| DSK-02 | EX-1, EX-2, EX-4 | Held case, stale relationships and current state through bursts and return |
| DSK-03 | EX-3, EX-4 | Keyboard, focus, composition and accessibility on native platforms |
| ACT-01 | EX-2, EX-3 | Proposal identity, scope, conflicting edits and late answers |
| UX-04 | EX-1–4 | Independent explanation, defense of a decision and transfer to a new case |
| ACT-06 | EX-4, EX-5 | Actual launch, revision identity and return |
| MAP-08 | EX-1–3 | Distinct responsibility, flow and authority, correction and unavailable anchors |
| ACT-07 | EX-5 | State-bound annotations, redaction and restart |

No successor is promoted by this decision. Application UI changes still
require a rendered HTML artifact and explicit approval.
