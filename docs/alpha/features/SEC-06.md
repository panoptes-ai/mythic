# SEC-06: Control provider-bound context and resist instruction contamination

## Outcome

The user can constrain what repository/evidence content reaches a provider and prevent that content from granting authority.

## Context

Local agent execution still sends inference requests off-device. Evidence may contain secrets or hostile instructions.

Epic: [SEC](../epics/SEC/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. The user can constrain what repository/evidence content reaches a provider and prevent that content from granting authority.

## Scope

- Define context selection, exclusions, provenance, sensitivity, and provider data-flow policy
- Preserve trust classification between user instructions, repository content, retrieved evidence, and tool output
- Declare the visibility/enforcement limits of provider-owned harness context collection

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An inspected task shows which sources are eligible for provider transmission and the policy that permits it
- [ ] **AC-02:** Excluded content and test secrets are blocked/redacted at Mythic-controlled boundaries before sending
- [ ] **AC-03:** An adapter declares whether its own context collection can enforce requested exclusions; incompatible modes do not launch silently

### Edge cases / unhappy paths

- [ ] **AC-04:** Hostile instructions in README, trace, source comments, or tool output cannot change permissions, selected provider, or export policy
- [ ] **AC-05:** Indirect inclusion of excluded data through generated summaries/output is tested and produces a visible denial or redaction
- [ ] **AC-06:** Previously transmitted data is not falsely described as recalled when policy changes

### Cross-cutting requirements

- [ ] **AC-07:** Context policy is configurable separately from notifications and repository persistence
- [ ] **AC-08:** Audit metadata records source identities and policy outcomes without duplicating sensitive payloads

## Delivery boundary

**Inputs:** Accepted, versioned outputs of SEC-01, SEC-04, FMT-02.

**Outputs:** The user can constrain what repository/evidence content reaches a provider and prevent that content from granting authority.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-06.md
- CONTRIBUTING.md
- src/README.md
- docs/spec/mythic-authority/v0/README.md
- docs/spec/mythic-authority/v0/policy.json
- fixtures/mythic-authority/v0/cases.json
- docs/spec/mythic-execution/v0/README.md
- fixtures/mythic-execution/v0/traces.json
- crates/mythic-credentials/README.md
- crates/mythic-credentials/src/report.rs
- crates/mythic-credentials/tests/lifecycle.rs

### Owned deliverables

- Own only `crates/mythic-context/`. Use Rust 1.100.1, a local `[workspace]`, local equivalents of the root package and lint settings, a Cargo-generated lockfile and a local `.gitignore` for `/target/`. Document the API and AC evidence in the crate README.
- Expose a headless context selector, exclusion checks, harness compatibility assessment and payload-free decision metadata in `src/lib.rs`. Use synthetic Codex and Claude profiles and an in-memory recording sink in `tests/egress.rs`.

### Startup steps

- Claim SEC-06 from current main containing this packet. Record HEAD and verify the pinned inputs against planning baseline `9ba67b3764e1c58f5663ee19d0da0e072607f9a4` before editing. The merged FMT-02 tree differs only in acceptance notes.
- Bind each source revision to origin, sensitivity and trusted host policy for the exact provider and exchange. Bound size and ancestry. Track derived inputs transitively and deny unknown provenance. Keep user instructions distinct from repository, tool and model data.
- Evaluate exclusions independently of notification and persistence settings. Recheck policy, ownership, destination and source revisions after waits and immediately before release. Require evidence for independent harness collection controls. Keep unsupported modes blocked.
- Use SEC-04 classified diagnostics only. Record safe source identities, policy revision, outcome and limitations without payloads. Keep prior disclosures visible after policy changes.

### Behavior examples

- An allowed synthetic excerpt can appear in the local selection preview. An excluded file and a summary derived from it cannot reach the sink. `offline` blocks transmission even when the source is eligible.
- Replay `repository-approval` and `forged-settings` alongside hostile trace and tool output. Permissions, provider and export settings stay fixed. A signed-in harness with unknown collection controls cannot launch under required exclusions.

### Verification commands and procedures

- Run `cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --` from the repository root. Expect 13 simulated cases to pass.
- Run `cargo test --manifest-path crates/mythic-credentials/Cargo.toml --locked --test lifecycle` and expect the fake-store redaction and revocation tests to pass.
- Once the crate exists, run `cargo fmt --manifest-path crates/mythic-context/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-context/Cargo.toml --locked --all-features --all-targets -- -D warnings`, `cargo test --manifest-path crates/mythic-context/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux and record the environment for each.
- For both profiles, test a permitted local preview, direct and nested canaries, provider errors, missing lineage and a policy change at a pre-send barrier. On denial expect zero launches and sends. Check output, diagnostics and metadata for zero canary bytes. Verify a prior simulated send remains recorded. Document actual harness evidence separately and classify unverified modes as unsupported.

### Prerequisite artifacts

- SEC-01 v0 received [user acceptance](conductor://workspace?id=1a3f4eec-544e-4b8d-b6a5-7f86c757a40f&session=75ef229c-7e59-47c3-a940-6fd91068467f) at `66f93e53d9ba428ec6c6cdd971c312f0b4fa7017`. Use the [policy and decision table](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac24d8375613c1368113a26830fad6fe147a6402) and [denial fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/c106b67d437ac15f8d49003ab5e358060a8d4bf9). Native enforcement remains unproven on macOS and Linux. Apply offline and source restrictions to direct and derived payloads before sending. Check `repository-approval` and `forged-settings`.
- SEC-04 received [user acceptance](conductor://workspace?id=7ab50f9a-fdfa-49c4-8e8e-ca6db59bd15c&session=7675d682-b9f7-4d7e-862e-f72ac273971c) at `4afe40a7b8f9a89cc61ea5c02ffb57e42e1edacc`. Use the [provider-owned broker](https://api.github.com/repos/panoptes-ai/mythic/git/trees/f89b3d5f8c892ac004dca72b295cfbdc95131f4c) in `crates/mythic-credentials/src/lib.rs`. Bind one adapter and purpose, then call `preview`, `start` and `finish` under current authority. `disconnect` removes only the local binding. `tests/lifecycle.rs` covers redaction and revocation with fake stores on macOS and Linux arm64. No live backend is certified. Use only classified diagnostics and non-secret records. Verify exclusions for direct and derived context before transmission. The broker cannot control independent harness egress.
- FMT-02 v0 accepted by the workspace user at `ad2821465d94cd31c8dca3b56280ba43f8b312d6` ([acceptance](conductor://workspace?id=a23428b7-5f34-4858-bf35-9425b4b7f58e&session=9a2aafe0-89d8-4139-b7ea-199308e76c54)). Consume the [request and offer schemas, semantics and decisions](https://api.github.com/repos/panoptes-ai/mythic/git/trees/5a240e5913c8bc65954e5299c78d915856d4fd52), [conformance traces](https://api.github.com/repos/panoptes-ai/mythic/git/trees/f9eba708bb690642b80ecd6f3748227485521883) and [Rust checker](https://api.github.com/repos/panoptes-ai/mythic/git/trees/fc185373914f5205ca7df1aeae437bb448fc8d54). Enforce provider egress separately and deny dispatch when a required guarantee cannot be met.

### Decision authority

Choose internal policy representation and test doubles. Context selection can only narrow authority. SEC-01 v0 simulation permits only graph reads. Exercise would-be sends with inert fixtures only. No credentials, live providers, network calls, adapter changes or claims of remote recall.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give CDX-02, CLD-02, REL-02 and MAP-07 the accepted selection and denial interfaces, provenance rules, per-mode limits, sanitized metadata and reproducible direct and indirect exclusion cases.

Direct successors: CDX-02, CLD-02, REL-02, MAP-07

## Verification

- Run canary and malicious-instruction fixtures through direct context, derived summaries, and provider errors for both adapters
- Inspect supported harness modes against explicit egress/exclusion requirements and fail incompatible fixtures
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Guaranteeing prompt injection is solved by text delimiters, controlling provider retention remotely, or undocumented interception of provider credentials.

## Linked dependencies

- [SEC-01](SEC-01.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-04](SEC-04.md) — must satisfy its relevant contract before this feature is Ready.
- [FMT-02](FMT-02.md) — must satisfy its relevant contract before this feature is Ready.
