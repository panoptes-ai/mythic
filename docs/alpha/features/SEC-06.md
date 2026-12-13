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

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-06.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- SEC-01 v0 received [user acceptance](conductor://workspace?id=1a3f4eec-544e-4b8d-b6a5-7f86c757a40f&session=75ef229c-7e59-47c3-a940-6fd91068467f) at `66f93e53d9ba428ec6c6cdd971c312f0b4fa7017`. Use the [policy and decision table](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac24d8375613c1368113a26830fad6fe147a6402) and [denial fixtures](https://api.github.com/repos/panoptes-ai/mythic/git/trees/c106b67d437ac15f8d49003ab5e358060a8d4bf9). Native enforcement remains unproven on macOS and Linux. Apply offline and source restrictions to direct and derived payloads before sending. Check `repository-approval` and `forged-settings`.
- SEC-04 received [user acceptance](conductor://workspace?id=7ab50f9a-fdfa-49c4-8e8e-ca6db59bd15c&session=7675d682-b9f7-4d7e-862e-f72ac273971c) at `4afe40a7b8f9a89cc61ea5c02ffb57e42e1edacc`. Use the [provider-owned broker](https://api.github.com/repos/panoptes-ai/mythic/git/trees/f89b3d5f8c892ac004dca72b295cfbdc95131f4c) in `crates/mythic-credentials/src/lib.rs`. Bind one adapter and purpose, then call `preview`, `start` and `finish` under current authority. `disconnect` removes only the local binding. `tests/lifecycle.rs` covers redaction and revocation with fake stores on macOS and Linux arm64. No live backend is certified. Use only classified diagnostics and non-secret records. Verify exclusions for direct and derived context before transmission. The broker cannot control independent harness egress. A reviewed scope and verification plan are still required.
- FMT-02 v0 accepted by the workspace user at `ad2821465d94cd31c8dca3b56280ba43f8b312d6` ([acceptance](conductor://workspace?id=a23428b7-5f34-4858-bf35-9425b4b7f58e&session=9a2aafe0-89d8-4139-b7ea-199308e76c54)). Consume the [request and offer schemas, semantics and decisions](https://api.github.com/repos/panoptes-ai/mythic/git/trees/5a240e5913c8bc65954e5299c78d915856d4fd52), [conformance traces](https://api.github.com/repos/panoptes-ai/mythic/git/trees/f9eba708bb690642b80ecd6f3748227485521883) and [Rust checker](https://api.github.com/repos/panoptes-ai/mythic/git/trees/fc185373914f5205ca7df1aeae437bb448fc8d54). Enforce provider egress separately and deny dispatch when a required guarantee cannot be met.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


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
