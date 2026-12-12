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

**Readiness:** ready · **Work type:** discovery

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/SEC/README.md
- docs/alpha/features/SEC-01.md
- CONTRIBUTING.md
- src/README.md
- docs/spec/mythic-execution/v0/README.md
- docs/spec/mythic-execution/v0/decisions.md
- docs/spec/mythic-execution/v0/schema/request.json
- docs/spec/mythic-execution/v0/schema/offer.json
- fixtures/mythic-execution/v0/traces.json

### Owned deliverables

- `docs/spec/mythic-authority/v0/README.md` for the proposed policy, trusted actors, platform limits and AC evidence. Put machine-readable precedence and enforcement classifications in `docs/spec/mythic-authority/v0/policy.json`.
- `fixtures/mythic-authority/v0/cases.json` for synthetic inputs and expected pre-launch decisions, including the resolved authority revision, effective restrictions, enforcement class and reason.

### Startup steps

- Claim SEC-01 from current main containing this packet (planning baseline fb8a473088530b6ea5c93a5337225a885c6ca8a7). Record HEAD and check the pinned FMT-02 inputs for drift. Only acceptance annotations changed in the v0 spec since review.
- Trace the request authority and effect through the offer and the fake host in `tools/execution-fixtures/src/main.rs`. Separate trusted settings from repository text. Cover filesystem, command, network, secret and integration operations.
- Propose how user, project and task settings combine. Show the effective decision before dispatch and recheck before each effect. For macOS and Linux, cite platform sources and name the enforcing component, provider limits and evidence gaps for each operation.

### Behavior examples

- With an adopted observation grant and matching supported offer, show the permitted scope. Changing only notification frequency must leave the decision identical.
- A request for modification under that grant, an unresolved revision or repository instructions claiming approval must never widen authority. A required restriction with only advisory support blocks launch until an explicit policy change.

### Verification commands and procedures

- Run `cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --` from the root. Expect exit 0 and 13 conformance cases. This checks the synthetic contract only.
- After authoring the policy and cases, parse each JSON file with `jq -e 'type == "object" or type == "array"' FILE` (exit 0). Independently derive each expected decision from the precedence table, then compare scope, reason and enforcement class on both platform profiles.
- Walk through `unresolved-authority`, `widened-offer` and `revoked` in the trace suite. Expect zero effects. Include inert cases for symlinks, traversal, child processes and misleading instructions. Treat unverified mechanisms as unproven and retain discrepancies.

### Prerequisite artifacts

- FMT-02 v0 accepted by the workspace user at `ad2821465d94cd31c8dca3b56280ba43f8b312d6` ([acceptance](conductor://workspace?id=a23428b7-5f34-4858-bf35-9425b4b7f58e&session=9a2aafe0-89d8-4139-b7ea-199308e76c54)). Consume the [request and offer schemas, semantics and decisions](https://api.github.com/repos/panoptes-ai/mythic/git/trees/5a240e5913c8bc65954e5299c78d915856d4fd52), [conformance traces](https://api.github.com/repos/panoptes-ai/mythic/git/trees/f9eba708bb690642b80ecd6f3748227485521883) and [Rust checker](https://api.github.com/repos/panoptes-ai/mythic/git/trees/fc185373914f5205ca7df1aeae437bb448fc8d54). Resolve the authority revision and recheck its scope at each effect.

### Decision authority

Choose the proposed representation and fixtures. No changes to FMT-02, runtime enforcement, desktop UI, provider access or real grants. Distinguish policy review from OS enforcement evidence.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give every direct successor the accepted policy revision, decision table, denial fixtures, platform assumptions and unresolved enforcement gaps.

Direct successors: SEC-02, SEC-03, CFG-02, SEC-04, SEC-06, RUN-06

## Verification

- Use a policy matrix to verify precedence, denial, and unsupported enforcement
- Review threat fixtures for symlinks, path traversal, child processes, and malicious instructions
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Claiming protection from a compromised OS owner or implementing remote multi-tenant isolation.

## Linked dependencies

- [FMT-02](FMT-02.md) — must satisfy its relevant contract before this feature is Ready.
