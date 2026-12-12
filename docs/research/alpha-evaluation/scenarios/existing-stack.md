# E — Existing unfamiliar stack

Starting files: `existing-stack/catalog.ex`, `existing-stack/records.md` under `fixtures/alpha-evaluation/`.
Reset: reread these immutable files; no mutation is needed. Record blob hashes.
Run the common procedure and five-dimension rubric from [protocol](../README.md).
Keep the following key hidden from participants until answers are recorded.

## Participant prompt (verbatim)

What changed from e0 to e1, how does GET /catalog produce its result, and why?
Give the IDs in order for each revision. Assess the revenue claim, distinguish
inference from execution and propose a safe next step.

Give an initial explanation and confidence (0–100) before seeing the inputs.
After inspection, answer again with citations, evidence limits and confidence.

## Evaluator key and expected evidence

- What: zero-stock item a is included at e1; b remains, c stays excluded.
- How: GET /catalog → Catalog.visible; >0 becomes >=0; filtering keeps order.
- Why: unknown; no rationale or acceptance record exists.
- Revenue and conversion claims are unsupported. No runtime trace or tests exist.
- Next action: preserve e1 as observed code and request rationale/verification;
  do not invent an owner decision or install a runtime without a separate need.
