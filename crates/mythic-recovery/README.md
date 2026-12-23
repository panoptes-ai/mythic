# Restart recovery

[RUN-05](../../docs/alpha/features/RUN-05.md) · [Issue #67](https://github.com/panoptes-ai/mythic/issues/67)
· Proposed headless library for one authenticated launch per journal.

A restart may return a borrowed channel to the **same live session**.
It cannot obtain a writer for an existing launch. No recovery path dispatches,
signals, publishes, advances an audit anchor, repairs a file or cleans up work.
[The API](src/lib.rs) is synchronous. Use a blocking worker.

## Recording protocol

The trusted host assigns a fresh launch ID, authenticates the complete
[RUN-02 job](../mythic-workspace/README.md) and retains the mapping from
operation revision to launch and private storage across restarts. Serialize
that mapping, policy, ownership and effect admission. Never replace a missing
or uncertain journal by allocating a new launch for the same effect.

1. Supply three distinct, already pinned private directories outside the
   checkout, owned by the effective user. Protect the holder independently
   against modification and rollback. Create a fresh [SEC-03 history](../mythic-audit/README.md),
   close it and pass its whole genesis to `Recorder::create` with the exact
   managed base. Wait for success before launch. Recheck custody and current
   authority after every wait and immediately before each effect.
2. `bind` records the supervisor's PID and per-incarnation birth ID and the
   authenticated provider and session IDs. Both attestations must name this
   launch. Use non-secret host IDs. No bearer tokens, arguments, paths,
   instructions or transcripts belong here.
3. Call `pending` before sending the one command that can cause the operation's
   effect. Only `confirm` for the same command can record its independently
   established outcome. `observe` checks actor, operation, intent and contract,
   appends one redacted observation and rechecks ownership after sync. It
   retains the entire next checkpoint before returning. An audit entry,
   including a provider success claim, never confirms an effect.
4. After quiescence and candidate retention, pass the exact `Inputs` to
   `retain`. In the last RUN-02 publish callback, persist `publishing` with
   the proposed result before authorizing the ref update. Record `published`
   only with the returned `Receipt`. Use `end` for a confirmed host disposition.
   Finished describes lifecycle. Read `effect` separately for success or failure.
5. Every transition consumes the recorder. Stop on any error. Preserve both
   workspaces, managed history, recovery files and audit bytes for inspection.
   Never retry an effect based on a missing acknowledgement.

## Boot and failure handling

Call `recover` with the host's expected launch. Keep the managed repository
stable during inspection. Supply [Target](src/publication.rs) from a fresh
read of the correct repository, including the designated retained task ref,
candidate metadata and single parent, main and a contiguous first-parent
walk through the original base. Independently verify retained objects and
trees. Decode the actual integration's job, inputs and ordered parents, even
for an uncertain ref update. Never use journal fields as Git arguments.
The comparison accepts a later main tip when the result remains in its history.

Implement `Host` from authoritative local state. `current` must check this
actor's current permission and exclusive ownership of this exact launch.
Advance the epoch on every change. Only offer `SameSession` when authorized
and freshly negotiated. Probe independently of the journal. Authenticate
the process across PID reuse and reboot and the provider session across
account and connection changes. Pin the peer through final confirmation.
Serialize policy changes through handoff and recheck again before subsequent
use. A channel is a live observation, never a new permission grant.

| Observation | Response |
| --- | --- |
| Live | Use the borrowed channel while holding the recovery locks. Release on loss of custody. |
| Unsupported or unknown capability | Report the distinction. No fallback launch. |
| Finished or interrupted | Inspect the recorded command, outcome and exact revisions. A matching observed exit or quiescent retained candidate without a terminal verdict indicates interruption. A failed probe alone proves neither. |
| Pending command, missing identity or conflicting evidence | Keep the structured gap and unknown outcome. Record the report separately under host custody. |
| Proposed publication | Reachable matching history without a receipt is `Observed`. A loose object or conflicting evidence is `Unknown`. Neither completes the task. |
| Audit mismatch, truncation or extra bytes | Inspect `verification` and the last retained checkpoint. Preserve even a torn suffix. A complete uncovered frame blocks continuation. |
| Busy, denied, stale, corrupt, missing or unsafe store | No attachment. Only retry a contended open after refreshing custody and evidence. Investigate other failures against independent backups. |

## Storage and limits

[Journal v1](src/journal.rs) uses fixed names, exclusive creation, mode 0600,
descriptor-relative opens and nonblocking exclusive locks. It checks ownership,
permissions, link count, type and file identity. Each newline-terminated event
is synced in `restart` before its SHA-256 digest is synced in `pins`. The
chain starts with a version tag and all three device/inode pairs. Each step
covers the prior digest and exact frame. The holder authenticates the journal
that retains the audit checkpoints independently of `history`. A missing pin,
stale prefix, reordered event or incomplete write fails closed. Never rebuild
pins from suspect bytes. Boot verifies the locked audit history against the
latest retained checkpoint and preserves all uncovered bytes.

- Up to 256 events at 2 KiB each and 8 KiB of pins. Budget room for terminal
  events. A full journal refuses new audit writes. Prefix checks are bounded
  linear scans. Supply at most 4,096 first-parent IDs.
- Trust the local filesystem, stable mounts, private ancestors and ACLs,
  cooperating owners and the independent holder. A digest provides no defense
  against rewriting the holder or rolling back every copy together. File
  replacement or device renumbering can invalidate even a legitimate restore.
  No hostile same-user isolation, power-loss guarantee or automatic salvage.
- No production provider, native process discovery, cancellation, general
  execution, portable format, predecessor change or desktop integration.
  The synthetic provider uses a private Unix socket, test supervisor PID and
  fixed synthetic birth and session tags. PID reuse is injected deterministically.
  Test-only Rust helpers and local Git run with cleared environments, bounded
  waits and discarded or capped output. The harness kills and reaps its children.

## Local verification

Started at `d12799a5153a4baf74619399e02ce6644007e926`. Drift since planning
`b35e14dfebc7ccb09a68eaf29688b8a50481437d` affected readiness, policy and
factory checks. Both accepted input trees matched.

| Input or candidate | Exact Git tree |
| --- | --- |
| RUN-02 at `5fa18694fa7473d1e6e09fcadf5a44e64f16ffdb` | `0cc2e9a61a40546f69245337814e61fb37163f40` |
| SEC-03 at `c907b0342bf339be795a84b562c1ddc4b07f1041` | `87cbc334d6ee5f73d9ae72a7e03067d6abf30af0` |
| Recovery source | `4d2d4b559f6bb64da7c837729211d50b8fe96002` |
| [Restart tests](tests/restart.rs) | `4f765ef67aa907e3654ff16dfa690dddb322a592` |
| [Synthetic host](fixtures/host.rs) | `a90e6f6fdc352714b70d0ad478b1c7470a2eef06` |

Rust 1.100.1 on macOS 27.3.1 (26C91, arm64, Apple Git 2.54.0)
and Debian 12.15 (aarch64, Linux 7.0.14-linuxkit, Git 2.39.5, Docker
with networking disabled and a private build target). All Cargo commands below
exited 0 on both platforms. RUN-02 passed 2 unit and 24 isolation cases.
SEC-03 passed 15 history cases. Recovery passed 37 test entries including
the subprocess entry point in both runs. No bare-metal Linux or x86 claim.

```sh
git rev-parse HEAD:crates/mythic-workspace HEAD:crates/mythic-audit
cargo test --manifest-path crates/mythic-workspace/Cargo.toml --locked --all-features
cargo test --manifest-path crates/mythic-audit/Cargo.toml --locked --test history
manifest=crates/mythic-recovery/Cargo.toml
cargo fmt --manifest-path "$manifest" --all --check
cargo clippy --manifest-path "$manifest" --locked --all-features --all-targets -- -D warnings
cargo build --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --all-features
cargo test --manifest-path "$manifest" --locked --test restart
```

Early concurrent Linux runs saw transient lock contention on immediate reopen.
A serial run passed. Fixture opens now wait up to two seconds on busy locks
only. The contention assertions still require immediate production refusal.
Ten Linux runs at 24 test threads then passed. The lockfile reuses RUN-02
registry versions and checksums with no additional
registry packages or build scripts. Local `cargo audit --no-fetch` reported
no vulnerabilities at RustSec `c5d0516f42507460e57f18636b3dccc07e4344cb`.

| Criterion | Observed evidence |
| --- | --- |
| AC-01 | A fresh host connected once to the surviving child. A different launch, binding, provider, session or final peer prevented attachment. |
| AC-02 | Unsupported and unknown negotiation skipped probing. Late capability loss withheld the channel. |
| AC-03 | Interrupted candidate and finished receipt retained exact identities across reopening and later main movement. Wrong parents, operation and ref failed. A loose object and a reachable result without receipt remained distinct. |
| AC-04 | Same PID with different birth, different PID and wrong launch failed. No production signalling path exists. |
| AC-05 | Corruption, replay, truncation, torn pins, unsafe links, swapped files and changed audit bytes stopped recovery. An audit append or same-length journal edit during final confirmation prevented attachment. Full capacity preserved the verified prefix. |
| AC-06 | Host interruptions before dispatch left zero effects. After dispatch two fresh boots saw one effect and unknown outcome across audit retention. Provider-first interruptions preserved the same count. |
| AC-07 | Denial, epoch change, withdrawal during probe, contested locks and injected command bytes produced no attachment or replay. |
| AC-08 | Other task edits, dirty Git worktree and index, managed refs and another publisher's lock survived inspection byte-for-byte. |

## Proposed downstream guidance

Pending user acceptance of this revision and separate readiness reviews.
Use the restart command above for each successor. Keep them blocked.

- **CDX-02** should exercise the same-session, stale identity, capability loss
  and denial cases against authenticated Codex evidence. RUN-03, RUN-04,
  SEC-05 and live enforcement evidence remain open.
- **CLD-02** needs independent Claude-specific process, session, login and
  negotiation proof with the same negative cases. CLD-01, RUN-03, RUN-04
  and SEC-05 remain open.
- **REL-02** can reuse the host and provider barriers, corruption fixtures,
  ref comparisons and independent effect counts. Test whole-holder rollback
  and product recovery separately. CFG-01 through CFG-03, both adapters,
  SEC-05 and ACT-05 remain open.
