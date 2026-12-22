# The last slot

[UX-06](../../alpha/features/UX-06.md) · [Issue #113](https://github.com/panoptes-ai/mythic/issues/113)

This is a study of how Mythic should handle cancellation. The screens
are disposable prototypes. They do not control real tasks.

- [Quick walkthrough · v3](short.html) asks for one preference and one
  prediction. No typing is required. The source and test are optional.
- [Full investigation · v2](index.html) lets you write a policy, inspect
  evidence and revise your proposal.

Open either artifact full screen in Conductor or offline in a fresh
browser tab. Use **Tab** and **Shift+Tab** to move and **Enter** to
activate buttons or open evidence. On macOS, use **Option+Tab** if Tab
skips buttons. In v2, use the arrow keys to choose a rule or move the event
slider to inspect how reservations changed. **Reset** asks before clearing the session.
In v3, **Start over** clears the session immediately.

The study asks whether a developer can explain a queue stall, propose a
different admission rule and tell which result belongs to which revision.
It combines the [UX-02 comparison](../interaction-concepts/README.md) with
a prediction before reveal. In [case C](../interaction-concepts/recordings/compare-c.txt),
the selection moved to b1 while E2 still belonged to a1. Here the saved
draft travels with the reader while the test stays at `77aaf97`.
The prompt preserves context at the cost of giving the reader cues.

**Accepted for exploration.** The maintainer accepted both walkthroughs
and the approved summary below. The [revised AC-03](https://github.com/panoptes-ai/mythic/blob/3235d1f2e7426f531bea1a20f8de48c1dd31316f/docs/alpha/features/UX-06.md#happy-paths)
allows a skip. We excluded prediction accuracy and discrepancy reporting
from the operator results. The rule changed after the walkthrough.
Stop here if you plan to participate. The rest contains spoilers.

## Approved operator summary

> The operator found the five-step walkthrough too complex and asked whether it represented the product interface or a behavior study. After clarification, the operator reported finishing the shorter walkthrough. Individual answers and keyboard use were not collected.

The five-step walkthrough was v2. The shorter walkthrough was v3.
The keyboard and focus observations below come from automated rehearsals.

## Quick walkthrough · v3

Confirm consent and record prior exposure and assistance privately.
Choose whether to wait for confirmation or start the next task immediately.
Predict what happens when the original cancellation confirmation repeats.
**I’m unsure** reveals the result without a prediction. Keep this case
unscored. The page stores no responses outside the open session.

For optional follow-up, open **Compare my answers** and try the other
rule. Compare it with **See the original test**. Open **Why was the task
waiting?** and look for the reason for lowering the limit under **Technical
details**. Ask what remains unknown. Check **Start over** last.

Reaching the result screen alone cannot establish whether someone
examined the evidence, explained a tradeoff, spotted a discrepancy or
checked a revised proposal. Keep those steps separate from completion
of the two choices. Do not pool the two versions as one session.

## Full investigation · v2 operator script

1. Confirm consent before starting. Explain that participation is optional
   and can stop at any point. Use fictional details. Keep the notes private.
   Record prior exposure to the source, outcome or walkthrough, any help,
   OS, browser, viewport, zoom, input method and keyboard settings. Open
   only the page, with networking off. Its source contains the answer.
2. Ask “What is task 3 waiting for? Show me the test, the component that
   rejected confirmation and the code deciding what happens to the slot.”
   Follow **Trace the rejection**. Ask which claims come from assertions
   and which from reading code. Ask why the operator cut the limit. Have
   them look for the decision, then return to the queue.
3. Open **Propose**. Ask for a preference, its cost, the alternative they
   would reject and a policy for admitting waiting work. Before showing
   recovery evidence, ask “Under the original rule, what happens to task 3
   after recovery, confirmation and the same confirmation again? How many
   starts and reservations do you expect?” Let them save their own prediction.
4. Inspect **Matching assertions** and **Execution record**. Ask what
   differed, which step was inferred, what the run establishes about the
   proposal and what would require another experiment. Leave the evidence
   open. Revise the rule and policy, save, and try **Check draft 2 against
   replay**. Ask them to recover the rejected alternative and earlier draft.
5. Revisit the missing rationale. Return to **Evidence** and check the
   selected revision, original prediction and open assertions together.
6. On the return from Trace, choose **Finish study**. Follow the action
   at the foot of Evidence if a step is missing. Finish requires opening
   the matching assertions, entering a reflection, checking a revised
   draft and returning from Trace to Evidence. Review the optional
   categories and complete the walkthrough. The selectable summary
   includes only interaction counts, milestones and selected categories.
   It cannot establish that an open panel was read. Nothing is sent.
   Cancel reset with Escape, then confirm it. Verify an empty proposal,
   locked Evidence and Finish steps and focus on the opening question.
7. For each action record the key, focus before and after, accessible name,
   unexpected change, confusion, failed attempt, recovery or abandonment.
   Mark omissions unmeasured. Ask separately for approval of the exact
   de-identified summary before publishing it. Omit raw answers and
   identifiers from Git, issues and coordination records.

The page stores at most eight simulated drafts and limits each text field
to 500 UTF-16 code units. Saving preserves the chosen and rejected options.
Only a saved revision enters Evidence. A free-text policy is never executed
or interpreted. The behavior illustration follows the selected option.
The page uses text nodes for responses, no persistent storage and no external
assets. Reset and page exit clear the study state. Browser extensions, input
methods and device history are outside this guarantee.

## Input and execution manifest

The initial pickup revision was `64596a0fb14417ca9e86fca8aa9e71bd08197b7b`.
Relative to planning revision `59d6b1f2b860cd44b87df430fbf9f092e376f867`,
the handoff, scopes and factory checks changed. The UX-02 inputs did not.
The final pickup used `3235d1f2e7426f531bea1a20f8de48c1dd31316f`.
Both HTML files still match the published study versions byte for byte.
The [scheduler change](https://github.com/panoptes-ai/mythic/commit/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e)
added bounded admission and release on top of
`f60d3310be42c1f38acaec95284e432c531320c3`.

| Input | Git object |
| --- | --- |
| UX-02 tree at pickup | `b8d6876335ac08626240c6e9016ea55bbcbd5a48` |
| UX-02 recordings/compare-c.txt | `827438383656d50867433bf149c4dde89fb2ef08` |
| Pinned crates/mythic-scheduler tree | `d124f6fc94bc5729d1bbd3f28588625553cc6203` |
| mythic-scheduler/Cargo.toml | `5267be15f519cd81a21c38b3262995c770f3b9a2` |
| mythic-scheduler/Cargo.lock | `12dfa643ac6efea30bc20721147e254d005fd93b` |
| mythic-scheduler/README.md | `4f5933b4e3942bf1f5d89f3f4b7cab1ce1bd36b1` |
| mythic-scheduler/src/lib.rs | `3e8cc7286135a006e00cf640b25427bb0eca6eca` |
| mythic-scheduler/tests/scheduling.rs | `9459547a7fb77d1169cf5eb03b235dbb70743edb` |
| mythic-runtime/src/lib.rs | `bc19a9edee83986d1ab0ba5559213640c1406d21` |
| fixtures/mythic-execution/v0/traces.json | `2d09d5933aa349473784a7d1455744e7e353c756` |

From the repository root, compare the IDs with the manifest before proceeding.
Use a separate clean checkout. Stop on drift.

```sh
git rev-parse HEAD:docs/research/interaction-concepts
shasum -a 256 docs/research/change-walkthrough/{index,short}.html
mkdir -p .context/tmp
run=$(mktemp -d .context/tmp/ux-06.XXXXXXXX)
git worktree add --detach "$run/source" 77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e
git -C "$run/source" status --porcelain
git -C "$run/source" rev-parse HEAD HEAD^ HEAD:crates/mythic-scheduler
```

Run the test from the pinned worktree in the same shell.

```sh
(
  cd "$run/source" &&
  cargo test --manifest-path crates/mythic-scheduler/Cargo.toml --locked --test scheduling
) > "$run/stdout" 2> "$run/stderr"
echo "$?"
shasum -a 256 "$run/stdout"
cat "$run/stdout"
```

| Recorded bytes | SHA-256 |
| --- | --- |
| Walkthrough v2, index.html | `ac28bb481c26ed76c434232670cd48325ff4753c94b363a4f950c4ee65431257` |
| Quick walkthrough v3, short.html | `d652ec97c064b60c79fa2760384b9b96e9a171eaac946cbbcab66c8fd805b700` |
| Full scheduling stdout | `9a574f6ee31d61c8996a56a0b74672ad5b9028e94165f4f6cea140f1ed71a491` |

Rust 1.100.1 on macOS 27.2.1 (26B131), arm64. Exit 0, 18 passed,
zero failed, ignored or filtered. Require
`lowering_limits_preserves_work_until_connected_cancellation_is_confirmed`
to pass. Order and duration can change the output hash. A build error,
missing test or changed outcome invalidates this replay. The page shows
the matching stdout line and summary. The test ran the Rust scheduler
with a fake adapter. The diagram reconstructs event order, not elapsed time.

## Evidence for review

| Criterion | Evidence and limits |
| --- | --- |
| AC-01 | [Test lines 180–198](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/tests/scheduling.rs#L180-L198) assert disconnection, one reservation and task 3 queued. Runtime `advance` 343–351 rejects confirmation. Scheduler `send` 439–453 propagates the error before release. In `drain` 342–349, one minus one leaves no capacity. The last three steps are source inferences. |
| AC-02 | The v2 rehearsal chose release on request, then revised to holding for confirmation. Early admission risks overlap. Waiting can stall indefinitely. Both drafts retained their tradeoff, policy and rejected rule. Human preference remains unmeasured. |
| AC-03 | In v2, an empty prediction blocked reveal. In v3, the explicit skip revealed the result and retained “Unsure” on comparison. Both paths were rehearsed. The operator prediction is unmeasured. [Lines 199–208](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/tests/scheduling.rs#L199-L208) check two `Cancelled` responses, task 3 at start order 3, three total starts and one reservation. The precise release step is inferred. Runtime lines 276–278 return current status for a recognized retry. The locked prediction and discrepancy field survived a revision. |
| AC-04 | In the v2 rehearsal, checking draft 2 refused the stale result. Returning through Trace restored the same open assertions at `77aaf97`. README lines 54–60 document release. The reason for the budget update at line 185 stayed unknown. |
| AC-05 | The Rust run, HTML replay and simulated alternatives are separately labeled. Neither proposal has execution evidence. The test cannot prove live cancellation or process termination. |
| AC-06 | The [approved operator summary](#approved-operator-summary) covers confusion and reported completion. The rehearsals below document keyboard navigation, focus and recovery. Operator interventions and focus remain unmeasured. |

### Quick walkthrough rehearsal · v3

Both browser engines below exercised both rules with all four prediction
responses, including **I’m unsure**. The eight source and output excerpts
matched v2. In a keyboard replay at 640 × 480, choosing immediate start
focused the prediction heading. Predicting two starts focused the result
heading. Switching rules kept focus on the comparison button, retained
the initial choice and prediction, and displayed a stale warning. The
test still identified `77aaf97`. Opening the rationale panel returned
unknown. Reverse navigation reached **Start over**, which cleared the
answers, closed disclosures and focused the first question. These checks
used synthetic answers.

### Full investigation rehearsal · v2

An agent with prior exposure replayed the UX-02 C recording, then exercised
this study with synthetic inputs at 960 × 720 CSS pixels, scale 1, on the
Mac above. Headless Chromium 159.0.8154.6 ran offline. Headless WebKit 26.4
opened the local file with HTTP(S) blocked and used Option+Tab. Neither
page requested external resources. The decoded source excerpts, assertions
and stdout excerpts matched the pinned files and capture. No horizontal
page overflow appeared at 320, 375, 600, 768, 960 or 1200 CSS pixels.

| Keyboard action | Focus or result |
| --- | --- |
| Tab to Trace the rejection, Enter. Tab and Enter through all six disclosures. | Trace heading, then each named summary retained visible focus. |
| Compare rules, choose by arrow, leave prediction empty and submit. | Proposal heading, then validation focused prediction. No recovery content appeared. |
| Save a prediction, open all three evidence disclosures, enter a discrepancy. | Result heading, then summaries and the named discrepancy textbox. |
| Revise proposal, change rule and policy, save and check again. | Proposal heading, result heading, then focus stayed on Check draft 2 against replay during refusal. |
| Revisit source, Shift+Tab to Evidence and Enter. | Trace heading to Evidence button to result heading. Draft 2, original prediction, discrepancy and open evidence remained. |
| Shift+Tab to Finish and Enter. Tab through categories, use letter selection and complete the study. | Review heading, named controls, then completion heading. Select summary focused the read-only text and selected it. Free-text inputs were absent. |
| Reset, Escape, then Reset and Clear & restart. | Keep working, Reset, Keep working, Clear & restart, opening question. Fields, history and disclosures cleared. |

The accessibility tree exposed the named evidence region and revision-specific
check button. No trap occurred on these paths. Chromium also rejected blank
fields and unchanged revisions, rendered markup literally and allowed reset
at the eight-draft bound. The guided path through completion, editing feedback
and reset also worked in a Chromium sandboxed frame with only script permission.
The Conductor host itself was not instrumented. An initial script advanced into the source disclosures
instead of returning to Evidence. Reverse navigation from the heading fixed
the script. ArrowDown alone left categories unreported in headless Chromium.
Letter selection worked in both engines. A validation check initially looked
at the new slider instead of the first radio. Repeating it with the radio
selector confirmed focus on the missing choice. WebKit's offline emulator failed local navigation and plain Tab
skipped buttons. Firefox automation stalled at startup with sandbox and
graphics errors. Firefox, assistive technology, native focus and IME, Linux,
independent understanding and timing budgets remain unmeasured.

## Handoff

[UX-03](../../alpha/features/UX-03.md) stays blocked. Review the
[operator summary](#approved-operator-summary) alongside the v2 and v3
[manifest](#input-and-execution-manifest). Reported completion of v3
leaves the operator’s prediction, discrepancy check and response to stale
evidence unknown. The rehearsals cannot fill those gaps. The independent
UX-08 baseline, a comparability check and a separate readiness review
are still required. No application interaction model was selected.
