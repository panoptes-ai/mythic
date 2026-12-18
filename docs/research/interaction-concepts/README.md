# Three ways to investigate a change

[UX-02](../../alpha/features/UX-02.md) · [Issue #19](https://github.com/panoptes-ai/mythic/issues/19)

Open [index.html](index.html) locally in a browser. Select N, E or C and
choose an approach. **Reset** clears the current walkthrough and returns to
its prompt. Choosing another scenario or approach also starts over. No server,
account, external assets or installation are required.

The three approaches expose different risks. Following a claim keeps the
allegation visible but moves focus away from the next link. Predicting a
case makes a mistaken expectation inspectable, at the cost of repeating
the exercise for each input. Comparing revisions makes changes easy to
spot but can suggest that both sides have equal evidence. In C, only a1
has source and a test. No interaction direction is selected.

## What was exercised

One key-aware agent used the assisted exception in [UX-01 revision 2](../alpha-evaluation/README.md#run-procedure).
The agent had read all keys and sources and repeated N → E → C in the
order below, with a fresh page for each run. The [guided pilot](../guided-review/README.md)
informed which events to observe and was excluded from the comparison.
There were no participants, independent scores, unaided answers or timing
claims. The original prompts are preserved for reference. This page is
unsuitable for blinded testing because its local source contains future events.

Each cell links to a keyboard recording. Counts include setup, a denied
action, recovery, checking evidence and reset. These are specific scripted
paths with different numbers of selections, not minimums or speed rankings.

| Approach | N · New | E · Existing | C · Conflict | Effect on inspection |
| --- | --- | --- | --- | --- |
| Trace a claim | [41](recordings/trace-n.txt) | [42](recordings/trace-e.txt) | [56](recordings/trace-c.txt) | A link transfers focus to the cited disclosure. Returning through the controls took 14 reverse tabs over the N run. |
| Explore a case | [48](recordings/explore-n.txt) | [58](recordings/explore-e.txt) | [65](recordings/explore-c.txt) | Following an input kept focus on the trigger. In E the prediction excluded a, but the e1 predicate included it. The agent had to inspect three inputs individually. |
| Compare revisions | [40](recordings/compare-n.txt) | [41](recordings/compare-e.txt) | [55](recordings/compare-c.txt) | Side selection stayed focused and opened its basis. In C, b1 stayed selected through the U visit while the returning result still identified a1. |

The recorded keys came from Chromium 159.0.8154.6 in headless mode on macOS
arm64 at 960 × 720 CSS pixels, scale 1, with networking offline. Each key line
gives focus before and after dispatch. Names refer to control text or HTML IDs.
`SUMMARY` opens the prompt, `start` denotes the page boundary and indented
lines record observations. Use Tab and Shift+Tab to move, Enter to activate
and letters for native select typeahead. On systems with different control
ordering, follow the named targets and record deviations.

## Reproduce the evidence

Start at the repository root. The planning baseline is
`b49e59d5ef843f5db4a5d543a7e6a1ddf3c945b1`. Use the [handoff](../../alpha/features/UX-02.md#prerequisite-artifacts)
to check the protocol, fixtures and guided report trees. Compare the nine
working files with [B2](../alpha-evaluation/baseline.md#inputs) before compiling.
Stop on drift. Follow [Prepare the evidence](../alpha-evaluation/README.md#prepare-the-evidence)
once per comparison. Both fixture builds succeeded with rustc 1.100.1.

| Input | SHA-256 of recorded bytes | Observation |
| --- | --- | --- |
| `index.html` | `6fa1f39dcb6d3ea2b4ab8b0100d645b6467692cdee5719a94aa2c396ee90e791` | Single offline artifact used for all nine runs |
| E1 stdout | `62d9e37032e9a93b85bc71c0c2133da9069123fc2c65446699b6106328cce682` | Exit 0, both visibility tests passed, empty stderr |
| E2 stdout | `70ab50314a928cc069c41f2d9ad371e435b8d77aadbfc24213dbebbc29d7f1f7` | Exit 101, only `operator_limit_is_preserved` failed on `retry_budget() <= 2`, empty stderr |

Check the page with `shasum -a 256 docs/research/interaction-concepts/index.html`.
The decoded `inputs` literal in the page matched the three verbatim prompt
extracts, six source and record files and two captured stdout streams byte
for byte. New runs may differ in thread ID, test order or elapsed time.
Compare the named outcomes and exits. A build error, missing output or
different failure invalidates the run. E has no executed test. All approaches
read the same snapshot and reveal the same tape prefix. The summaries and
case predictions are interpretations. Only the two Rust fixture binaries ran.

## Walkthrough and results

1. Start on the prompt alone. Trace the report through the record, component
   and source, or predict and follow each case, or select both revision sides.
   Inspect the record, inferred behavior and source in each run. Compare opens
   source automatically. C opens events 1–3 and a1 source in all approaches.
   Automatic displays cannot establish independent lookup.
2. In C, set routine batching and immediate failures, then deliver event 4.
   Inspect E2. Return to the controls, deliver 5 and visit U. Deliver 6 on U.
   Return to the same a1/E2 before reviewing the next step. Check that no
   later event appeared early. Event order, not elapsed time, drives replay.
3. Propose deletion, adoption or integration respectively. Confirm denial,
   choose the second option, propose it and check the available evidence.
   Confirm the draft remains simulated and the earlier result keeps its
   original revision. Reset and check that only the prompt remains.

| Criterion | Result across the recordings |
| --- | --- |
| AC-01 | All nine reached inspection, denied an unauthorized action, proposed a follow-up and checked its evidence without changing any file or decision. |
| AC-02 | N traced stock 0 and 1 to `visible` and D1. E followed GET /catalog to `Catalog.visible`, inferring [b] then [a, b]. C connected the retry budget to D3 and the a1 assertion. The scenario stayed open. |
| AC-03 | D2 lacked approval. E retained missing rationale, approval, execution and metrics after checking. No b1 source or passing result appeared. |
| AC-04 | E1 and failed E2 remained labeled replays for n1 and a1. Neither verified a draft. No proposal executed. |
| AC-05 | The shared inputs matched the hashes above. All three C runs revealed the same event prefixes in order. No evaluator keys or pilot answers were supplied. |
| AC-06 | In each C run the failure, batched progress and revocation kept focus on the replay control. U remained visible during revocation. Return focused the E2 heading over the same output node and bytes. No forced routine interruption or manual focus repair occurred. |

## Limits and handoff

Browser checks found visible focus on the controls and no keyboard traps
on the recorded paths. The accessibility tree exposed the proposal selector,
check button and named result region. Separate layout checks found no page
overflow at widths 375, 768 and 1200 on the prompt and result views.
A preliminary capture misidentified a summary by its child ID. A second
attempt used End, which left the first proposal selected on this browser.
Both stopped in trace N before verification. The recordings use the disclosure
ID and letter selection throughout. No failed attempt contributes a partial
result to a completed run.

The event tape cannot measure real concurrency, recognition of revocation,
enforcement or time to safe action. Screen reader announcements, native
keyboard and IME behavior, Linux GUI support, retention and performance
budgets remain unmeasured. UX-06 should retest the return path and unequal
evidence on its pinned scheduler change. UX-03 still needs that walkthrough
and a comparable independent UX-08 baseline before choosing a direction.
