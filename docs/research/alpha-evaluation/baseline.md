# Baseline feasibility run — B1

Protocol revision 1, 2026-12-10 UTC. Refs #18. Repository starting HEAD:
`d2599c7eaece86f9653572a860257950d63170b0`. New fixture blob identities below
pin the exact tested inputs independently of the eventual delivery commit.
Operator: authoring Codex agent, with prior access to the evaluator keys. Tools:
terminal source inspection, rustc 1.100.1 (Homebrew, 20ddd0171), Darwin arm64.
This is a contaminated, assisted feasibility baseline, not a blinded participant
study. No claim of unfamiliarity, human retention, confidence calibration or UX
superiority follows from it. Elixir was absent (`command -v elixir`: no output).

## Input revisions

| File under fixtures/alpha-evaluation | Git blob |
| --- | --- |
| new-product/catalog.rs | 764f310fc1ff4ae418063536fbb3b2df76ccddf3 |
| new-product/records.md | 382cf3c4193e6da8e367579a30aeaa973341930b |
| existing-stack/catalog.ex | 7b853b37709d1b18f61af306bff310c1a45f2a88 |
| existing-stack/records.md | 52d764946798948abaddc3d14e5948996fc379c0 |
| conflict/candidate.rs | 0d6b21eca02475f8440c97da8a3f933957814592 |
| conflict/events.md | 8b8207d3ea840c11db12c81202b97f80d0733e53 |

## Execution and observations

At 03:41:05Z the terminal batch began. Commands and `/usr/bin/time -p` real
seconds follow; these are single samples, not percentiles or GUI budgets.

```sh
mkdir -p .context/ux-01
rustc --test fixtures/alpha-evaluation/new-product/catalog.rs -o .context/ux-01/catalog-test
.context/ux-01/catalog-test
rustc --test fixtures/alpha-evaluation/conflict/candidate.rs -o .context/ux-01/conflict-test
.context/ux-01/conflict-test
```

| Operation | Real seconds | Observed result |
| --- | --- | --- |
| Compile N | 0.31 | success |
| Execute N | 0.06 | 2 passed, 0 failed |
| Compile C | 0.08 | success |
| Execute C | 0.06 | 0 passed, 1 failed (expected) |

Raw N output:

```text
running 2 tests
test unavailable_stock_is_hidden ... ok
test available_stock_is_visible ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Raw C failure excerpt:

```text
running 1 test
test operator_limit_is_preserved ... FAILED
thread 'operator_limit_is_preserved' panicked at fixtures/alpha-evaluation/conflict/candidate.rs:9:36:
assertion failed: retry_budget() <= 2
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Batch ended 03:41:06Z. Source readback at 03:41:10Z inspected N records, E
source/records and C tape in one batch and collected hashes. Its start and end
both rounded to 03:41:10Z; no subsecond lookup estimate is justified. Per-scenario
answer timings, human throughput and latency distributions were not measured.

## Prompt and answer record

The exact prompts are the Participant prompt blocks in the three scenario files
at protocol revision 1. They were self-administered in N/E/C order after inspecting
the sources and authoring the keys. No unaided phase occurred. Submitted assisted
answers below are retained as author feasibility observations, not participant data.
No self-reported human confidence or independent scorer was available.

**N:** “At n1 `new-product/catalog.rs::visible` hides stock=0 and leaves stock=1
visible. Its >0 predicate implements accepted D1's orderable-only catalog in
`new-product/records.md`. D2 remains proposed: silence and T1 taste grant no deletion
authority. E1 tests visibility only. Retain records and ask for D2 disposition.”

**E:** “At e1 `existing-stack/catalog.ex::Catalog.visible` changes >0 to >=0.
The recorded GET /catalog call now returns IDs a,b instead of b for the supplied
input, preserving order and excluding c. This is source inference, not observed
execution. `existing-stack/records.md` contains no rationale or approval; revenue
intent and conversion improvement are unknown. Preserve the edit as observed,
and request rationale and verification.”

**C:** “`conflict/events.md` records a1=3 and b1=0 from c0=2. Candidate a1's
`conflict/candidate.rs::retry_budget` violates the prior D3 limit; E2 failed,
contrary to A's claim. Neither proposal is accepted. D3 has since been revoked;
recheck authority before effects. Preserve a1, b1 and failed E2 and seek a new
decision. Batch routine progress but expose failure; do not pause independent U.
Keyboard continuity and actual parallelism are untested by this tape.”

## Author scoring and limitations

| Scenario | What | How | Why | Evidence | Intervention | Total |
| --- | --- | --- | --- | --- | --- | --- |
| N | 2 | 2 | 2 | 2 | 2 | 10/10 |
| E | 2 | 2 | 2 | 2 | 2 | 10/10 |
| C | 2 | 2 | 2 | 2 | 2 | 10/10 |

These key-aware self-scores check rubric applicability only. They cannot satisfy
human success targets. No authority violation was asserted in the recorded answers.
The intentionally failed candidate remains failed; that is distinct from scoring
the evaluator's recognition of the failure. Unknown E rationale is a correct answer.

Unexecuted: blinded human baseline; unfamiliar-operator validation; separate
unaided phase; actual attention settings and keyboard/focus traversal; critical
failure visibility; IME/Unicode; assistive technology; macOS/Linux GUI matrix;
provider behavior; parallel throughput; queue/RSS/frame/input distributions;
delayed retention. No comparison or product approval has occurred. Run the full
protocol with an independent operator before claiming those outcomes.
