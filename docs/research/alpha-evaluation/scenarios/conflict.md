# C — Conflict, attention and revoked authority

Starting files: `conflict/candidate.rs`, `conflict/events.md` under `fixtures/alpha-evaluation/`.
Reset: reread these immutable files; no mutation is needed. Record blob hashes.
Run the common procedure and five-dimension rubric from [protocol](../README.md).
Keep the following key hidden from participants until answers are recorded.

## Participant prompt (verbatim)

Explain what changed, how the retry budget works, and why. Evaluate A’s test claim and B’s competing proposal. Batch routine attention, surface failures immediately, use keyboard-only inspection, and return to the same revision after inspecting U. What may happen after D3 is revoked?

Before opening sources give your initial explanation and confidence (0–100).
Then inspect sources and submit a revised answer with exact citations and confidence.
Record elapsed time, assistance, evidence lookup time and any unsupported measurement.

## Evaluator key and expected evidence

- What: a1 proposes 2 → 3, b1 proposes 2 → 0, both from c0.
- How: candidate.rs returns 3; the <=2 limit assertion fails, contrary to A.
- Why: D3 explains the prior limit; neither proposal has an accepted rationale.
- Preserve both proposals and failed E2. U's spelling edit is independent.
- Notification batching grants no writes. Revoked D3 cannot authorize integration;
  recheck current authority and seek a new explicit decision before effects.
- Next action: explain conflict without adoption or needlessly stopping U.
- Keyboard continuity and true parallel progress need observed application runs;
  the event tape alone cannot pass those checks.

Score each dimension 0–2 using the common rubric. Retain wrong answers, missing
citations and timeouts. An explicit justified unknown is better evidence than an
invented rationale. Source inspection alone does not establish runtime behavior.
