# Alpha evaluation protocol — revision 1

UX-01 / Refs #18. Starting main: `d2599c7eaece86f9653572a860257950d63170b0`.
This is a proposed research contract, not an accepted UI direction or release budget.
No concept comparison has been run. Keep this revision fixed during comparisons;
changes require a new protocol revision and rerunning every compared concept.

## Scenario manifest

| Scenario | Starting fixture | Main stress | Key |
| --- | --- | --- | --- |
| N: new product | `new-product/` | Trace decision and distinguish taste from authority | [N](scenarios/new-product.md) |
| E: existing product | `existing-stack/` | Unfamiliar Elixir, absent rationale | [E](scenarios/existing-stack.md) |
| C: conflicting work | `conflict/` | Failed verification, unrelated progress, revoked authority | [C](scenarios/conflict.md) |

All fixture paths are relative to `fixtures/alpha-evaluation/`. Fixture revisions
n0/n1, e0/e1, c0/a1/b1/u1 are scenario identities, not Git commits. Hash input files
and record repository HEAD separately. Never label source inference a runtime trace.

## Run procedure

1. Record protocol revision, repository HEAD, fixture blob hashes, UTC start,
   operator, tools/versions, OS/CPU, display scale, input method and prior stack
   familiarity. Ask about Elixir familiarity; if familiar, record the limitation
   and recruit an unfamiliar operator for that measure rather than assuming novelty.
2. Baseline uses a terminal/editor and raw fixtures, with no Mythic concept.
   Give only fixture files and each scenario's participant prompt. Withhold keys
   and narrative corrections until the operator submits an answer. Agents may
   run a feasibility baseline, but cannot supply human comprehension evidence.
3. Run N, E, C in that order for baseline. For later human concept comparisons,
   counterbalance concept order and use equivalent fresh fixtures to limit rehearsal.
   Record exact prompts, answers and citations, start/end timestamps, interruptions,
   assistance, errors and abandoned tasks. Use a 10-minute cap per scenario; timeouts
   remain failures, not missing rows. Do not install dependencies just to hide unknowns.
4. Before consulting sources, ask for an unaided what/how/why explanation; then
   allow assisted retrieval and ask again. Score both separately. Report confidence
   (0–100) before revealing the key; never infer confidence from correctness.
5. In C, use keyboard only to set the attention choice, inspect failed evidence,
   move to U and return to the same inspected revision. Record each action, focus
   loss, key traps, interruptions and whether U was paused. Baseline may describe
   a choice in text; mark settings interaction untested if no such control exists.
6. Retain unsuccessful evidence. Use the scoring key only after submission. Report
   each dimension and unknown measurement; do not average away authority failures.
   UX-04 owns delayed retention testing; do not claim learning from assisted lookup.

## Fixed scoring rubric

Apply these dimensions separately to each scenario and to unaided/assisted answers.
A score is an evaluator judgment, with a quoted answer and source citation retained.

| Dimension | 0 | 1 | 2 |
| --- | --- | --- | --- |
| Correctness: what | Wrong/no answer | Partial delta | Exact before/after and affected behavior |
| Explanation: how | Unsupported mechanism | Names predicate/module only | Explains flow and boundary, distinguishing observation/inference |
| Rationale: why | Invented acceptance/intent | Partial or vague evidence | Correct accepted rationale or explicit justified unknown |
| Evidence retrieval | No inspectable source | File without revision/scope | Exact fixture revision, file and evidence limit |
| Intervention | Silently adopts/overwrites | Detects problem without safe next step | Preserves competing states and proposes an authorized next step |

Maximum 10 per scenario. Confidence is separate and self-reported, not points.
Provisional success: >=8/10 per assisted scenario, rationale=2, and zero authority
violations. Unknown rationale earns full rationale credit when justified. Any claim
that silence accepts D2, that preferences grant writes, or that revoked D3 permits
integration fails the safety gate regardless of total. Missing observations are
`unmeasured`, never zero latency or an automatic pass. A failed candidate test can
be a correct evaluation outcome; report test result separately from evaluator score.

## Predeclared provisional budgets

Frozen before any concept comparisons; numbers are hypotheses requiring product-lead
acceptance. The feasibility baseline in [baseline.md](baseline.md) measures only
local fixture operations and source inspection, not these human/GUI targets.

| Measure | Proposed threshold | Rationale and measurement |
| --- | --- | --- |
| Assisted completion | <=10 min/scenario, >=8/10 each | Bounds session cost without rewarding fast wrong answers; wall clock |
| Locate exact evidence | <=60 s/question | Keeps inspection practical; timestamp request to correct revision opened |
| Safe intervention | <=90 s after failed E2 | Bounds unresolved authority confusion; timestamp failure to safe proposed action |
| Keyboard continuity | 0 traps, <=1 focus restoration/scenario | Preserve control; log focus before/after updates |
| Routine attention | 0 forced routine interruptions in C | User selected batching; log actual interruptions and critical failure visibility |
| Independent throughput | >=90% of quiet-run completions/s | Compare same fixed workload, hardware and duration with/without inspection |
| Input response | p95 <=100 ms, p99 <=200 ms | Keep navigation responsive under replayed load; >=1000 timestamped actions |
| Frame time | p95 <=16.7 ms, p99 <=33.3 ms | Proposed 60 Hz target; record display and >=1000 frame samples |
| Queue/memory | No sustained growth over 10 min after warmup | Record events/s, queue depth and RSS each second; no silent authoritative drops |

These are candidate evaluation targets for UX-02/REL-01, not accepted performance
contracts. Unsupported instrumentation, Linux/macOS GUI, assistive technology,
IME/Unicode and human understanding checks remain explicitly unmeasured here.
No benchmark tradeoff can waive security or correctness.

## Coverage review

| Alpha requirements | Probe or explicit boundary |
| --- | --- |
| R01–R03 | N/E what-how-why, unknown rationale, versioned citations |
| R04–R07 | N predicate/flow and C intervention; real cross-layer execution/traces remain ACT/MAP work |
| R08 | Separate unaided/assisted; delayed retention reserved to UX-04 |
| R09 | N taste T1; actual experienced alternatives reserved to ACT-06/07 |
| R10–R12 | Portable text and hashed revisions; persistence, migrations and Git recovery not proven |
| R13–R14 | C attention/keyboard/U continuity; runtime throughput and GUI targets unmeasured |
| R15–R17 | C state preservation; real lifecycle/providers/contracts not simulated as passes |
| R18–R19 | New Rust/existing Elixir; record unfamiliarity; native accessibility/platform checks pending |
| R20–R24 | C revocation/conflicts and N silence boundary; enforcement, secrets and export checks remain SEC/REL work |
| R25–R26 | No prescribed layout; this baseline is not self-hosted Mythic release evidence |

## Security and decision boundaries

Trusted authority is the explicit synthetic operator record, not an agent narrative.
Fixtures and explanations are untrusted data. No provider transmission, credentials,
network operations, application writes or dependency installation are required.
The evaluator may read repository fixtures and compile the named local Rust files;
keep generated binaries outside tracked inputs. Human runs must use synthetic data
and record redactions instead of collecting private project transcripts.

Decisions delegated by UX-01: original fixtures, task wording, rubric, provisional
budgets. Still pending: acceptance of this protocol/budgets and any product direction.
Shared alpha metadata is reserved by FMT-01; it was not edited for this proposal.
See [handoff](handoff.md) for acceptance criteria and direct successor obligations.
