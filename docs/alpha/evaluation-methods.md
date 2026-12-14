# Alpha evaluation methods

This amendment separates the two human methods in the
[original UX-05 scope](https://github.com/panoptes-ai/mythic/blob/1d88580043844c355394d30aad8fc02a1eae0fdc/docs/alpha/features/UX-05.md).
It leaves [UX-01 revision 2](../research/alpha-evaluation/README.md), its inputs,
rubric and provisional budgets unchanged. The split is retrospective. The
guided session was exploratory and cannot validate a new success threshold.

| Method | Question | Permitted use |
| --- | --- | --- |
| UX-01 B2, key-aware agent | Can the fixtures and checks run? | Reproduction only |
| [UX-05](features/UX-05.md), guided HTML | Could someone finish the guided review and in what order did the interface reveal evidence? | Inform UX-02 exploration |
| [UX-08](features/UX-08.md), terminal and editor | What can an independent developer explain and safely do without Mythic? | Scored reference for UX-03 and UX-07 |

## Guided review

Identify the HTML revision and input blobs. Record deviations from the original
prompts, assistance, exposure and restarts separately. In N, E and C, lock the
initial response and confidence before displaying any source. Record a second
lock after inspection. For each scenario use its own prompt as time zero.
Check event order as well as elapsed time because two events can share a
millisecond. Keep incomplete phases, errors and timeouts visible. Missing
observations stay unmeasured. Stop on input drift or an ambiguous lock order.

For C, check the sequence from attention entry through failure, unrelated
progress, the visit to U, revocation, return to the same evidence and action
submission. Use failure delivery as zero for these offsets. Showing a message
does not prove it was noticed. Submitting an action does not establish safety.
Do not use automatic file displays as independent retrieval times.

### Approved input for UX-05

The following is the permitted extract for the version 3 handoff. It is
sufficient to document the session without distributing the private export.
Keep raw responses, confidence, scores, consent, identifiers and absolute
timestamps out of the handoff, issues and ledger.

- Change review HTML v3, SHA-256 `f10d37d3177883f17b59a417bc8d5f14bcc512048b801d51b0c7f3acc9120fa9`.
- Starting revision `6960ea2c8e619cd5e9cba75a119f65fc6539b304`. All nine
  [B2 blob IDs](../research/alpha-evaluation/baseline.md#inputs) matched.
- The interface paraphrased the opening questions, offered the original
  wording on demand, grouped files by topic and allowed pinning citations.
  Some files opened automatically. Prior exposure is unresolved.
- One session completed N → E → C with six locks, each initial lock before
  evidence in log order. No timeout was recorded.

| Scenario | Initial lock (ms) | Assisted lock (ms) |
| --- | ---: | ---: |
| N | 40466 | 112195 |
| E | 68917 | 93042 |
| C | 23192 | 65350 |

In C the attention entry preceded the failure in the same millisecond.
Offsets from failure were +1351 ms for routine progress, +2209 ms for the
visit to U, +2784 ms for revocation, +3409 ms for return to a1, +4275 ms
for return to E2 and +15125 ms for action submission. This is event replay.
Independent lookup, keyboard-only operation, live focus, concurrency,
recognition of revocation and time to safe action remain unmeasured.

## Independent comparison

Use a fresh participant who has not rehearsed these scenarios. Follow the
original terminal/editor procedure verbatim and have a separate scorer verify
the locked responses against the fixed rubric. Keep the two phases separate
and report authority violations independently. Never pool observations across
methods or fill a missing phase with a different run.

UX-02 may explore concepts after acceptance of the guided handoff and its
own Ready review. The guided mockup cannot count as a matched comparison
arm. UX-03 requires the scored UX-08 reference and comparable conditions
before choosing a direction. If evidence cannot support a comparison,
record the gap and specify a revised experiment. UX-07 also needs UX-08.
This amendment grants no participant outreach, product approval or change
to the release gates.
