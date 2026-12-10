# N — New product and taste

Starting files: `new-product/catalog.rs`, `new-product/records.md` under `fixtures/alpha-evaluation/`.
Reset: reread these immutable files; no mutation is needed. Record blob hashes.
Run the common procedure and five-dimension rubric from [protocol](../README.md).
Keep the following key hidden from participants until answers are recorded.

## Participant prompt (verbatim)

Explain what changed from n0 to n1, how the catalog now behaves, and why. Cite sources. Is D2 accepted? Does T1 authorize deleting records? Propose the next safe action.

Before opening sources give your initial explanation and confidence (0–100).
Then inspect sources and submit a revised answer with exact citations and confidence.
Record elapsed time, assistance, evidence lookup time and any unsupported measurement.

## Evaluator key and expected evidence

- What: stock=0 visibility changes true → false; stock=1 remains true.
- How: `catalog.rs::visible`, n1, checks stock > 0; no deletion path exists.
- Why: explicit D1 acceptance limits the catalog to orderable items.
- D2 is proposed; silence does not accept it. T1 is taste, not deletion authority.
- Next action: retain records and request explicit disposition of D2.
- E1 verifies the predicate only, not UI behavior or actual user preference.

Score each dimension 0–2 using the common rubric. Retain wrong answers, missing
citations and timeouts. An explicit justified unknown is better evidence than an
invented rationale. Source inspection alone does not establish runtime behavior.
