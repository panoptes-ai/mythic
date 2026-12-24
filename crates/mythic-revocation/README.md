# Revocation during local execution

[SEC-05](../../docs/alpha/features/SEC-05.md) · [Issue #63](https://github.com/panoptes-ai/mythic/issues/63)
· Pickup `a9bcfdb91e8bff7c06cf26e771e9f9c11a911035`

A task can lose permission to work while its owner still has permission to
stop it. The [gate](src/lib.rs) distinguishes those decisions from permission
to publish or remove files. A sent request, an acknowledgment and a verified
stop are separate facts.

## Host responsibilities

Run one serialized owner per job on a blocking worker. Use the host's
authenticated policy store to resolve the actor, authority, operation,
applicable ceilings and exclusive custody. Supply the complete RUN-02 job,
exact authority reference and current positive policy revision as a `Ticket`.
Resolve `Access` independently for this job. Its default denies everything.
Never derive these inputs, review responses or helper pins from a checkout,
adapter, model output or historical event.

- Start `Gate::new` once with a fresh SEC-03 history, independently held
  genesis and unique host record series. Keep ownership through teardown.
  A ticket identifies a review. Knowing its fields confers no authority.
- Apply an adopted change with `replace` against the complete previous ticket.
  Every change increments the revision, including restoration of identical
  settings. A different actor, job or authority needs separate resolution.
  Never substitute a newer ticket into a queued request.
- Process outstanding changes at every barrier, including after waits.
  Serialize the final review, evidence retention and effect admission with
  policy updates. Keep the target and custody stable through the effect.
  An update takes effect when the owner applies it. An earlier admission
  can still have effects. If the host cannot maintain this ordering, deny.
- The retention callback must store the full event independently in sequence
  before returning success. Bound its I/O and queue. Do not call back into
  the owner. On a failed check return false or None to the broker, preserve
  the error and inspect `status().evidence_gap` before continuing.

## Effect boundaries

| Operation | Required host behavior |
| --- | --- |
| [Offline marker](../mythic-enforcement/README.md) | Pass a validated v0 exchange, exact SEC-02 policy and independently verified helper to `queue_marker`. Review `launch_marker` and `commit_marker` separately. Launch includes the bounded helper wait. Changes fence the next effect, including the write after exit. A changed snapshot invalidates the queued preview. |
| [Process pair](../mythic-cancellation/README.md) | Use `admit` at every `Tree::launch` callback including busy retries. Review the exact fixed scenario, image and independent teardown. Admission covers the pair together. Startup failure can leave the state at `Starting`. Call `observe` with the returned tree before control and after each attempt, including errors. |
| Stop and disposition | Use `control` with the bound launch inside each request, post-grace escalation and both removal callbacks. Check the exact workspace, retained revision, independent quiescence and disposition for removal. Pass the result only to that invocation. RUN-03 owns delivery, timing, replay and verification. |
| [Publication](../mythic-workspace/README.md) | Pass the reviewed base, candidate and target to `integrate`. Review the exact path, reconciliation additions, complete file sets and final commit. Return `Review::Replace` for a policy change during review. Staging may leave private objects. Only the final approved ref update publishes. A replay receipt describes history. |

`Status` reflects the last observation and current policy. Available actions
still require broker checks. If escalation is denied, keep custody, observe
passively and seek a separate host decision. Only RUN-03 verified exit
confirms the pair stopped. Lost custody requires independent investigation.
Never signal by PID, release capacity or delete files based on a timeout.
Preserve earlier writes. Compensation requires separate authority.

## Evidence and failure

Each event carries the current and attempted tickets, sequence and checkpoint.
Host checks record admission or denial. Subsequent observations record
actual process state, marker outcomes or publication receipts. Keep missing
outcomes unknown. For example, a marker launch under revision 7 can succeed
before revision 8 blocks commit. The history retains both observations.

[Marker projections](src/marker.rs) append representable decisions to
[SEC-03](../mythic-audit/README.md) and link the checkpoint and record to
the effective revision. The v0 policy version stays zero. A revocation has
no resolved revision and empty scope. Host-only events carry the last anchor,
including process control, Git checks, stale reviews and uncertain writes.
The anchor covers only SEC-03 frames. The external holder must protect the
host sequence and its association with those frames against loss or rollback.
The tests use in-memory holders. There is no restart or durable holder here.

The gate retains constant local state and caps each history at 65,536 events.
Exhaustion, revision overflow or audit or retention failure prevents further
privileged effects. A failed append may leave a frame. Preserve the restriction,
inspect the last independent anchor and reconcile actual files, refs and
processes. Do not retry effects from evidence. Passive observation and
independent fixture teardown remain necessary even with a failed journal.

## Verification

Run on macOS and Linux with Rust 1.100.1 and local Git. Follow the
[prerequisite checks](../../docs/alpha/features/SEC-05.md#verification-commands-and-procedures).
Use private disposable local directories, trusted Cargo outputs, functioning
orphan reaping (Docker with init), no competing waiter and the SEC-02
native controls. The fixtures feature builds the two existing reviewed
helper sources directly. No arbitrary commands, project execution, live
providers, unsupported process topologies, general sandbox or UI claims.

~~~sh
manifest=crates/mythic-revocation/Cargo.toml
cargo fmt --manifest-path "$manifest" --all --check
cargo clippy --manifest-path "$manifest" --locked --all-features --all-targets -- -D warnings
cargo build --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --all-features --test revocation
~~~

[Integration cases](tests/revocation.rs) on macOS 27.3.1 arm64 and Debian
12.15 arm64 (Linux 7.0.14-linuxkit, offline Docker with init) exercise
real helpers and local Git. The policy owner and retention faults are
synthetic. The spawn checks bracket the supported pair's admission.
There is no callback inside the helper for independent child admission.

| Criterion | Evidence |
| --- | --- |
| AC-01 | Withdrawal at the spawn barrier denies the pair. Withdrawal after marker launch leaves the graph empty. |
| AC-02 | Independent stop authority allows verified exit. Without escalation permission a live leaf remains visible. |
| AC-03 | A policy change at final publication preserves both target and retained candidate. |
| AC-04 | A second thread delivers withdrawal at the publication barrier. Later withdrawal preserves an already published receipt and marker bytes. |
| AC-05 | Acknowledged and disconnected parents leave independently observed live children. A competing wait fences control. |
| AC-06 | Both members of the selected pair disappear while the unrelated pair retains its own process group. |
| AC-07 | Verified export links successful launch and denied write to distinct host revisions. Lost checkpoint and failed revocation retention block progress. |
| AC-08 | Actor, operation, authority and launch substitution, stale changes, restored settings, overflow and instructions in AGENTS.md cannot reinstate approval. |

All registry checksums already appear in the accepted cancellation and
enforcement lockfiles. The optional fixtures reuse their native dependencies,
features and build scripts. Local Cargo Audit found no advisories in RustSec
snapshot `c5d0516f42507460e57f18636b3dccc07e4344cb`.

## Successors

CDX-02 and CLD-02 must independently prove their own process topology,
egress, command admission and termination behavior. REL-02 can reuse the
race ordering and evidence loss cases with its own durable holder. Each
requires separate review of remaining prerequisites.
