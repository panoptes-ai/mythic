# MAP-07: Derive semantic relationships from source evidence

## Outcome

An analysis pipeline proposes typed architecture relationships with exact source anchors and honest coverage.

## Context

Analysis is a separate delivery from the relationship schema and user correction experience; keeping these independent prevents three incompatible architectures.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools.

## Scope

- Consume MAP-05 relationship/derivation contracts
- Implement a language-independent baseline plus replaceable analysis providers
- Produce attributed candidate relationships and a coverage report

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** Annotated fixtures distinguish ownership, flow, and authority using the accepted relationship contract
- [ ] **AC-02:** Each candidate includes source revision, derivation method, supporting anchors, and explicit inference category
- [ ] **AC-03:** An unfamiliar stack accepts manual/agent-assisted evidence without an admission gate

### Edge cases / unhappy paths

- [ ] **AC-04:** Imports alone do not prove runtime calls or decision authority
- [ ] **AC-05:** Conflicting evidence produces competing candidates, not last-write-wins truth
- [ ] **AC-06:** Generated, unreadable, or unsupported sources are reported as excluded/unknown

### Cross-cutting requirements

- [ ] **AC-07:** External analysis is subject to SEC-06 context policy and consumes bounded resources
- [ ] **AC-08:** The pipeline emits proposals only; user correction and semantic acceptance are owned by MAP-08

## Delivery boundary

**Inputs:** Accepted, versioned outputs of MAP-01, MAP-05, SEC-06.

**Outputs:** An analysis pipeline proposes typed architecture relationships with exact source anchors and honest coverage.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-07.md
- CONTRIBUTING.md
- src/README.md
- crates/mythic-inventory/README.md
- crates/mythic-inventory/src/analysis.rs
- crates/mythic-relationships/README.md
- crates/mythic-relationships/src/evidence.rs
- crates/mythic-context/README.md
- crates/mythic-context/src/lib.rs

### Owned deliverables

- Create an isolated Rust 1.100.1 library in `crates/mythic-analysis/` with its own Cargo.toml, generated lockfile, root-equivalent lints and local `/target/` ignore rule.
- Keep the analysis and coverage API in `src/lib.rs` and internal modules. Put annotated examples in `fixtures/`, integration tests in `tests/analysis.rs` and rules, limits, recovery and AC-01 through AC-08 evidence in the crate README.

### Startup steps

- Claim MAP-07 on main containing this packet. Record HEAD and compare the three accepted trees with planning revision `375677b8af2ef54ad51ea9f5b8d2738425528209`. Resolve drift before proceeding.
- Use MAP-01 `Capture::analyze` with a trusted replaceable `Analyzer` on approved text. Provide a language-independent rule for explicit source cues. Preserve skipped entries, omissions, generated exclusions, unsupported files and failed or truncated batches. Bound work and output on a blocking worker.
- Bind each inference to the exact rule, directed spans and host-mapped endpoints. Require independent proposed v0 claims with compatible predicates. Use MAP-05 `annotation_content_id` and `Context::validate` with the matching snapshot for current use. Keep distinct competitors. Require attributed statements for decision authority. Never promote a proposal or infer observed execution.
- Check host authority and rescan after waits. Preserve scope, generation, revision and evidence identity. Withhold stale or unknown results from current use. For simulated external analysis use SEC-06 `Selector` with exact input lineage, policy and collection proof. Recheck before release. Keep live modes unsupported.

### Behavior examples

- An ownership declaration links a component to a concern. A separate forwarding cue suggests a flow. A competing owner remains visible. An include alone supplies neither runtime nor authority evidence.
- On an unfamiliar stack accept an attributed human or agent statement. A generated file and a denied read remain coverage gaps. A silent edit invalidates the old candidate even at an unchanged path.
- A derived summary with an excluded parent or a policy change before simulated delivery produces zero sends. Never echo private content in diagnostics.

### Verification commands and procedures

- Run `git rev-parse HEAD:crates/mythic-inventory HEAD:crates/mythic-relationships HEAD:crates/mythic-context`. Expect the MAP-01, MAP-05 and SEC-06 trees below in order.
- Run `cargo test --manifest-path crates/mythic-inventory/Cargo.toml --locked --test inventory`, `cargo test --manifest-path crates/mythic-relationships/Cargo.toml --locked --test relationships` and `cargo test --manifest-path crates/mythic-context/Cargo.toml --locked --test egress`. Expect 24 inventory cases on macOS and 25 on Linux, plus 23 relationship and 17 egress cases on each.
- After creating the crate, run `cargo fmt --manifest-path crates/mythic-analysis/Cargo.toml --all --check`, `cargo clippy --manifest-path crates/mythic-analysis/Cargo.toml --locked --all-features --all-targets -- -D warnings`, `cargo build --manifest-path crates/mythic-analysis/Cargo.toml --locked --all-features` and `cargo test --manifest-path crates/mythic-analysis/Cargo.toml --locked --all-features`. Require exit 0 on macOS and Linux.
- Run `cargo test --manifest-path crates/mythic-analysis/Cargo.toml --locked --test analysis` on both hosts using disposable local repositories. Compare three distinct stack shapes with hand-annotated expectations. Check exact UTF-8 ranges, attribution, conflicts, stale results, unsupported inputs, limits and denied egress. Require proposal-only output.

