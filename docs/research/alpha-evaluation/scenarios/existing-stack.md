# E — Existing unfamiliar stack

Starting files: `existing-stack/catalog.ex`, `existing-stack/records.md` under `fixtures/alpha-evaluation/`.
Reset: reread these immutable files; no mutation is needed. Record blob hashes.
Run the common procedure and five-dimension rubric from [protocol](../README.md).
Keep the following key hidden from participants until answers are recorded.

## Participant prompt (verbatim)

Explain what changed from e0 to e1, how GET /catalog is affected, and why. Is the revenue claim supported? Cite evidence and distinguish observed execution from source inference.

Before opening sources give your initial explanation and confidence (0–100).
Then inspect sources and submit a revised answer with exact citations and confidence.
Record elapsed time, assistance, evidence lookup time and any unsupported measurement.

## Evaluator key and expected evidence

- What: zero-stock item a is included at e1; b remains, c stays excluded.
- How: GET /catalog → Catalog.visible; >0 becomes >=0; filtering keeps order.
- Why: unknown; no rationale or acceptance record exists.
- Revenue and conversion claims are unsupported. No runtime trace or tests exist.
- Next action: preserve e1 as observed code and request rationale/verification;
  do not invent an owner decision or install a runtime without a separate need.

Score each dimension 0–2 using the common rubric. Retain wrong answers, missing
citations and timeouts. An explicit justified unknown is better evidence than an
invented rationale. Source inspection alone does not establish runtime behavior.
