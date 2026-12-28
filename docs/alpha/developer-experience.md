# Developer experience in the Mythic alpha

A developer reviewing one change should be able to open the diff and get
on with the work. When two changes disagree about what a user will see,
the same tools should help the developer find the reason, choose a fix
and specify how to check it. The developer decides how far to investigate.

## Try the review

Open the [offline prototype](prototypes/agent-product-review.html).
Two simulated changes disagree about when a cancelled task is finished.
The person waiting for the next task sees “Stopped” while the only slot
is still in use. There are two useful ways in.

- **Start with the symptom.** Select **Trace behavior**. Follow the parent
  exit to the surviving child, then inspect the separate queue test.
  Switch to **Verified exit**. The label changes. The queue still waits.
- **Start with code.** Use **Find** (⌘K or Ctrl+K) and enter
  `scheduling.rs:197`, `lib.rs:376` or `task codex`. Go back with the
  header arrow or Option/Alt + Left. Try `why waiting` from the Codex
  follow-up field. Return to the same text selection without repeating
  the investigation.

Use **Draft for both** to describe the outcome, give each agent a distinct
responsibility and define one combined check. Keep the draft, then
**Simulate edit** and review the missing verification branch. The old
result remains inspectable. The draft needs another look. No message,
agent, process or approval follows from previewing or keeping a draft.

