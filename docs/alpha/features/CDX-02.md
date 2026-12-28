# CDX-02: Implement the Codex local adapter and conformance evidence

## Outcome

Codex can execute a Mythic contract locally and return attributable changes and evidence.

## Context

Provider adapters should preserve common semantics while exposing provider-specific limitations.

Epic: [CDX](../epics/CDX/README.md). Release: [Alpha](../README.md).

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change. This feature contributes by delivering: codex can execute a Mythic contract locally and return attributable changes and evidence.

## Scope

- Implement launch, events, cancellation, authentication errors, and capability reporting
- Attach workspace changes and evidence to task IDs
- Document installation/version checks

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A real Codex task produces a candidate change and completion evidence through the common runtime
- [ ] **AC-02:** Cancellation and concurrent tasks follow RUN policies

### Edge cases / unhappy paths

- [ ] **AC-03:** Malformed events and provider exit do not fabricate completion
- [ ] **AC-04:** Unsupported resume or approval semantics are surfaced before relying on them
- [ ] **AC-05:** A requested context or revocation guarantee unsupported by this harness mode prevents silent launch in that mode

### Cross-cutting requirements

- [ ] **AC-06:** Normalized events preserve original provider attribution and contract identity while redacting sensitive payloads.
- [ ] **AC-07:** Codex permission and context behavior must satisfy the negotiated mode; unsupported guarantees cannot be hidden by a common interface.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of CDX-01, RUN-03, RUN-04, SEC-04, SEC-05, SEC-06, RUN-05, RUN-06.

