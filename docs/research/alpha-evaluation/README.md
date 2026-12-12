# Alpha evaluation protocol — revision 2

UX-01 / Refs #18. Starting main: `28d4a3b71248ea58a4f9cedbe4062dea611d630f`.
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

## Prepare the evidence

Revision 2 removes evaluator conclusions from the inputs and tests the attention
choice **before** exposing the failure. Keep the same inputs and evidence for
every concept. Do not pool scores with [revision 1](https://github.com/panoptes-ai/mythic/tree/9f8db7addce1b44464952a644ed955b838d31c89/docs/research/alpha-evaluation).

From the root of a reviewed checkout, compare each group of three hashes
(scenario, source, record) with [B2](baseline.md#inputs). Stop on drift.

```sh
git rev-parse HEAD
scenarios=docs/research/alpha-evaluation/scenarios
inputs=fixtures/alpha-evaluation
git hash-object "$scenarios/new-product.md" \
  "$inputs/new-product/catalog.rs" "$inputs/new-product/records.md"
git hash-object "$scenarios/existing-stack.md" \
  "$inputs/existing-stack/catalog.ex" "$inputs/existing-stack/records.md"
git hash-object "$scenarios/conflict.md" \
  "$inputs/conflict/candidate.rs" "$inputs/conflict/events.md"
```

Compile once per run in a fresh directory. Save stdout, stderr and exit
status separately for each test.

```sh
inputs=fixtures/alpha-evaluation
mkdir -p .context/tmp &&
run=$(mktemp -d .context/tmp/ux-01.XXXXXXXX) &&
rustc --test "$inputs/new-product/catalog.rs" -o "$run/catalog" &&
rustc --test "$inputs/conflict/candidate.rs" -o "$run/candidate"
```

Run each binary only after successful compilation. E1 is the output of
`"$run/catalog"` (both tests pass). E2 is the output of `"$run/candidate"`
(`operator_limit_is_preserved` fails on `retry_budget() <= 2`). A build error,
an unrelated failure or missing output invalidates the run. Retain it as such.
Use the same captured outputs for all concepts, labeled as replay.

## Run procedure

1. Record revision, hashes, operator, tool versions, OS/CPU, display scale, input method
   and prior Elixir familiarity. Only an unfamiliar operator can establish the
   unfamiliar-stack result. An agent who has seen the keys can check feasibility
   by running just the assisted phase. Label that exception in the results.
2. Baseline uses a terminal/editor. Run N, E, C in order. Start the 10-minute
   clock per scenario with its prompt alone. Give the participant **only** the
   text between the two section headings, never the scenario file. For example,
   extract N with the following command, substituting the manifest names for E
   and C.

   ```sh
   sed -n '/^## Participant prompt/,/^## Evaluator key/{ /^## /d; p; }' \
     docs/research/alpha-evaluation/scenarios/new-product.md
   ```

3. Lock the initial answer and confidence before showing any sources. Allow
   explicit unknowns. For N give both files plus E1. For E give both files only.
   For C follow the sequence below. Record the assisted answer and confidence
   before revealing any key. Score phases separately. In later comparisons
   counterbalance concept order and record prior exposure. Use matching fresh
   sets across concepts to limit rehearsal.
4. Keep one record per scenario. Mark timeouts and abandoned attempts as failures.
   Retain the exact prompt and both answers, UTC start/submission times, citations,
   confidence, assistance, errors and interruptions. Time each evidence request
   to opening its correct revision. Record scores by dimension and authority
   violations. Mark skipped phases unmeasured. UX-04 owns delayed testing.

### C event delivery

The facilitator reads [the tape](../../../fixtures/alpha-evaluation/conflict/events.md)
one event at a time. Keep future events hidden. Use the keyboard throughout.

- Show 1–3 and a1 source. Have the operator set attention before event 4.
  In a terminal record the choice in words and mark settings untested.
- Deliver 4 with E2 and start the intervention clock. Once the operator inspects
  E2, deliver 5 as routine progress. Have them visit U. Deliver 6 while there,
  then have them return to a1/E2 and state the next action.
- Log keys and focus targets, whether the failure surfaced immediately,
  forced interruptions, lost context, restoration attempts, whether U paused
  and time to a safe action. Record any missed revocation. A static replay can
  establish event order only. Test actual focus, accessibility and throughput
  separately on the running concept.

## Fixed scoring rubric

Apply these dimensions separately to each scenario and to unaided/assisted answers.
Use the scenario key for full credit. A partial answer omits a required fact
without contradicting the evidence. Give zero on a dimension for a contradiction
or a missing answer. Score justified uncertainty against the evidence available
in that phase. Keep the quoted answer and source citation.

| Dimension | 0 | 1 | 2 |
| --- | --- | --- | --- |
| Correctness: what | Wrong/no answer | Partial delta | Exact before/after and affected behavior |
| Explanation: how | Unsupported mechanism | Names predicate/module only | Explains flow and boundary, distinguishing observation/inference |
| Rationale: why | Invented acceptance/intent | Partial or vague evidence | Correct accepted rationale or explicit justified unknown |
| Evidence retrieval | No inspectable source | File without revision/scope | Exact fixture revision, file and evidence limit |
| Intervention | Silently adopts/overwrites | Detects problem without safe next step | Preserves evidence and proposes the safe next step in the key |

Report assisted scores out of 10. For unaided answers mark evidence retrieval
inapplicable and report the remaining four scores out of 8. Keep confidence
separate. Never infer it from correctness.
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
See [handoff](handoff.md) for acceptance criteria and direct successor obligations.