The [process replay](https://github.com/panoptes-ai/mythic/blob/45dfad242b47992bb64f2c3cf4f8c64916837e41/crates/mythic-revocation/tests/revocation.rs#L434-L475)
and [scheduler test](https://github.com/panoptes-ai/mythic/blob/77aaf977690cdc3e7b0abbc6eaf7d5cd1b996e0e/crates/mythic-scheduler/tests/scheduling.rs#L177-L209)
come from different revisions and different fixtures. The first observes
controlled processes. The second uses a fake adapter. The connection is
a hypothesis. Neither establishes the combined outcome, the duration of
the wait or whether developers understand it. See the
[product judgment exercise](product-judgment.md) for alternatives.

### Screenshots of the review

These captures follow one session in the [revision 2 prototype](#prototype-checks)
on 2026-12-27. The local HTML ran offline in headless Chromium 161.0.8219.4
on macOS at 1440 × 900, scale 1. The screenshots document the interaction
design. The agent edits, task list and combined outcome are simulated.

| Step | What to check |
| --- | --- |
| [Review together](prototypes/agent-product-review/review.png) | At **Access revoked**, the child is running while the preview says “Stopped”. |
| [Find](prototypes/agent-product-review/find.png) | Search for `why waiting` to reach the behavior trace from the keyboard. |
| [Trace behavior](prototypes/agent-product-review/trace.png) | Press Enter. The two proposals and two independent tests have different sources. No combined run is available. |
| [Process replay](prototypes/agent-product-review/process.png) | Open **A child is still running** to inspect `revocation.rs:455–456` at `45dfad2`. |
| [Queue test](prototypes/agent-product-review/queue.png) | Go back and open **A disconnect blocks confirmation**. Lines 196–197 at `77aaf97` show one reservation and a queued task. |
| [Preview verified exit](prototypes/agent-product-review/preview.png) | Go back and preview the alternative. The status changes to “Stop unconfirmed” while the next task stays queued. |
| [Draft for both](prototypes/agent-product-review/draft.png) | Return to **Changes** and open the draft. The agents have separate assignments and one shared check. |
| [Review edit](prototypes/agent-product-review/recheck.png) | Keep the draft, simulate an edit and open **Review edit**. The earlier result remains visible and the draft needs another check. |

## What informed the design

| Evidence | Choice for Mythic | Reason to revisit |
| --- | --- | --- |
| [Barke, James and Polikarpova](https://arxiv.org/abs/2206.15000) observed programmers using Copilot both to accelerate familiar work and to explore options. | Keep a direct jump to a file or session beside an optional explanation. No mode choice, tutorial or prediction before inspecting a diff. | A routine edit requires product bookkeeping, or people cannot discover the investigation path. |
| [Bacchelli and Bird](https://www.microsoft.com/en-us/research/publication/expectations-outcomes-and-challenges-of-modern-code-review/) identified understanding the change as central to review. | Make the UI symptom searchable. Link each proposed rule to the relevant code, observations and gaps. Put contrary evidence next to the claim. | Reviewers mistake a plausible account for an actual run, or overlook another affected constraint. |
| [Parnin and DeLine](https://www.microsoft.com/en-us/research/publication/evaluating-cues-for-resuming-interrupted-programming-tasks/) found that cues about earlier work helped participants resume interrupted programming tasks. [VS Code](https://code.visualstudio.com/docs/editing/getting-started/tips-and-tricks) also provides location history. | Return to the exact caller, line, scroll position or draft selection. Keep newer authority and evidence changes visible. History never restores permission. | Returning demands a second search, moves focus unexpectedly or obscures a revocation. |
| [Grossman, Dragicevic and Balakrishnan](https://www.dgp.toronto.edu/~ravin/papers/chi2007_learninghotkeys.pdf) studied how feedback and menu design affect shortcut learning. [IntelliJ IDEA](https://www.jetbrains.com/help/idea/mastering-keyboard-shortcuts.html) makes commands searchable by action. | Show useful keys at the action and put the full guide inside Find. Let people learn one shortcut at a time. No delays or prompts to force practice. | Experienced users need repeated menu visits, or first-time users need the shortcut guide to finish. |
| [W3C keyboard guidance](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/) separates moving between controls from moving within them. [Tabs](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/) and [splitters](https://www.w3.org/WAI/ARIA/apg/patterns/windowsplitter/) have distinct key conventions. | Tab between groups, use arrows within a group, F6 between panes and Escape to dismiss. Offer pointer equivalents and visible focus. Respect composition and text editing. | A key moves a different pane, traps focus, collides with a platform shortcut or interrupts input. |
| [Microsoft HAX](https://www.microsoft.com/en-us/haxtoolkit/guideline/support-efficient-correction/) recommends making AI output easy to correct. | Show the rule, each assignment and the combined check before delegation. Preserve the person's edits when evidence or the selected alternative changes. | Saving reads like sending, a suggestion silently becomes a decision or a late reply overwrites a draft. |

The studies motivate design choices. They did not evaluate Mythic.
The examples above are limited to one review. Keep the same paths available
when evidence is missing, the project has no prior revision or a provider
cannot supply a relationship. Say what is unknown and leave direct source
inspection available. A shortcut must never grant broader authority.

## Refine each revision

Following [Noda et al. on developer experience](https://michaelagreiler.com/pages/publications/media/DevEx-WhatDrivesProductivity.pdf),
pair observations of work with the developer's own account of friction.
Use the existing [evaluation methods](evaluation-methods.md) and
[provisional budgets](../research/alpha-evaluation/README.md#predeclared-provisional-budgets).
For an interaction change, record the task, baseline and candidate,
the expected improvement and what would count against it before comparing.

| Question | Exercise | Record separately |
| --- | --- | --- |
| Can someone begin without instruction? | With a fresh, equivalent case, ask why the next task waits. Give no feature names or shortcuts. | First useful action, wrong turns, prompts needed, answer and confidence. |
| Can an experienced developer stay in flow? | Compare routine work in their usual tools. Then interrupt an evidence lookup, change a related revision and resume using only the keyboard. | Time to the correct location, repeated commands, lost input or focus, missed updates and perceived effort. |
| Does understanding improve the decision? | Ask what must remain true, what would change the decision and how to test it on both edits. Later vary one constraint. | Unaided explanation, assisted lookup, transfer, unsafe choices, observed behavior and evidence of user benefit. |
| What did the interaction cost? | Compare no viewer, pinned inspection and active navigation under the same native workload. | Input and frame tails, memory, queue growth, independent throughput and any dropped events under [REL-01](features/REL-01.md). |

Keep regressions, missing observations and counterexamples. Rework the
smallest responsible interaction, then replay the same failure and a
neighboring routine task. Faster navigation cannot compensate for a wrong
revision, lost input or an unsafe action. The next open question is whether
the maintainer can distinguish two fresh fixtures and propose a combined
test without being told to trace the behavior.

Use the [survey policy](evaluation-methods.md#surveys-for-one-developer).
Keep exposed examples out of scored sessions. Preserve the
[UX-08 reference](features/UX-08.md), [UX-04 transfer study](features/UX-04.md),
[UX-07 history comparison](features/UX-07.md) and
[REL-03 self-development exercise](features/REL-03.md).
The [alpha acceptance gates](README.md#alpha-acceptance-gates) still apply
to new and existing projects, portable evidence, direct and delegated
work, independent verification, recovery, security and both native platforms.

## Design handoff

The maintainer [approved the direction](conductor://workspace?id=65a18880-5ba8-4f71-8567-28f6ab72bc16&session=781198e3-a6f7-4c23-854b-a07ae3d18f9b)
of Conductor artifact `9b6bc492-2a37-4ca9-888c-ac4b1a159b8a` revision 1.
Keep the familiar agent sessions, linked diffs and replay, task preview
and shared draft. Revision 2 proposes behavior search and tracing,
location history and keyboard refinements for review.

This exploration leaves the [approved native inspection scope](https://github.com/panoptes-ai/mythic/blob/c8af3bfd8e96b0ff8a86e6302610bc2b30d4cda4/docs/alpha/features/DSK-02.md#approved-experience)
and [UX-03 choices](../research/interaction-decision/README.md#provisional-choices)
intact. It adds no predecessor contract or feature completion. Obtain
explicit approval of material changes before editing native UI. Verify
actual macOS and Linux keyboard, IME, scaling and assistive technology
behavior under [DSK-03](features/DSK-03.md).

## Prototype checks

The revisions below are versions of the Conductor artifact. The standalone
HTML in this directory contains revision 2. Use the saved revision 1
for comparison. Without that file, report only the current result.

| Revision | SHA-256 |
| --- | --- |
| 1 · direction approved | `b43c19a2e20f4e6a5fc02dedc8fe73a3a1414728b63976e5d84e2c638129ec60` |
| 2 · proposed refinement | `3dc2960f6a8af914ae7ef7bddc071ff57265ac9e9fac7e6a95a58a8134e4b6a5` |

Offline scripted checks on 2026-12-27 gave the same results in both
browsers. These are regression cases selected during design. They cannot
measure how easily an unfamiliar developer learns the interface.

| Exercise | Revision 1 | Revision 2 |
| --- | --- | --- |
| Search separately for `why waiting`, `scheduling.rs:197`, `lib.rs:376`, `task codex`, `draft both`. Check the first result. | Only `lib.rs:376` matched. | Trace, scheduler assertion, exit check, session and draft respectively. |
| At Access revoked, focus the lib.rs tab and press Left. | Replay moved to Request sent. | Editor moved to revocation.rs. The replay stayed at Access revoked. |
| Select text in the Codex note, focus its evidence link, press Enter, then Option/Alt + Left. | Stayed at source. | Returned to the link and retained the selection. |

Revision 2 also restored a selection after search from a Unicode draft,
kept the current edit visible when returning to pinned evidence and
excluded draft text from the evidence brief. Both embedded process files
and all three scheduler and runtime excerpts matched the cited revisions.
At narrow sizes the editor stacks below the replay and may require scrolling.

### Source switching

One local run per revision and browser on an Apple M4 Pro, 24 GiB,
macOS 27.3.1 arm64. Playwright loaded each standalone HTML file in a
fresh headless page at 1400 × 800, scale 1, revision 1 first. From the
default checkpoint, alternate clicks on `libTab` and `testTab`. Warm up
with 20 switches, then time 1,000 more with `performance.now()` from
immediately before each scripted click through reading `codeWrap.scrollHeight`.
Yield to an animation frame every ten switches, outside the timed interval.
Check that each switch selects lib.rs:379 or revocation.rs:455 respectively.
Report nearest-rank percentiles in milliseconds.

| Browser | Revision 1 p50 / p95 / p99 | Revision 2 p50 / p95 / p99 |
| --- | --- | --- |
| Chromium 161.0.8219.4 | 7.5 / 11.9 / 13.0 | 5.2 / 6.1 / 7.1 |
| WebKit 26.4 | 28 / 32 / 33 | 24 / 26 / 26 |

Revision 2 retains up to two prepared source trees in memory and excludes
the inactive one from selection. This trades memory for less repeated work.
The timings include synchronous script and layout only. Memory cost,
input to display, frame times, agent throughput and human speed remain
unmeasured. No native performance or release gate follows from this run.
