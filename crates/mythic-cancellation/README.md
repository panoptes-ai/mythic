# Stopping a local task

[RUN-03](../../docs/alpha/features/RUN-03.md) · [Issue #35](https://github.com/panoptes-ai/mythic/issues/35)
· Proposed on `d12799a5153a4baf74619399e02ce6644007e926`

Only `Evidence::verified` confirms that the entire fixture stopped. An
acknowledgment, signal delivery, parent exit, disconnect or elapsed deadline
on its own leaves the outcome unknown. Stopping preserves earlier effects.
The [library](src/lib.rs) controls one fixed pair of trusted test processes
per launch. It makes no change to RUN-01, RUN-02, policy or wire formats.

## Host contract

Use a blocking worker with one serialized owner. The trusted host
authenticates the actor, supplies the complete [RUN-02 Job](../mythic-workspace/src/lib.rs)
and controls the managed project, approved image, policy and process waits.
Keep a live registry of launches. Check current authority and exclusive
ownership at each callback, including after waits, and serialize changes
through the effect. Return no grant on uncertainty. Never resolve a grant
from the repository, process output, a previous decision or stored identity.

1. Use `Tree::launch` only for an allocated job. Approve the exact fixed
   two-process scenario, including its independent teardown. Save the new
   `Launch` from admission. Its job includes task, actor, intent, contract
   and operation revision. A fresh 128-bit OS nonce distinguishes repeated
   launches. Admission is provisional. Linux verification exposed a transient
   busy executable during parallel startup. Only pre-exec `ETXTBSY` permits
   retries after 5, 10, 20 and 40 ms, with fresh admission for the same
   launch each time. Never repeat a successful or uncertain spawn.
   Successful return requires the leaf readiness message and OS
   checks of both session and group memberships.
2. Call `request` with that launch. The host supplies the independently
   authorized current launch at the request barrier. Delivery uses a private
   pipe once. A replay does not reset the deadline, escalate or remove files.
   Inspect `evidence` for delivery and `observe` for new facts without sending
   anything. A reply means the parent forwarded the request.
3. `finish` waits up to the remainder of a 250 ms grace period. A surviving
   tree needs fresh authorization to escalate. The owner rechecks custody
   after this callback, then attempts at most one group SIGKILL. Allow up to
   two seconds for confirmation, polling every 5 ms. The bounds exclude host
   callbacks and OS stalls. Preserve the actual parent exit status and signal
   result separately. Never infer the leaf's exit code or attribute an exit
   to a signal from disappearance alone.
4. Keep unverified work in custody. On denial or a stale grant, inspect the
   earlier effects and observe passively. Resume `finish` only under a fresh
   decision. A failed signal or timeout does not permit another signal.
   Lost wait ownership fences further control. Investigate independently
   without signaling by PID, reattaching, freeing capacity or deleting files.
5. `remove` is a separate, explicit disposition against the reviewed retained
   commit. Confirm all launches and writers are quiescent and the original
   project is still exclusively owned. Check the exact launch, path, retained
   revision, recoverability and authority on **both** RUN-02 `Effect::Remove`
   calls. Keep those conditions stable through removal. A successful replay
   returns the historical result. A different retained revision conflicts.
   On interruption inspect `Removal::Interrupted`, `remaining` and the owner's
   full `Project::remaining()`. A path is a recovery hint. Preserve changed
   or unfamiliar entries, compare retained history and follow
   [RUN-02 recovery](../mythic-workspace/README.md#publication-and-recovery)
   before considering a new disposition. Never recursively retry.

## Native proof and limits

The [helper](tests/support/tree.rs) becomes a private session leader before
creating its only leaf. Neither process changes groups again or runs project
code. The [supervisor](src/native.rs) keeps the original child waitable via
`waitid(WEXITED | WNOHANG | WNOWAIT)`. Even if the leader exits first, its
unreaped PID pins the group identifier. Only this private group can receive
a signal. Reaping permanently disarms escalation. The leaf PID is used only
for observation. Verification requires all of the following.

- Both holders of the private lifetime socket have closed their endpoints.
- The owner has reaped the leader and captured its status.
- The leaf lookup returns `ESRCH`. A lingering zombie or recycled number
  may delay verification. No lookup failure of another kind proves exit.

Require normal waitable children, default SIGCHLD handling, **no competing
reaper** and a functioning system orphan reaper (use Docker `--init`).
The cooperative parent reaps its leaf. After parent-first or forced exit,
the system adopts and reaps the orphan. The host cannot wait for that
grandchild directly. Unexpected `ECHILD` fails closed. Arbitrary descendants,
session escape, hostile same-user races, auto-reaping, subreaper hosts and
restart are outside this proof. No general native dispatch is authorized.

- Provision only the reviewed Cargo helper and a trusted SHA-256. Tests trust
  Cargo's build directory and hash its artifact. A digest from an untrusted
  image supplier establishes no trust. The host must exclusively control the
  private installation through both execs. Use stable local temporary storage.
  The image is capped at 64 MiB, copied into a fresh mode 0700 directory,
  verified and installed mode 0500. The helper receives a fixed mode, a
  cleared environment and private standard streams. No workspace path, Git
  metadata, credentials, provider or user content reaches it.
- Require close-on-exec descriptors. Helpers reject extra inherited fds and
  cap descriptors at 32, CPU at two seconds, core and file output at zero.
  The protocol has a four-byte readiness ID, one request byte, one forwarded
  byte and at most one acknowledgment byte. Startup allows two seconds to
  receive readiness. Each helper poll lasts at most 12 seconds, including
  one additional poll for the stalled parent. Parent reap polling allows
  another two seconds. These are fixture limits, not sandbox guarantees.
- Dropping the session closes the control pipes and shuts down the lifetime
  socket independently of cancellation. A bounded reap attempt follows
  while custody remains. Helper timeouts also bound abandoned runs. Neither
  drop nor failed startup provides a termination receipt. Evidence is local
  to this owner and has no durability or restart authority.

## Verification

The planning delta since `b35e14dfebc7ccb09a68eaf29688b8a50481437d`
updated readiness, factory scopes and checks without changing the accepted
RUN-02 tree from `5fa18694fa7473d1e6e09fcadf5a44e64f16ffdb`.
Require tree `0cc2e9a61a40546f69245337814e61fb37163f40`. Run from the
repository root with Rust 1.100.1 and local Git.

~~~sh
git rev-parse HEAD:crates/mythic-workspace
cargo test --manifest-path crates/mythic-workspace/Cargo.toml --locked --all-features
manifest=crates/mythic-cancellation/Cargo.toml
cargo fmt --manifest-path "$manifest" --all --check
cargo clippy --manifest-path "$manifest" --locked --all-features --all-targets -- -D warnings
cargo build --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --test termination
~~~

All commands passed on macOS 27.3.1 arm64 (26C91, Apple Git 2.54.0)
and Debian 12.15 arm64 (Linux 7.0.14-linuxkit, Git 2.39.5, Docker with
init, networking disabled and private build output). RUN-02 passed 2 unit
and 24 integration cases. RUN-03 includes two unit tests for pre-exec
revocation and permission failure. Both RUN-03 invocations exercise the 12
[termination cases](tests/termination.rs). No x86 or bare-metal Linux claim.

| Criterion | Observed evidence |
| --- | --- |
| AC-01 | Independent OS probes find both pairs ready, the selected leader reaped, its leaf absent and both unrelated processes still in their original session. |
| AC-02 | Early and late duplicate requests bypass delivery. Replayed finish and removal preserve the receipt and the two approval calls. A conflicting disposition fails. |
| AC-03 | Acknowledged leader exit leaves a live leaf before group escalation. A stalled leader instead yields SIGKILL status. Both tests require independent absence. |
| AC-04 | Simulated reuse replaces a host PID mapping with another real launch of the same job. Both remain alive. Separately a real competing wait at the signal barrier yields lost custody and no escalation. No forced OS PID recycling. |
| AC-05 | A disconnected parent exits without replying. Expired grace and denied escalation leave a live leaf and block removal. Fresh authority permits escalation and verified exit without inventing an acknowledgment. |
| AC-06 | Wrong image, denied admission, changed binding, operation revision, withdrawn authority and a newer launch fence effects. A prior edit survives cancellation. |
| AC-07 | Withdrawing the second removal approval preserves the candidate. A fault injected at final review removes one synthetic file and edits the [note](fixtures/note.txt). RUN-02 refuses stale removal, reports the remaining workspace and preserves the edit. Its prerequisite unit test separately interrupts actual entry deletion. |

The lockfile reuses RUN-02 registry versions and checksums plus
[close_fds 0.3.2](https://github.com/cptpcrd/close_fds) from the accepted
enforcement lockfile (MIT, descriptor enumeration, no build script).
Rustix adds event polling. No new registry source or executable build script
relative to those inputs. Local Cargo Audit found no advisories in RustSec
snapshot `c5d0516f42507460e57f18636b3dccc07e4344cb`.

## Proposed successor guidance

Pending user acceptance. Pin the accepted crate revision and run the
termination command above for each successor. All require separate Ready
review. Keep the following blockers and scope limits.

| Successor | Use and remaining work |
| --- | --- |
| CDX-02 | Use request, reply and verified exit separately. Prove Codex custody, disconnect, egress and termination independently. RUN-04, RUN-05 and SEC-05 remain open. |
| CLD-02 | Establish Claude-specific process topology, credentials, egress and disconnect proof. CLD-01, RUN-04, RUN-05 and SEC-05 remain open. |
| ACT-03 | Require verified stop, reviewed disposition and both removal checks. Preserve partial work. ACT-01 and MAP-03 remain open. |
| CFG-02 | Treat grace, confirmation and helper lifetime as fixture bounds. Settings cannot grant escalation. DSK-03 and configuration review remain open. |
| ACT-05 | Stop preserves past effects. Compensation needs another operation and grant. ACT-04 and recovery review remain open. |
| ACT-06 | Keep stopping, partial removal and remaining custody distinct. UX-03, DSK-03 and MAP-03 remain open. |
| SEC-05 | Recheck ownership and current authority at request, escalation and both removal barriers. In-flight revocation, reconciliation and general native guarantees still need review. |
