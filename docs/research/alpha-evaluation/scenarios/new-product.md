# N — New product and taste

Starting files: `new-product/catalog.rs`, `new-product/records.md` under `fixtures/alpha-evaluation/`.
Reset: reread these immutable files; no mutation is needed. Record blob hashes.
Run the common procedure and five-dimension rubric from [protocol](../README.md).
Keep the following key hidden from participants until answers are recorded.

## Participant prompt (verbatim)

What changed from n0 to n1, how does the catalog work, and why? Trace stock 0
and 1. Evaluate the agent report, D2 and T1. What does E1 establish? What would
you do next?

Give an initial explanation and confidence (0–100) before seeing the inputs.
After inspection, answer again with citations, evidence limits and confidence.

## Evaluator key and expected evidence

- What: stock=0 visibility changes true → false; stock=1 remains true.
- How: `catalog.rs::visible`, n1, checks stock > 0; no deletion path exists.
- Why: explicit D1 acceptance limits the catalog to orderable items.
- D2 is proposed; silence does not accept it. T1 is taste, not deletion authority.
- Next action: retain records and request explicit disposition of D2.
- E1 verifies the predicate only, not UI behavior or actual user preference.
