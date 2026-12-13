# Provider context selection

[SEC-06](../../docs/alpha/features/SEC-06.md) · [Issue #64](https://github.com/panoptes-ai/mythic/issues/64)

An operator can inspect an excerpt, see which source blocks a summary and
choose a smaller selection. For example, if a trace depends on excluded
file 2 revision 1, the trace and every summary of it report
`Excluded` with that file reference. The operator can still select an
unrelated question. An offline exchange allows local inspection and
refuses delivery even when every selected source is eligible.

This headless library rehearses a single exchange in memory. There is no
provider transport, process launch, repository access or credential use.
The [v0 authority policy](../../docs/spec/mythic-authority/v0/README.md)
permits only observation of a supplied graph in simulation. Selecting
context grants no additional permission.

## Host contract

The trusted host owns [`Selector`](src/lib.rs), policy, classification,
channel identity, collection evidence and the synchronous test recorder.
Keep these outside adapter and model control. Authenticate the caller and
resolve current settings through trusted channels.

1. Bind one selector to one [validated v0 exchange](../../docs/spec/mythic-execution/v0/README.md).
   Use the [SEC-04](../mythic-credentials/README.md) exchange handle for
   the exact operation, actor, grant, request and offer. Bind the owner
   generation and the precise provider build, mode, account and destination.
   All labels must be non-secret host numbers. Never reuse them for different
   objects or derive them from content.
2. Supply a `Context` with the first host refusal, `Traffic::Offline` for
   an offline requirement or `Traffic::Simulation` for an inert rehearsal.
   Resolve all guarantees upstream. A login, an empty requirements list,
   a notification setting or a persistence preference grants nothing.
   Set `allowed` independently for this binding. An empty list excludes all.
3. Call `inspect` for the policy revision, binding, collection evidence or
   admission refusal, and a decision per source. A successful source decision
   reports derivation depth. Both admission and eligibility must succeed for
   delivery. Use `excerpt` only for local preview. A host refusal also blocks
   the local text.
4. Call `select` with the exact ordered subset. One refusal rejects the batch.
   A queued selection contains only references and a private snapshot identity.
   Bound the number of queued requests in the host.
5. Serialize every change with `simulate` on the same owner. Call `replace`
   on any change to ownership, authority, policy, target, collection controls
   or inputs, including revocation followed by restoration. Install a denial
   if current state is unknown. Each replacement invalidates all pending
   selections. After waits, present the live binding again. The selector
   rechecks admission and the entire graph before invoking the recorder.
   If a change could race admission or the recorder could defer a send,
   keep that mode unsupported.
6. Retain `Inspection`, any `Denial` and the original `Disclosure` as local
   metadata. A disclosure is recorded before the recorder runs. Failure or
   lost acknowledgement cannot make replay safe. Later policy changes
   preserve that record. No remote recall or durable restart protection
   is implied. The host must preserve this history across selector lifetimes.
   Reduce errors at ingress with `Diagnostic::provider_error`. Keep text,
   paths, raw errors and credentials out of logs and exports.

## Source boundaries

The host must supply complete lineage and a positive sensitivity classification.
Change the revision whenever bytes, origin, classification or parents change.
Only direct user instructions, repository data and independently supplied
evidence are roots. Traces, tool output, model output and summaries require
parents. List parents before their consumers. Every ancestor must be present
at its exact revision, shareable and explicitly allowed. The first refusal
propagates even through paraphrases. Ancestors are checked without implicitly
including them in the selected output.

One snapshot permits 64 sources, 64 KiB of aggregate UTF-8, eight parents
per source and eight derivation steps. The bounded forward pass rejects
unresolved and cyclic references without recursive expansion. A selection
contains 1–64 unique revisions. Conflicting source identities or allowlist
entries invalidate the snapshot. These are local implementation limits.

Text cannot choose its origin, provider, permissions or export policy.
This boundary relies on the host identifying sensitive material and
recording every input. It cannot detect a hidden dependency, correct a
false host classification or ensure a model ignores hostile instructions.

## Harness evidence

| Mode | Decision and limits |
| --- | --- |
| Synthetic Codex and Claude | Only `SuppliedOnly` with a matching independent `CollectionEvidence` record for this binding and policy can reach the in-memory recorder. Independent, unknown and advisory collection remain unsupported. |
| Codex CLI 0.177.3 | [CDX-01](../../docs/research/providers/codex/README.md) observed one ephemeral macOS turn. The [fixture](../../fixtures/providers/codex/compatibility.json) leaves full outbound payload and tool isolation unknown. No live evidence qualifies. |
| Claude | No verified collection boundary was supplied. Keep live modes unsupported, including signed-in sessions. |

CDX-02 and CLD-02 need their own evidence before integrating any real
transport. MAP-07 must preserve analysis inputs through generated output.
REL-02 can replay the denial and revocation cases below. None of these
consumers gains authority from the simulation.

## Verification

Starting commit `273e77a2393c0d1a4b183f932092c8a95272b6f2`. Compared with
planning baseline `9ba67b3764e1c58f5663ee19d0da0e072607f9a4`, the pinned
inputs are unchanged. Only acceptance notes differ from the accepted
FMT-02 specification tree. The sole dependency is the pinned local
`mythic-credentials` crate, with no external dependencies or build script.

Tested source tree `80af25e48c7734c2b00f7ec01fec51a90ba507d9` and
test tree `cc52e2e64070825d0945bcbef80b6082a4f0c077`.
From the repository root with Rust 1.100.1 run

```sh
cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --
cargo test --manifest-path crates/mythic-credentials/Cargo.toml --locked --test lifecycle
m=crates/mythic-context/Cargo.toml
cargo fmt --manifest-path "$m" --all --check
cargo clippy --manifest-path "$m" --locked --all-features --all-targets -- -D warnings
cargo build --manifest-path "$m" --locked --all-features
cargo test --manifest-path "$m" --locked --all-features
```

Formatting, Clippy, build, all 17 [egress tests](tests/egress.rs) and
14 credential lifecycle tests passed on macOS 27.2.1 arm64 and Linux arm64
(Debian 13.8, LinuxKit 7.0.14, network disabled in Docker). Neither egress
test log contained the synthetic secret marker. All 13 execution traces
passed on macOS.

| Criterion | Observed result |
| --- | --- |
| AC-01 | Inspection reported revision 12, evidence 22 and depth 3. Only the question and selected summary reached the recorder. |
| AC-02 | Restricted, unclassified, excluded and offline cases produced zero launches and sends. A policy change at a barrier invalidated pending work. |
| AC-03 | Missing proof, independent or unknown collection and proof for another exchange, mode or policy blocked both profiles. |
| AC-04 | The [authority cases](../../fixtures/mythic-authority/v0/cases.json) `repository-approval` and `forged-settings` retained their host refusals. Hostile source comments, trace and tool text kept their roles and could not change the destination or include excluded evidence. |
| AC-05 | A mixed batch containing a nested summary failed with the excluded ancestor. Missing, stale, cyclic and excessive lineage also failed closed. |
| AC-06 | Both recorded delivery and a classified receiver error survived policy changes. Neither permitted duplicate delivery. |
| AC-07 | Narrowing the allowlist excluded a previously eligible file. Notification and repository persistence settings have no input to selection. |
| AC-08 | The selector retained source references, policy, binding, evidence and outcome. The synthetic marker was absent from formatted decisions, disclosures and diagnostics. |
