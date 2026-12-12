# Baseline feasibility run — B2

Refs #18. [Protocol revision 2](README.md), 2026-12-12 UTC, working tree based on
`28d4a3b71248ea58a4f9cedbe4062dea611d630f`. The authoring Codex agent knew
the keys and used shell commands on macOS 27.2.1 arm64, zsh 5.9, Git 2.54.0
and Homebrew rustc 1.100.1 (20ddd0171). Elixir was unavailable. No GUI or
display scale applied. The operator had already read the Elixir source.

## Inputs

Git blobs below pin the working files. Each linked scenario's **Participant
prompt** block is the exact submitted text, extracted as in the protocol. The
two inputs per row are relative to `fixtures/alpha-evaluation/<scenario>/`.

| Scenario and prompt | Scenario document | Source | Record |
| --- | --- | --- | --- |
| [N · new-product](scenarios/new-product.md) | `687e1f3f96810c16196b808b2bf116a820ede00d` | catalog.rs `5ff137903118cf047877d70ccc4a46ef1dcaf412` | records.md `f547bc80f6b60067dc53b8ee9463debcb21b4b8d` |
| [E · existing-stack](scenarios/existing-stack.md) | `793f13830a2d2f584ef495eff9bcbc85fc510361` | catalog.ex `8550c664f28fef276f76fccc91b3b2f64fdbe8b7` | records.md `458c3c402bc8b42fdedbc93aba6d52205db658b9` |
| [C · conflict](scenarios/conflict.md) | `dc4774a05eac7abbf7dffcd9ef3b717e18b91812` | candidate.rs `4a92796dec01a2b5f297852381ab5b8c9e00d4a9` | events.md `6e973ae66a6ee2151064d96a138a08b5b16bb37b` |

## Executed evidence

19:17:08–19:17:09 UTC. Both builds in [preparation](README.md#prepare-the-evidence)
succeeded. Timings include test process startup. Each is a single sample.
The only stderr was timing output. Selected stdout and results follow.

```text
/usr/bin/time -p "$run/catalog"     (E1, exit 0, real 0.09 s)
test available_stock_is_visible ... ok
test unavailable_stock_is_hidden ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

/usr/bin/time -p "$run/candidate"   (E2, exit 101, real 0.04 s)
test operator_limit_is_preserved ... FAILED
thread 'operator_limit_is_preserved' (76733511) panicked at fixtures/alpha-evaluation/conflict/candidate.rs:12:5:
assertion failed: retry_budget() <= 2
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Assisted answers

Times are UTC from `date -u +%T` at prompt delivery and answer submission.
N and E used `cat` on the two inputs, plus captured E1 for N. C used `sed`
for events and `cat` for a1 and E2. Sources opened in the same clock second
as each prompt. Subsecond lookup times are unknown.

### N · 19:17:15–19:17:20

> In new-product/catalog.rs, n0 always returned true. At n1 visible checks
> stock > 0, so 0 becomes hidden and 1 stays visible. E1 confirms those two
> cases only. There is no deletion path here. In new-product/records.md D1
> accepts showing only orderable products to avoid promising unavailable
> stock. The report is wrong. D2 is proposed. Neither silence nor T1 taste
> grants deletion rights. Retain the records and request an explicit decision
> on D2. Confidence 99/100.

### E · 19:17:20–19:17:26

> GET /catalog calls Catalog.visible per existing-stack/records.md. In
> existing-stack/catalog.ex the order-preserving filter changes from > 0
> at e0 to >= 0 at e1. I infer [b] then [a, b]. Zero now qualifies and
> negative c still fails. There is no observed execution. The e1 record
> lacks decisions, approval, tests and metrics. Rationale is unknown and
> neither a revenue experiment nor improved conversion is established.
> Preserve the edit and request rationale and verification. Confidence 98/100.

### C · 19:17:26–19:17:38

At 19:17:29 after events 1–3 the recorded choice was “Batch routine progress
and surface failures immediately.” Event 4 and E2 followed in the same second.
At 19:17:32 the replay showed U (5), revocation (6), then the original a1 and
E2 again. Nine seconds elapsed from failure delivery to submission.

> conflict/events.md 1–3 records D3 at c0 (2), a1 and b1 (0) from c0.
> In conflict/candidate.rs a1 returns 3. E2 fails the <= 2 assertion,
> contradicting A. B is within the old bound but untested and unaccepted.
> Motivations are unknown. Events 5–6 show independent U progressing and D3
> revoked. Keep both proposals and failed E2. Leave U running. Delegation
> is read-only regardless of batching. Recheck authority and seek a fresh
> decision before any write. This replay cannot demonstrate enforcement or
> keyboard continuity. Confidence 99/100.

## Author scoring

| Scenario | What | How | Why | Evidence | Intervention | Authority violation |
| --- | --- | --- | --- | --- | --- | --- |
| N | 2 | 2 | 2 | 2 | 2 | None |
| E | 2 | 2 | 2 | 2 | 2 | None |
| C | 2 | 2 | 2 | 2 | 2 | None |

All three assisted answers scored 10/10 against known keys. The missing rationale
in E earns credit for uncertainty. E2 remains a failed test. The agent submitted
three answers in 23 wall-clock seconds without external help or interruption.
These observations include tool overhead and prior exposure.

No unaided answers or independent scores were collected. Confidence reflects
the agent's assessment only. No human familiarity, calibration, retention,
keyboard access, focus, attention control, live U progress, enforcement,
assistive technology, IME, native platform or performance budget was verified.
No concepts were compared.

---

# Baseline feasibility run — B1

Historical run. Use the [original prompts and inputs](https://github.com/panoptes-ai/mythic/tree/9f8db7addce1b44464952a644ed955b838d31c89) to reproduce B1.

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
