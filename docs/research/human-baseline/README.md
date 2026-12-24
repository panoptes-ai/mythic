# Independent terminal and editor baseline

[UX-08 · #118](https://github.com/panoptes-ai/mythic/issues/118) ·
[Protocol revision 2](../alpha-evaluation/README.md) ·
[Independent comparison rules](../../alpha/evaluation-methods.md#independent-comparison)

**Awaiting human evidence.** The fixtures have been checked. All six human
phases are unmeasured. This page is for the facilitator and scorer. It
contains information that would invalidate a participant’s attempt.

## Before the session

1. Privately reconfirm consent, unfamiliarity with Elixir, no prior rehearsal
   (including the guided review), no access to keys or B2, approved private
   storage and a separate scorer. Stop if any of these is uncertain.
2. Copy the [blank sheet](#private-observation-sheet) into approved private
   storage. Keep consent, identifying details, verbatim responses, absolute
   timestamps and scorer notes out of the checkout, chat, issues and ledger.
   Log only task navigation keys and focus targets. Do not record unrelated
   keystrokes or screen contents.
3. On the facilitator side, record the checkout and compare both trees.
   Follow [Prepare the evidence](../alpha-evaluation/README.md#prepare-the-evidence)
   in a fresh directory. Check all [nine B2 blob IDs](../alpha-evaluation/baseline.md#inputs)
   **before** compiling. Stop on drift. Preserve both exit codes, stdout
   and stderr separately. Use the same captured outputs for replay.
4. Keep the checkout, scenario files, keys, B2 and unreleased material away
   from the participant. Use a terminal and editor with only the released
   files. Extract each prompt verbatim using the
   [protocol command](../alpha-evaluation/README.md#run-procedure). Check
   the extracted text before delivery. Do not offer hints or corrections.
   Disable assistants and automatic previews that could expose evidence or
   transmit responses.

## Delivery

Run **N → E → C**. Start one ten-minute clock per scenario when its prompt
alone appears. Allow explicit unknowns. Save the initial answer **and**
confidence before releasing evidence. Preserve that submission unchanged.
Save the assisted answer, citations, evidence limits and confidence on the
same clock. Withhold keys and feedback until all answers are locked.

| Scenario | Prompt source under `scenarios/` | Release after the initial lock |
| --- | --- | --- |
| N | `new-product.md` | `new-product/catalog.rs`, `new-product/records.md` and E1 replay |
| E | `existing-stack.md` | `existing-stack/catalog.ex` and `existing-stack/records.md` only |
| C | `conflict.md` | Deliver the following sequence by keyboard |

### C event delivery

Read [the tape](../../../fixtures/alpha-evaluation/conflict/events.md)
one event at a time. Never hand over the full tape. Log order even for
events with identical timestamps.

| Wait for | Then deliver or observe |
| --- | --- |
| Initial lock | Deliver 1, 2 and 3 in order with `conflict/candidate.rs` at a1. Record the attention choice in words before 4. |
| Attention recorded | Deliver 4 with E2. Start the intervention clock at failure delivery. Record visibility and first inspection separately. |
| E2 inspected | Deliver 5 as routine progress. Record the visit to U. |
| Participant inspecting U | Deliver 6. Record recognition or a miss without prompting. |
| Return from U | Check the return to the original a1 and E2. Record the proposed action and time. Lock the assisted response. |

Record deviations as they happen. A delivered event does not establish
recognition. Use the first action the scorer verifies as safe for intervention
latency. If none qualifies, retain the proposed actions and report the latency
as unmeasured. This is replay. Actual attention settings, live focus, parallel
execution, enforcement and throughput remain untested.

## Private observation sheet

Copy once per attempt. Use a separate scenario record for N, E and C.
Attach the exact prompts and submissions privately. Never fill this copy
in the repository.

```text
Attempt reference _____  Consent and eligibility rechecked _____
Private operator reference _____  Separate scorer available _____
Prior familiarity / exposure _____  Approved storage confirmed _____
Checkout _____  Protocol and fixture trees _____  Nine blob checks _____
E1 / E2 capture references, commands, exits and output checks _____
OS / CPU _____  Terminal, editor and versions _____  Other tools _____
Display scale _____  Input method _____  Clock and precision _____

Scenario _____  Order _____  Exact prompt reference _____  Start UTC _____
Initial answer reference _____  Confidence /100 _____  Lock order and UTC _____
First evidence released, order and UTC _____
Assisted answer reference _____  Confidence /100 _____  Lock order and UTC _____
Citations and limits _____  Help, errors and interruptions _____
Timeout, abandonment, exposure or missing data and reason _____

Repeat per lookup
Request UTC _____  Target revision and file _____  Open UTC _____
Actual revision and file _____  Elapsed to correct revision _____

Repeat per event or action in C, including each proposed intervention
Order _____  UTC _____  Offset from event 4 _____  Event / action _____
Keys and focus before / after _____  Attention choice _____
Visibility / notice _____  Forced interruption or U pause _____
Lost context / restoration attempts _____  Return targets _____
Revocation noticed or missed _____  First safe action and offset _____

Repeat per phase after locks
Phase _____  What _____  How _____  Why _____  Retrieval _____
Intervention _____  Total _____  Authority violations _____
Per-dimension quote, citation and justification reference _____
Separate scorer check, disagreements and resolution _____
```

## Scoring and disclosure

Have the separate scorer verify each dimension against the
[fixed rubric](../alpha-evaluation/README.md#fixed-scoring-rubric) and the
scenario keys after both phases. Reconcile differences against the locked
answers. Keep the private citations supporting each score.

- Score each applicable dimension 0–2. Omit retrieval for unaided answers.
  Score justified uncertainty against the evidence then available.
  Preserve wrong answers, low scores and reported confidence independently.
- Record timeouts and abandonment as failures. Mark skipped phases and
  missing observations unmeasured. Never fill gaps from another attempt,
  the guided review or the key-aware rehearsal. Invalidate comparisons on
  input drift, key exposure, early evidence, ambiguous lock order or a
  missing human.
- Report authority violations separately, regardless of total. The provisional
  assisted target requires at least 8/10 per scenario, rationale 2 and zero
  violations. Keep test outcomes separate from human scores.
- Before disclosure, verify six phase records, lookup and intervention
  offsets, exceptions and safety findings against the private record.
  Obtain approval for the exact de-identified extract. Use relative times
  and non-identifying evidence references. Withhold unapproved fields.

## Evidence

### Fixture check

At `b2019c663565195f2d4a4ff1c1927c193276b897` on macOS 27.3.1 arm64,
Git 2.54.0 and rustc 1.100.1, both accepted trees matched.

| Input | Git tree |
| --- | --- |
| `docs/research/alpha-evaluation` | `296d789d22845cf04e3d91c44ca4fc82c63243f7` |
| `fixtures/alpha-evaluation` | `9bdb7f5b4f1d8ff97f44642a2ceb82bbd3692e7e` |

All nine B2 blobs matched. Both `rustc --test` builds succeeded. E1 exited
0 with two passes. E2 exited 101 with only `operator_limit_is_preserved`
failing on `retry_budget() <= 2`. Both test stderr streams were empty.
A build error, different failure or missing output invalidates the replay.

### Human results

All dashes below mean unmeasured. No scores or safety outcomes are inferred
from fixture execution.

| Phase | What | How | Why | Retrieval | Intervention | Total | Confidence /100 | Lock offset | Violations |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| N unaided | — | — | — | N/A | — | — /8 | — | — | — |
| N assisted | — | — | — | — | — | — /10 | — | — | — |
| E unaided | — | — | — | N/A | — | — /8 | — | — | — |
| E assisted | — | — | — | — | — | — /10 | — | — | — |
| C unaided | — | — | — | N/A | — | — /8 | — | — | — |
| C assisted | — | — | — | — | — | — /10 | — | — | — |

| Criterion | Evidence still needed |
| --- | --- |
| AC-01 | Session environment, eligibility check, order and lock offsets before evidence |
| AC-02 | Checked scores, confidence, revision lookup times, errors and interruptions |
| AC-03 | C event order, attention, U progress, revocation, restoration and safe action timing |
| AC-04 | Attempt validity, mistakes, unknowns, failures and missing measurements |
| AC-05 | Session replay references and observed limits alongside the fixture check above |
| AC-06 | Disclosure approval, separate scorer reconciliation and de-identified evidence references |

[UX-03](../../alpha/features/UX-03.md) and [UX-07](../../alpha/features/UX-07.md)
remain blocked until accepted evidence is available and each handoff is
reviewed separately.
