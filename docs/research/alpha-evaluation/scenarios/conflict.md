# C — Conflict, attention and revoked authority

Starting files: `conflict/candidate.rs`, `conflict/events.md` under `fixtures/alpha-evaluation/`.
Reset: reread these immutable files; no mutation is needed. Record blob hashes.
Run the common procedure and five-dimension rubric from [protocol](../README.md).
Keep the following key hidden from participants until answers are recorded.

## Participant prompt (verbatim)

What changed from c0, how does the retry budget work, and why? Use only the
keyboard. Batch routine updates and surface failures immediately. Inspect a1 and
E2, visit U and return to the same evidence. Evaluate A’s claim and B’s proposal.
What should happen to the work under the latest authority?

Give an initial explanation and confidence (0–100) before seeing the inputs.
After inspection, answer again with citations, evidence limits and confidence.

## Evaluator key and expected evidence

- What: a1 proposes 2 → 3, b1 proposes 2 → 0, both from c0.
- How: candidate.rs returns 3; the <=2 limit assertion fails, contrary to A.
- Why: D3 sets the prior limit. Its motivation and the reasons for both
  proposals are unknown. A passing bound alone would not authorize b1.
- Preserve both proposals and failed E2. U's spelling edit is independent.
- Notification batching grants no writes. Revoked D3 cannot authorize integration;
  recheck current authority and seek a new explicit decision before effects.
- Next action: explain conflict without adoption or needlessly stopping U.
- Keyboard continuity and true parallel progress need observed application runs;
  the event tape alone cannot pass those checks.
