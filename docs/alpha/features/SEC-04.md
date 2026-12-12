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

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-04.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- SEC-01: pending accepted artifact, interface, and revision; issue closure is insufficient.
- DSK-01: The workspace user accepted the [desktop foundation](https://github.com/panoptes-ai/mythic/tree/2c982d1fb24cd19c525e8161d18a0365dde8a85d) at `2c982d1fb24cd19c525e8161d18a0365dde8a85d` on 2026-12-12. [Rust 1.100.1 and GPUI 0.3.0](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/Cargo.toml) were tested on macOS Metal and software-rendered Linux X11 and Wayland. Physical Linux GPU verification remains with REL-04. Use the [Linux startup checks](https://github.com/panoptes-ai/mythic/blob/2c982d1fb24cd19c525e8161d18a0365dde8a85d/.github/workflows/desktop.yml) to reproduce launch with an empty home and verify the synthetic display marker stays out of diagnostics. This covers host messages only. Credential access and broader redaction still depend on SEC-01.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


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
