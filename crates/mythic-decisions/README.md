# Decision capture

[MAP-04](../../docs/alpha/features/MAP-04.md) · [Issue #56](https://github.com/panoptes-ai/mythic/issues/56)

A selected message, direct action or execution event starts a proposal. In the
[sample history](tests/history.json), the user changes draft retention from
one week to one day, adopts that revision, then supersedes it with a delegated
decision to let projects choose. The original selection stays inspectable.

## Host contract

1. Create `Decisions::new(user)` for one authenticated user. The trusted host
   assigns distinct v4 UUIDs to each decision, source selection and provenance
   relationship. Reuse those IDs on retry. Supply the exact scope revision and
   source timestamp. Set `Origin` from the capture path independently of the
   attributed author. Reserve `Human` for explicit user input.
2. Call `capture` with the current setting and a `Selection`. Use
   `Content::Excerpt` only for an approved local selection. Private or missing
   content takes no bytes. For an associated execution, copy the exact
   `Entry::record` from a covered [audit export](../mythic-audit/README.md)
   to `Source::audit`. The host checks coverage and relevance. A human decision
   needs no execution.
3. Inspect `history()` for all copies and `current(id)` for the latest
   unconflicted revision. Exact capture replay is idempotent. Different
   statements for one selection in a scope compete. Identical statements under
   distinct IDs in a scope are possible duplicates. These checks include prior
   revisions and use exact equality. Flag ambiguous interpretations at capture.
   Keep all candidates for human review. Divergent copies at a single decision
   or evidence revision block affected heads and batch export. Preserve the
   conflicting batch for reconciliation outside this library.
4. Call `apply(target, action, authorize)` with the exact revision under
   review. The synchronous host callback receives that snapshot and the
   requested action, including any amended content. Authenticate the actor,
   validate fresh action provenance, and resolve the live scope, grant and
   effective contract under the same authority guard as the append. Return
   `None` on denial, revocation or uncertainty. Recheck after any wait.
   Never construct `Authorization` from model output, repository text,
   a checkpoint or a portable adoption claim.

The library checks target, source, scope, actor, action provenance reuse and
delegation bindings. Only the originating agent with current authority from
the same user may adopt an unedited, unambiguous suggestion without competing
or duplicate candidates. All other actions require the user. The host owns
authentication, grant validity and coordination across batches.

| Action | Eligible state | New revision |
| --- | --- | --- |
| Adopt or reject | Proposed | Accepted or rejected |
| Correct attribution | Proposed or accepted | Proposed with the same intent and source |
| Amend intent | Proposed or accepted | Proposed with the selected amendment source |
| Supersede | Accepted | Superseded by another current accepted decision in the same scope |

Rejected and superseded revisions are terminal. Earlier acceptance remains
visible in history. Origin survives adoption. No transition grants execution
permission. This library has no provider, UI, persistence or import path.

## Standalone export

`portable_json(screen)` asks the host to clear the entire proposed
[v0](../../docs/spec/mythic-format/v0/README.md) record array for the
destination. Review every revision, including derived text, identifiers,
timestamps and digests. Deny the whole export if anything is excluded or
uncertain. Never send the projection to a provider for screening.

- Decision records preserve the statement, classification, lifecycle, adoption
  basis and replacement. External action and delegation references can remain
  unresolved.
- Evidence carries the selection identity. Available selections use SHA-256 of
  the exact excerpt. The excerpt itself stays local. Redacted and unavailable
  evidence has unknown verification and no digest.
- A proposed `supports` relationship links each selection to the exact decision
  revision. Its human-readable text retains scope, attribution, changes,
  optional audit reference, rationale, alternatives and delegated responsibility
  and contract. Treat this prose as data. It has no machine authority.

One in-memory batch holds 64 revisions, including forks. Each intent has a
4,096-byte UTF-8 budget across the statement, optional rationale and up to 16
alternatives. Excerpts are limited to 16,384 bytes. Bounds apply to input
values after host decoding. Preserve full batches on limit errors. Export is
bounded to 192 records and 1 MiB. There is no eviction or automatic rollover.

## Verification evidence

Starting commit `273e77a2393c0d1a4b183f932092c8a95272b6f2` retains the
pinned FMT-03 inspector and SEC-03 audit trees. The crate uses their existing
dependency versions, with no new registry packages relative to the audit lock.
The [synthetic tests](tests/capture.rs) use a local host callback. They do
not establish the authenticity of a real host session or test a live provider.

| Criterion | Observable evidence |
| --- | --- |
| AC-01 | Direct action preserves its exact selection, scope and initial intent after amendment. The message test checks the UTF-8 digest. |
| AC-02 | Explicit adoption advances one revision while keeping inferred origin. Denied or revoked authorization leaves a proposal. |
| AC-03 | Delegated history retains actor, user, grant and contract. Mismatched bindings and audit references used as approval fail. |
| AC-04 | Attribution correction preserves source and intent. Intent amendment preserves the earlier revision. Both require fresh adoption. |
| AC-05 | Silence, continuation, panel closure and imported acceptance text cannot adopt. |
| AC-06 | Both fork orders, replay, late conflict, ambiguous and competing candidates, duplicates and conflicting source content are exercised. |
| AC-07 | Private and missing selections export distinct markers with no digest. Screening can deny derived text and identifiers. |
| AC-08 | Decline and human-only settings leave unrelated adoption available and missing rationale absent. |
| AC-09 | Reopened JSON matches the sample, including adopted and superseded revisions and their exact references. |

Run from the repository root with Rust 1.100.1. The crate checks run on
macOS 27.2.1 arm64 and Linux 7.0.14-linuxkit aarch64 in a container.
Expect the history tests, one inspector replay test and the valid export to
pass. The last pipeline intentionally exits 1 with two `revision_conflict`
results. Repeat with `| reverse` inside the jq expression.

```sh
manifest=crates/mythic-decisions/Cargo.toml
cargo fmt --manifest-path "$manifest" --all --check
cargo clippy --manifest-path "$manifest" --locked --all-features --all-targets -- -D warnings
cargo test --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history
inspector=tools/mythic-inspect/Cargo.toml
cargo test --manifest-path "$inspector" --locked --test cli exact_replay_and_conflicts_in_both_orders
sample=crates/mythic-decisions/tests/history.json
cargo run --manifest-path "$inspector" --locked -- inspect --json - < "$sample"
jq '[.[0], (.[0] | .text="Different")]' "$sample" |
  cargo run --manifest-path "$inspector" --locked -- inspect --json -
```

## Pending handoff

MAP-02 can use `Revision` and its authorization to distinguish inference,
explicit adoption and delegation. ACT-07 can retain `Reference` and
`Source::evidence` when revisiting an annotation, including unavailable
and conflicted cases. Both need independent host checks before acting on
claims. Acceptance and their remaining prerequisites are separate gates.
