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

- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- FMT-02 v0 accepted by the workspace user at `ad2821465d94cd31c8dca3b56280ba43f8b312d6` ([acceptance](conductor://workspace?id=a23428b7-5f34-4858-bf35-9425b4b7f58e&session=9a2aafe0-89d8-4139-b7ea-199308e76c54)). Consume the [request and offer schemas, semantics and decisions](https://api.github.com/repos/panoptes-ai/mythic/git/trees/5a240e5913c8bc65954e5299c78d915856d4fd52), [conformance traces](https://api.github.com/repos/panoptes-ai/mythic/git/trees/f9eba708bb690642b80ecd6f3748227485521883) and [Rust checker](https://api.github.com/repos/panoptes-ai/mythic/git/trees/fc185373914f5205ca7df1aeae437bb448fc8d54). Resolve the authority revision and recheck its scope at each effect.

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