**Outputs:** Codex can execute a Mythic contract locally and return attributable changes and evidence.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/CDX/README.md
- docs/alpha/features/CDX-02.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- Verify Codex session continuity, current authorization and supported resume modes before opening a factory scope.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- CDX-01 received [user acceptance](conductor://workspace?id=975ec4c5-6058-4c14-9c2b-e2ad64fd41b8&session=9466eeae-a5a9-4148-9ad9-bf309d555bb9) at `4eb71a20eddc3a36447186e1e9d41d5766941950`. Use the [capability map](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e850b5ef2e0324fa73bf1bc3ce070ea59e264543) and [redacted fixture](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ebf15fa950750020eb1b188f64ddc29f3c30865d). Codex CLI 0.177.3 returned `MYTHIC_OK` in one ephemeral JSONL turn using the operator's ChatGPT sign-in on macOS arm64. The disposable guest exception was for that run only. Reject `offline` before dispatch. Keep full isolation, outbound context visibility and remote cancellation unproven. FMT-02 is unchanged.
- RUN-03 received [user acceptance](conductor://workspace?id=e5e6f90a-e91e-42fd-bc06-e1660349882f&session=20f4a2f2-a6e0-40e3-9961-2b83a1dbf424) at `9f74fa9efd5c97396b48b9f978376ad94902806e` for the [trusted two-process fixture](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e13a283c73d8a2bb4db2954a571bd4ba0ff9707b) only. See the [host API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/286dc96f967eac6af8932358141342d15b16d64f) and [limits and recovery](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/db60abb4be61cd44fe33db7aa8948546410646ae). Bind `Tree::request` to the full job and fresh `Launch`. Record delivery and `Reply` separately. A disconnected Codex harness can leave a child running. Keep the stop unconfirmed until `Tree::observe` reports `verified`. Prove custody of the adapter's actual process tree and review data egress separately. Run `cargo test --manifest-path crates/mythic-cancellation/Cargo.toml --locked --test termination` for [12 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/93a9d5532c8874df534d6d84b709d2c8a5ee82c0) on macOS and Linux. The current test host serializes macOS fixture startup to prevent descriptor inheritance between concurrent tests.
- RUN-04 received [user acceptance](conductor://workspace?id=519a669c-9376-48ef-8a63-5f61ac16ac62&session=5ab36bde-a8b1-47d6-a0f1-b37a56d3cc86) for the [headless stream and evidence](https://api.github.com/repos/panoptes-ai/mythic/git/trees/89a69fa44b4cc3c9de0e4860793834658b7ec53f) at `89a69fa44b4cc3c9de0e4860793834658b7ec53f`. Use `Worker` in `crates/mythic-events/src/lib.rs`. Keep the Codex session and operation bound to the exact task. Inspect the retained cursor even on errors. A stop fences further admission. A terminal command can commit before a queued start fails. Never retry provider work from replay. Run `cargo test --manifest-path crates/mythic-events/Cargo.toml --locked --test stream`. The 17 regular cases use a fake adapter and in-memory checkpoint holders. The Linux disk-full test requires a separate 8 KiB tmpfs.
- SEC-04 received [user acceptance](conductor://workspace?id=7ab50f9a-fdfa-49c4-8e8e-ca6db59bd15c&session=7675d682-b9f7-4d7e-862e-f72ac273971c) at `4afe40a7b8f9a89cc61ea5c02ffb57e42e1edacc`. Use the [provider-owned broker](https://api.github.com/repos/panoptes-ai/mythic/git/trees/f89b3d5f8c892ac004dca72b295cfbdc95131f4c) in `crates/mythic-credentials/src/lib.rs`. Bind one adapter and purpose, then call `preview`, `start` and `finish` under current authority. `disconnect` removes only the local binding. `tests/lifecycle.rs` covers redaction and revocation with fake stores on macOS and Linux arm64. No live backend is certified. Bind the approved Codex account and login method. CDX-01 covers just one macOS turn. Block unverified isolation and keep ambiguous expiry unknown.
- SEC-05 received [user acceptance](conductor://workspace?id=67ad465f-e8e3-41bc-931f-13130d5221cd&session=feb1663e-2cfb-4342-8316-48afe2fa84b4) at `91c4f69dbf5238680c1f37423368611960a6f46e` for the [fixture library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/179a35c55bb5e098ce10b21fe1c10cf6fa387d1c). See the [host API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/d9a9b6bc8829a620527827e1586b7a1626f9f71c) and [limits and evidence](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/7769d9bde7c18a12324123efb7dcafc5d15e3933). Serialize `Gate::replace` with each effect. Recheck the exact ticket and launch after waits. Keep stop permission independent of work, removal and publication. Require verified termination. Retain each host event with its effective revision and checkpoint. Only the fixed marker, trusted process pair and disposable Git target were tested. Run `cargo test --manifest-path crates/mythic-revocation/Cargo.toml --locked --all-features --test revocation` for [18 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/15445acaa1c44ca5ae3ccb2f631a9f75a98e712c) on macOS and Linux arm64. Before Codex dispatch or resume, independently verify session custody, supported stop actions, egress and current authority. RUN-04 remains pending.
- SEC-06 received [user acceptance](conductor://workspace?id=8328ec7d-1ce5-40ce-a482-81e36865e6ad&session=6f4c323f-5a06-46d8-8efe-e6bb8b0893d4) at `d80a6f779c0bbe2cbaea569d25286fb7c3aab796` for simulation only. In [mythic-context](https://api.github.com/repos/panoptes-ai/mythic/git/trees/8ae9fcc2c881e71eca61b31d59456847592f80ec), `Selector::inspect` reports eligibility and the collection evidence or denial. `select` requires every source and ancestor to be shareable and allowlisted at its exact revision. Call `replace` on changes. `simulate` rechecks the binding and policy before one in-memory release. Keep `Inspection`, `Denial` and `Disclosure` free of payloads. Run `cargo test --manifest-path crates/mythic-context/Cargo.toml --locked --test egress`. Codex CLI 0.177.3 sign-in and ephemeral execution leave independent collection and outbound payload visibility unproven. Keep live modes blocked.
- RUN-05 received [user acceptance](conductor://workspace?id=44652ff6-b36e-4829-97d9-7291f5b2a254&session=343b4377-3c50-49a6-9627-0271c63ff90d) at `cb22f814373a10c04c3e7162c814ea229e79493c` for the [headless restart protocol](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ee739f088e81abff8fbdd41c27f2c7343bbb071a). Use the [reviewed correction](https://api.github.com/repos/panoptes-ai/mythic/git/trees/5a33892424d9631db12920ee23f763d55d291421) at `fec4ba65d9a83e0006aee4ad26b0eeb5a111037a`. [`recover`](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/ca6227f8f71f26b0f0fa97eab5679b1c0e339c76) rechecks journal and audit integrity after final peer confirmation. Run `cargo test --manifest-path crates/mythic-recovery/Cargo.toml --locked --test restart` for [37 test entries](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/1cc6163a2b60818c5af3b7f4d4696d9c49d058f9) on macOS and Linux. Bind `Host` to the authenticated Codex account, job and launch. Match both process incarnation and session at probe and confirmation. Return `Unsupported` for missing same-session support. Test stale identity and withdrawn permission without starting a replacement turn.
- RUN-06 received [user acceptance](conductor://workspace?id=82727131-3460-4778-b9df-408ef6dd3c3b&session=0d379dfc-4456-43c3-8b11-18ced6319bba) at `92935d5c50a336647b4cb4aa129bf1e5d3a31834` for the [headless scheduler](https://api.github.com/repos/panoptes-ai/mythic/git/trees/d124f6fc94bc5729d1bbd3f28588625553cc6203). See `crates/mythic-scheduler/src/lib.rs` and the [budget, metrics and soak evidence](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/4f5933b4e3942bf1f5d89f3f4b7cab1ce1bd36b1). Run `cargo test --manifest-path crates/mythic-scheduler/Cargo.toml --locked --test scheduling`. FIFO admission preserves budget provenance. Only confirmed termination frees a started slot. Mandatory OS limits are unsupported. Bind each Codex exchange to a `Ticket` and immutable envelopes. Recheck ownership and policy before effects. A queued withdrawal differs from running cancellation. Require separate Codex termination and latency evidence.

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: REL-01, REL-02, ACT-04

## Verification

- Pass shared adapter conformance tests and a real authenticated smoke run
- Inject disconnects, expiry, and malformed stream fixtures
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Codex-specific product knowledge storage or bypassing user authority.

## Linked dependencies

- [CDX-01](CDX-01.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-03](RUN-03.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-04](RUN-04.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-04](SEC-04.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-05](SEC-05.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-06](SEC-06.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-05](RUN-05.md) — must satisfy its relevant contract before this feature is Ready.
- [RUN-06](RUN-06.md) — must satisfy its relevant contract before this feature is Ready.
