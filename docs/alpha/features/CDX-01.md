# CDX-01: Validate supported Codex authentication and capability mapping

## Outcome

The Codex adapter has an implementable, documented access path and truthful capability profile.

## Context

Bring-your-own subscription requires supported harness access, not assumptions about account tokens.

Epic: [CDX](../epics/CDX/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change. This feature contributes by delivering: the Codex adapter has an implementable, documented access path and truthful capability profile.

## Scope

- Inspect official Codex integration/auth interfaces and versions
- Define event, tool, cancellation, resume, permission, and evidence mapping
- Record a redacted compatibility fixture and constraints

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A user-owned Codex login can start a documented local integration test
- [ ] **AC-02:** Each required contract capability has a supported mapping or explicit gap

### Edge cases / unhappy paths

- [ ] **AC-03:** Expired login and unsupported harness versions are distinguishable
- [ ] **AC-04:** No workflow extracts private provider credentials to bypass supported access

### Cross-cutting requirements

- [ ] **AC-05:** Compatibility evidence names the exact harness version and supported authentication mode, with no real token in fixtures.
- [ ] **AC-06:** Document unsupported capabilities before adapter implementation, including revocation and context visibility limits.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-02.

**Outputs:** The Codex adapter has an implementable, documented access path and truthful capability profile.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** discovery

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/CDX/README.md
- docs/alpha/features/CDX-01.md
- CONTRIBUTING.md
- src/README.md
- docs/spec/mythic-execution/v0/README.md
- docs/spec/mythic-execution/v0/decisions.md
- docs/spec/mythic-execution/v0/schema/request.json
- docs/spec/mythic-execution/v0/schema/offer.json
- fixtures/mythic-execution/v0/traces.json

### Owned deliverables

- `docs/research/providers/codex/README.md` for the exact Codex version, supported access path, dated official references, reproduction steps, capability table and AC evidence.
- `fixtures/providers/codex/compatibility.json` for a redacted synthetic exchange and outcomes. Label each observation as measured, documented, simulated or unknown.

### Startup steps

- Claim CDX-01 from current main containing this packet (planning baseline fb8a473088530b6ea5c93a5337225a885c6ca8a7). Record HEAD and check the pinned FMT-02 inputs for drift. Only acceptance annotations changed in the v0 spec since review.
- Check the exact Codex version and supported modes against the official [authentication](https://developers.openai.com/codex/auth/) and [non-interactive use](https://developers.openai.com/codex/noninteractive/) guides. Distinguish supported login modes from plan assumptions.
- Map requests, offers, event correlation, tools, permissions, cancellation, resume, evidence, revocation and context visibility to exact guarantees or gaps. Use the trace cases as comparisons. Omit every unproven guarantee from the offer.

### Behavior examples

- A matching observe exchange with the requested evidence revision can complete once. Require independent confirmation of termination before reporting cancellation.
- A request requiring `offline` against an offer without it yields `unsupported` with detail `offline` and zero effects. Never send that request to a provider.
- An expired login on a supported version requires supported sign-in. An incompatible version requires a compatibility decision. Keep ambiguous failures unknown. Disconnect or stale evidence cannot prove completion.

### Verification commands and procedures

- Run `cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --` from the root. Expect exit 0 and 13 conformance cases. This checks the synthetic contract only.
- Before starting Codex, require a disposable isolated guest with a fresh home, empty work directory and clean configuration. No shared mounts, host services, inherited environment, credentials or project context. Disable hooks, MCP, plugins, memory and automatic instruction loading. The host must prevent the model from invoking tools, reading files or executing commands. Stop if the chosen mode cannot meet these conditions.
- With external network blocked and no login, verify that the same guest policy denies access to a synthetic marker outside its workspace. Route a dry run to a local test sink. Verify the approved synthetic prompt arrives without the marker or derived content. Record only the checks and results. Missing isolation evidence blocks the live step.
- For AC-01 obtain explicit approval for destination, payload and cost. Allow only the approved provider endpoints. Have the operator use supported Codex sign-in inside the guest, with credentials inaccessible to the model and tools. Recheck isolation, effective settings and authorization immediately before dispatch.
- Use the documented non-interactive interface once with only the synthetic task “Reply with exactly MYTHIC_OK”. Bound runtime and output, confirm termination and discard the guest. Require success, exact final text MYTHIC_OK, zero tool actions and no workspace changes. Record the sanitized procedure and outcome. Keep completion blocked without real evidence.
- Compare simulated access and version failures with the documented recovery paths. Inspect the fixture and tracked diff for private content. Retain only allowlisted synthetic fields and sanitized outcomes, never raw logs, account identifiers or secrets.

### Prerequisite artifacts

- FMT-02 v0 accepted by the workspace user at `ad2821465d94cd31c8dca3b56280ba43f8b312d6` ([acceptance](conductor://workspace?id=a23428b7-5f34-4858-bf35-9425b4b7f58e&session=9a2aafe0-89d8-4139-b7ea-199308e76c54)). Consume the [request and offer schemas, semantics and decisions](https://api.github.com/repos/panoptes-ai/mythic/git/trees/5a240e5913c8bc65954e5299c78d915856d4fd52), [conformance traces](https://api.github.com/repos/panoptes-ai/mythic/git/trees/f9eba708bb690642b80ecd6f3748227485521883) and [Rust checker](https://api.github.com/repos/panoptes-ai/mythic/git/trees/fc185373914f5205ca7df1aeae437bb448fc8d54). Map Codex capabilities to explicit offer guarantees and document unsupported guarantees.

### Decision authority

Choose a documented Codex integration to evaluate. Pickup grants no provider access. No credential extraction, account changes, adapter implementation, contract changes or claims beyond the tested version and mode.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Give CDX-02 the accepted capability table and redacted fixture revision, exact harness and access prerequisites, observed limits and remaining blockers.

Direct successors: CDX-02

## Verification

- Run a minimal real task through the documented integration
- Review fixtures and logs for credentials and undocumented dependencies
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Promising all Codex versions or implementing the full adapter.

## Linked dependencies

- [FMT-02](FMT-02.md) — must satisfy its relevant contract before this feature is Ready.
