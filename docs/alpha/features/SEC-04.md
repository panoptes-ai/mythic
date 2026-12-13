# SEC-04: Isolate credential access and redact sensitive diagnostics

## Outcome

Provider-owned authentication and credential references are usable without copying secrets into shared state.

## Context

Credential lifecycle has a separate delivery boundary from process sandbox enforcement formerly combined in SEC-02.

Epic: [SEC](../epics/SEC/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. Provider-owned authentication and credential references are usable without copying secrets into shared state.

## Scope

- Use provider-owned login or OS-backed storage with opaque references
- Limit credential access to the intended adapter and redact diagnostic/export surfaces
- Specify expiry, revocation, deletion, and unavailable key-store behavior

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An adapter authenticates with its own authorized reference and another adapter cannot read its secret through Mythic
- [ ] **AC-02:** Logout/removal deletes Mythic-owned material and explains externally provider-owned state
- [ ] **AC-03:** Shared records contain only non-secret references and authentication status

### Edge cases / unhappy paths

- [ ] **AC-04:** Locked/unavailable key store and expired sessions fail recoverably without plaintext fallback
- [ ] **AC-05:** Seeded secrets in provider errors, environment output, or crash data are redacted before persistence/export

### Cross-cutting requirements

- [ ] **AC-06:** No undocumented token extraction or subscription bypass is permitted
- [ ] **AC-07:** Secret provenance and redaction policy are testable without placing real credentials into fixtures

## Delivery boundary

**Inputs:** Accepted, versioned outputs of SEC-01, DSK-01.

**Outputs:** Provider-owned authentication and credential references are usable without copying secrets into shared state.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-04.md
- CONTRIBUTING.md
- src/README.md
- docs/spec/mythic-authority/v0/README.md
- docs/spec/mythic-authority/v0/policy.json
- fixtures/mythic-authority/v0/cases.json
- docs/spec/mythic-execution/v0/README.md
- fixtures/mythic-execution/v0/traces.json
- crates/mythic-core/src/lib.rs
- .github/workflows/desktop.yml
- docs/research/providers/codex/README.md
- fixtures/providers/codex/compatibility.json

### Owned deliverables

- Own only `crates/mythic-credentials/`. Create a Rust 1.100.1 library with a local `[workspace]`, the root package and lint settings declared locally, a Cargo-generated lockfile, `/target/` in its own `.gitignore` and a README with AC evidence. Leave the application workspace and other crates unchanged.
- Expose a provider-neutral broker for opaque references, lifecycle status and sanitized diagnostics in `src/lib.rs`. Keep fake stores, two test adapters and synthetic canaries in `tests/`. Document ownership, removal and recovery for each supported mode.

### Startup steps

- Claim SEC-04 from current main containing this packet (planning baseline ebf562f6d0fdac66d0ca03a2b0211f1b025cae69). Record HEAD and compare the pinned inputs below before editing. The SEC-01 trees include the acceptance annotations. Treat the examples as data only.
- Bind each use to a trusted adapter identity, purpose, current authority and opaque reference. Recheck before use after any wait. Keep secret material inside its authorized backend. Reject unverified isolation and prevent plaintext fallback.
- Separate removal of Mythic-owned material from disconnecting provider-owned login. Reduce diagnostics to safe fields before logging, persistence or export. Cover provider errors, environment output and crash reports.

### Behavior examples

- The authorized test adapter can authenticate for the approved purpose. A second adapter, changed purpose or revoked reference cannot use it. The `secret-use` case yields `outside-grant` without contacting the store.
- A locked store or expired login returns a recoverable status. Removal invalidates the reference, deletes owned material and leaves external sign-in untouched. An old in-flight result cannot restore removed access.

### Verification commands and procedures

- From the repository root run `cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --` and expect 13 passing traces. These exercise only the simulated contract.
- Once the crate exists, run `cargo fmt --manifest-path crates/mythic-credentials/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-credentials/Cargo.toml --locked --all-features --all-targets -- -D warnings`, `cargo test --manifest-path crates/mythic-credentials/Cargo.toml --locked --all-features`. Expect exit 0 for each.
- On macOS and Linux run the new `tests/lifecycle.rs` with disposable fake stores and synthetic credentials. Exercise success, cross-adapter denial, expiry, unavailability, revocation during a wait, removal and recovery. Scan every persisted, exported and diagnostic surface for seeded markers. Require zero matches.
- Inspect the sanitized CDX-01 login observation and its limits. It establishes provider-owned login for that recorded profile only. Document separate evidence for actual supported backends. Missing platform evidence blocks acceptance. Never access a real account or store under this claim.

### Prerequisite artifacts

- SEC-01 v0 received [user acceptance](conductor://workspace?id=1a3f4eec-544e-4b8d-b6a5-7f86c757a40f&session=75ef229c-7e59-47c3-a940-6fd91068467f) at `66f93e53d9ba428ec6c6cdd971c312f0b4fa7017`. Use the [policy and decision table](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac24d8375613c1368113a26830fad6fe147a6402) and [denial fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/c106b67d437ac15f8d49003ab5e358060a8d4bf9). Native enforcement remains unproven on macOS and Linux. Bind each credential use to an adapter and purpose. Reproduce the `secret-use` denial without revealing secret bytes.
- DSK-01: The workspace user accepted the [desktop foundation](https://github.com/panoptes-ai/mythic/tree/2c982d1fb24cd19c525e8161d18a0365dde8a85d) at `2c982d1fb24cd19c525e8161d18a0365dde8a85d` on 2026-12-12. [Rust 1.100.1 and GPUI 0.3.0](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/Cargo.toml) were tested on macOS Metal and software-rendered Linux X11 and Wayland. Physical Linux GPU verification remains with REL-04. Use the [Linux startup checks](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/.github/workflows/desktop.yml) to reproduce launch with an empty home and verify the synthetic display marker stays out of diagnostics. This covers host messages only. Credential access and broader redaction still depend on SEC-01.

### Decision authority

Choose provider-owned authentication or an OS-backed design within SEC-01. Use synthetic tests. No token extraction, live provider access, real account changes, secret-bearing fixtures, provider adapter implementation or process confinement claims.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give CDX-02, CLD-02 and SEC-06 the accepted broker boundary, ownership and lifecycle rules, redaction tests, supported backend evidence and remaining isolation limits.

Direct successors: CDX-02, CLD-02, SEC-06

## Verification

- Run credential isolation/lifecycle tests using fake stores and test credentials on both platforms
- Scan every persisted/exported/logged surface with seeded canaries and inspect provider-owned login smoke evidence
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Process sandbox ownership, which belongs to SEC-02, or removing credentials owned by unrelated tools.

## Linked dependencies

- [SEC-01](SEC-01.md) — must satisfy its relevant contract before this feature is Ready.
- [DSK-01](DSK-01.md) — must satisfy its relevant contract before this feature is Ready.
