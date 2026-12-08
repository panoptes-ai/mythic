# SEC-01: Define authority policy and its local enforcement boundary

## Outcome

Every executable operation has an explicit effective authority policy and an honest enforcement classification.

## Context

Notification preferences are separate from permission; an adapter instruction alone is not a sandbox.

Epic: [SEC](../epics/SEC/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: every executable operation has an explicit effective authority policy and an honest enforcement classification.

## Scope

- Define filesystem, command, network, secret, and integration authority
- Specify trusted computing boundary and supported macOS/Linux enforcement mechanisms
- Expose effective policy and supported enforcement before task launch

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A task shows the policy derived from user/project/task settings before execution
- [ ] **AC-02:** Policies distinguish enforceable restrictions from advisory constraints

### Edge cases / unhappy paths

- [ ] **AC-03:** An unenforceable requested restriction blocks launch or requires explicit user policy change
- [ ] **AC-04:** Untrusted repository text cannot alter policy or grant capabilities

### Cross-cutting requirements

- [ ] **AC-05:** Policy precedence and supported enforcement are machine-readable and testable separately from notification preferences.
- [ ] **AC-06:** The threat model states which OS/provider actions Mythic can control and which remain outside its trust boundary.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-02.

**Outputs:** Every executable operation has an explicit effective authority policy and an honest enforcement classification.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** discovery

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-01.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Predecessor issue closure alone is insufficient. Replace each pending prerequisite with the accepted interface/schema/fixture at an immutable revision.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- FMT-02: pending accepted artifact, interface, and revision; issue closure is insufficient.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: SEC-02, SEC-03, CFG-02, SEC-04, SEC-06, RUN-06

## Verification

- Use a policy matrix to verify precedence, denial, and unsupported enforcement
- Review threat fixtures for symlinks, path traversal, child processes, and malicious instructions
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Claiming protection from a compromised OS owner or implementing remote multi-tenant isolation.

## Linked dependencies

- [FMT-02](FMT-02.md) — must satisfy its relevant contract before this feature is Ready.