### Prerequisite artifacts

- MAP-01 received [user acceptance](conductor://workspace?id=75046179-ff8f-4450-94cd-9391e27d4b74&session=eddbdde6-324a-4a77-a2e3-38ad676a3df9) at `288d55047ef3c98114fa17db980794e248482aad` for the [inventory library](https://api.github.com/repos/panoptes-ai/mythic/git/trees/7ca15f6030fb75800e60bd27f074f369aed7a8ec). See the [Rust API](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b89d89a0349d76b37b8bf1895f3669174c83eb6f) and [limits and recovery](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/f22d5c2371c6d86468eef2e37a5c83c4b421abc9). Implement a trusted `Analyzer` over approved captured text. `Links::infer` validates both endpoints and nonempty UTF-8 byte ranges. Recheck `Report::freshness` after a scan. Exercise `late_inference_stays_with_the_old_generation_after_a_silent_edit` and the invalid output cases before adding semantic rules. Run `cargo test --manifest-path crates/mythic-inventory/Cargo.toml --locked --test inventory` for the [24 macOS and 25 Linux cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/497421dec007128eb79a89bbc3edee6705518f2b).
- MAP-05 received [user acceptance](conductor://workspace?id=e492ca49-5a93-4679-8b56-e1e679f4205a&session=b82003ac-f0c0-4214-b48e-e3a2e59e25fa) at `059fd714286a75c42ea44bc3e37d933c9aac9db3` for [semantic relationships v1](https://api.github.com/repos/panoptes-ai/mythic/git/trees/06bc9f59db7b49ddbfc8a9914b9141d18476a2ca). Use [Context::validate](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/2aa75ca9f018231db45653a48611b47f66a34978) with the matching report and v0 snapshot. Use `annotation_content_id` for the first v0 source digest. Propose inferences using the exact MAP-01 rule and directed span pair. Check scope, generation, path, bytes, digest and freshness against the [invalid cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/bcba6f2683b288f8062b747d8c898e3419d39286). Includes cannot establish runtime flow or authority. Run `cargo test --manifest-path crates/mythic-relationships/Cargo.toml --locked --test relationships` for [23 cases](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/88c693a5e706c55ac6f9c7f08424fe0179b85098) on macOS and Linux.
- SEC-06 received [user acceptance](conductor://workspace?id=8328ec7d-1ce5-40ce-a482-81e36865e6ad&session=6f4c323f-5a06-46d8-8efe-e6bb8b0893d4) at `d80a6f779c0bbe2cbaea569d25286fb7c3aab796` for simulation only. In [mythic-context](https://api.github.com/repos/panoptes-ai/mythic/git/trees/8ae9fcc2c881e71eca61b31d59456847592f80ec), `Selector::inspect` reports eligibility and the collection evidence or denial. `select` requires every source and ancestor to be shareable and allowlisted at its exact revision. Call `replace` on changes. `simulate` rechecks the binding and policy before one in-memory release. Keep `Inspection`, `Denial` and `Disclosure` free of payloads. Run `cargo test --manifest-path crates/mythic-context/Cargo.toml --locked --test egress`. Preserve every input revision through traces, tool output and derived summaries. Bound external analysis separately. The simulation authorizes no external analysis.

### Decision authority

Choose bounded lexical rules, internal types and test fixtures. No new wire fields, predecessor edits, repository writes, UI, adoption, runtime observation, live providers or execution of project code.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.

Reserve `handoffs` before shared edits. Give MAP-02 the evidence bindings, MAP-06 the inference limits, MAP-08 the competing proposals and freshness rules, and REL-03 the reproducible examples. Retain all other blockers and pin the accepted revisions.

Direct successors: MAP-02, REL-03, MAP-06, MAP-08

## Verification

- Compare generated candidates with hand-annotated expectations across three differing stack shapes
- Replay stale analysis, conflicting sources, and denied egress; assert exact source anchoring
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Relationship schema design, UI navigation, universal semantic inference, and accepting an agent conclusion as fact.

## Linked dependencies

- [MAP-01](MAP-01.md) — must satisfy its relevant contract before this feature is Ready.
- [MAP-05](MAP-05.md) — must satisfy its relevant contract before this feature is Ready.
- [SEC-06](SEC-06.md) — must satisfy its relevant contract before this feature is Ready.
