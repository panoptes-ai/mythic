# Local enforcement

[SEC-02](../../docs/alpha/features/SEC-02.md) · [#31](https://github.com/panoptes-ai/mythic/issues/31)
· Starting revision `3db9e78f0142a322fac13dcfd8a58fd899603110`

**General native dispatch remains unsupported.** The default library has no
runtime dependencies or process launcher. The opt-in `marker-test` feature
demonstrates one offline command and one brokered write on disposable data.
There is no provider, credential, runtime or UI integration.

## Host contract

[SEC-01 v0](../../docs/spec/mythic-authority/v0/README.md) governs the
[decision table](../../docs/spec/mythic-authority/v0/policy.json).
The trusted host validates and binds one [FMT-02 v0](../../docs/spec/mythic-execution/v0/README.md)
request and offer first. Preserve schema and version errors there. Pass only
the validated projection in `Exchange`. Resolve adoption, actor, delegation,
ownership and ceilings from authenticated local state. Advance `Policy.revision`
on every change, even a return to earlier settings. A checkout, adapter, tool
result or imported record cannot supply these values.

`preview` checks the full host plan in policy order with bounded, borrowed
capability lists and a six-bit permission set. It can allow only a simulated
graph observation. Native and advisory modes release nothing. A `Decision`
identifies the operation, policy revision, resolved authority if any, mechanism,
class, limitations, outcome and released scope. Use `Decision::POLICY_VERSION`
and `Decision::PLATFORM` with it. Map `MissingGuarantee(i)` to unsupported with
the requested name at index i. `InsufficientEnforcement` also means unsupported.
Every non-allowed result has empty scope. No result is a reusable permit.

## Disposable marker profile

1. On a trusted test host, explicitly provision `VerifiedHelper::verify` with the
   reviewed `mythic-marker` file, its trusted SHA-256 and an IPv4 loopback
   listener. **This executes a trusted bootstrap.** Only the test harness may
   select the binary and pin. The tests trust Cargo's build directory and hash
   its output before provisioning. Never take a pin from the same untrusted
   source as an image. The digest checks identity, it cannot establish trust.
2. Verification runs a separate self-test. A private installation holds the
   bounded image (64 MiB maximum) and a canary. The only argument is the bound
   listener port. The working directory is the installation. Environment is
   cleared, standard streams go to the null device and the bootstrap refuses
   unexpected descriptors. It sets CPU (2 seconds), file size (0), core (0)
   and descriptor (16) limits. There is no variable workload or output buffer.
3. The single-threaded helper installs deny-default Seatbelt on macOS or a
   [seccomp filter](https://docs.kernel.org/userspace-api/seccomp_filter.html)
   allowing only exit and exit_group on Linux. Only then does it attempt read
   and write opens on the canary, a loopback connection and a child command.
   Each must return permission denied. There are no secret, integration, IPC
   or provider clients. The trusted bootstrap launches no children before
   confinement. The host waits up to five seconds after spawn, kills on timeout
   and reaps before success. Unconfirmed cleanup returns unknown.
4. `MarkerTest::queue` binds an exchange, snapshot and optional verified profile
   to a fresh, empty synthetic graph. Without the profile, no launch is possible.
   The request and offer must be modify. The grant and each ceiling must include
   run-analyzer and replace-graph. The host derives these two needs internally.
   `launch` repeats the checks and runs the same denial probes. Only a successful
   exit enables `commit`. After the wait, supply current authority again.
   The broker writes one ASCII `1` at offset zero on the original file handle.
   The helper never receives that handle or its path.
5. Check and admission must be serialized by the trusted owner against policy
   changes. Run on a blocking worker. Use one job per operation revision.
   Replayed transitions, changed ownership, revoked grants and substituted
   objects cannot authorize a write. An uncertain write returns unknown.
   Durable deduplication across jobs or restarts belongs to the runtime.

The host exclusively owns the private directories in the system temporary
root. Directory and file handles pin identity. Checks reject symlinks, aliases,
changed image bytes and replacement before use. Only fixed names are used.
The executable is launched by name inside that trusted installation. This
requires exclusive host control through spawn. Do not use the profile where a
concurrent writer can mutate the installation or broker resources. Independent
same-user processes, a compromised host, arbitrary commands, third-party code,
live revocation inside the helper and general sandbox coverage are outside the
proof. A failed check never enables a weaker profile.

## Reproduction and evidence

From the repository root on Rust 1.100.1 run

```sh
cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --
cd crates/mythic-enforcement
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo build --locked --all-features
cargo test --locked
cargo test --locked --all-features
cargo test --locked --features marker-test --test native
cargo audit
```

The 13 execution traces exercise simulation. The authority test compares all
22 previews and both effect rechecks with the accepted JSON. Native tests
require real controls and an executable system temporary directory. A skipped
or unsupported profile cannot pass the positive case.

| Environment tested | Result and limits |
| --- | --- |
| macOS 27.2.1 arm64, build 26B131 | Local host with disposable directories. The Seatbelt test passed. The SDK marks sandbox_init deprecated. No shipping App Sandbox entitlement claim. |
| Debian 13.8 arm64, Linux 7.0.14-linuxkit | Disposable rust:1.100.1-slim container, network disabled with loopback available. The additional exit-only filter passed. No bare-metal or x86_64 claim. |

| Criterion | Evidence |
| --- | --- |
| AC-01 | [Native tests](tests/native.rs) observe an empty graph before commit and exactly one marker afterward. Project withdrawal prevents dispatch. |
| AC-02 | [Decision](src/lib.rs) reports mechanism, effective revision, class and limitations. Both profiles check the actual helper exit. |
| AC-03 | [Authority fixtures](tests/authority.rs) cover traversal, symlink and child-process. Native tests replace the file, parent and helper, add a hard link and substitute a symlink at the effect barrier. |
| AC-04 | Native without proof remains unproven. Missing control and wrong build tests block. Unknown guarantees cannot authorize dispatch. |
| AC-05 | The queued denial records operation revision 3, policy revision 8, outside-project and empty scope. Evidence carries no path, arguments, arbitrary text or OS error. |
| AC-06 | [Helper](src/bin/marker.rs) requires four OS denials. The host independently checks untouched canary bytes, no pending connection and the marker. The [deadline test](src/marker.rs) confirms no waitable child after forced termination. |

## Dependency review

`Cargo.lock` pins registry checksums. The optional native bindings are
[seatbelt-rs 0.1.0](https://github.com/shshemi/seatbelt-rs/tree/c79695a6bf5c9f6a39fe48a93fe6ab51e7be752f)
(MIT, constant deny-default policy),
[seccompiler 0.5.0](https://github.com/rust-vmm/seccompiler/tree/c3cf77d65815037931ae5bc2fca010713defdc8c)
(Apache-2.0 or BSD-3-Clause, no JSON compiler) and
[close_fds 0.3.2](https://github.com/cptpcrd/close_fds/tree/444a61682d98c0603c7570b652b9de4747629dd3)
(MIT, descriptor enumeration). Reviewed their initialization, filter and
descriptor APIs. None has a build script. Rustix process operations, libc
constants, SHA-256 and tempfile use versions already used by repository tools.
serde_json is test-only. Registry licenses offer MIT, Apache or BSD terms
with Unicode notices where applicable. Build scripts for platform detection,
generic-array, proc macros and serialization execute with developer privileges.
Inspect with `cargo metadata --locked --all-features --format-version 1` and
`cargo tree --locked --all-features -e features`. Cargo audit reported no known
advisories on 2026-12-13. This crate forbids unsafe code. Native bindings
remain part of the trusted base.

## Proposed successor handoff

Pending acceptance. RUN-01 can consume the decision boundary and failure
fixtures. General native execution stays blocked. SEC-03 and the Ready review
remain outstanding. SEC-05 can use the launch and post-wait checks as
revocation barriers. Live stop acknowledgement and in-flight reconciliation
remain open, along with SEC-03, RUN-03 and its Ready review.
