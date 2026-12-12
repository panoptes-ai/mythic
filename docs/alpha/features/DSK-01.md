# DSK-01: Create the Rust workspace and macOS/Linux GPUI host

## Outcome

The application builds and opens a usable native window on the initial platforms.

## Context

Rust and GPUI are confirmed; domain logic must remain separable from rendering and provider dependencies.

Epic: [DSK](../epics/DSK/README.md). Release: [Alpha](../README.md).

## Moat contribution

Human judgment and retained understanding remain connected to the actual product rather than disposable agent transcripts. This feature contributes by delivering: the application builds and opens a usable native window on the initial platforms.

## Scope

- Create Rust crates for application/core boundaries and a GPUI host
- Set reproducible dependency/toolchain pins and platform build jobs
- Keep functional behavior independent of reserved branding

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** A documented command builds and launches on macOS and Linux
- [ ] **AC-02:** Core tests run without opening a GUI or authenticating a provider

### Edge cases / unhappy paths

- [ ] **AC-03:** Missing graphics or system dependencies produce actionable diagnostics
- [ ] **AC-04:** Unsupported platform configurations are declared rather than falsely marked supported

### Cross-cutting requirements

- [ ] **AC-05:** Build manifests and documentation identify toolchain, GPUI version, OS dependencies, and functional-code license notices.
- [ ] **AC-06:** No provider credential, network login, or private repository state is needed for the host smoke test.

## Delivery boundary

**Inputs:** Confirmed alpha constraints and the repository baseline; this task owns its initial contract decisions.

**Outputs:** The application builds and opens a usable native window on the initial platforms.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** ready · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/DSK/README.md
- docs/alpha/features/DSK-01.md
- CONTRIBUTING.md
- src/README.md

### Owned deliverables

- Cargo.toml and Cargo.lock — workspace and reproducible dependency resolution
- rust-toolchain.toml — explicitly selected compatible toolchain
- crates/mythic-core/ — minimal provider/UI-independent domain crate with a headless smoke test
- crates/mythic-desktop/ — minimal GPUI application with a usable window and no final UX layout
- docs/development/desktop.md — exact setup/build/launch commands and tested OS matrix
- .github/workflows/desktop.yml — macOS/Linux build and headless core checks

### Startup steps

- The repository currently has branding/licensing/docs, but no Rust implementation. Inspect the current tree before adding these paths; preserve work that landed since this specification.
- Use official GPUI documentation to select and pin a compatible version/revision and Rust toolchain; record why. Keep GPUI dependencies out of mythic-core.
- Create the minimal host and headless core test. It should build without provider credentials or a Mythic data directory; dependency downloads can require network.
- Build on macOS and Linux via available hosts or CI. For Linux list system/GPU/display prerequisites and perform a real GUI smoke test on an available supported environment; missing access is a reported verification blocker, not a pass.

### Behavior examples

- Starting with no .mythic and no provider login: host opens a window; core test runs without opening a GUI.
- Missing Linux graphics/display dependency: document reproducible diagnostic and recovery steps; never classify it as a successful launch.

### Verification commands / procedures

- cargo fmt --all -- --check
- cargo check --workspace --locked
- cargo test -p mythic-core --locked
- cargo run -p mythic-desktop --locked — manual launch on macOS and Linux; record host/display/GPU configuration and observed outcome
- cargo run --manifest-path tools/factory/Cargo.toml --locked -- validate-roadmap

### Prerequisite artifacts

None. This feature owns its bounded initial discovery/foundation outputs.

### Decision authority

May choose a compatible GPUI/Rust pin, minimal crate internals, CI jobs, and documented platform dependencies. Do not introduce a final shell/navigation model, authentication, schemas, backend service, or change the AGPL/trademark terms.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.
DSK-02/03 receive merged crate entry points, toolchain/dependency pins, verified commands, and platform limitations. Those tickets remain blocked on UX-03 even after this foundation lands.

Direct successors: DSK-02, DSK-03, SEC-02, SEC-04

## Verification

- Build and launch on a documented macOS host and Linux host
- For AC-01, exercise the native window and keyboard exit on both platforms. A software-rendered Linux GUI qualifies for the foundation. Record the display server and renderer. REL-04 owns physical Linux GPU verification.
- Run core tests headlessly and inspect license notices for new source files
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Windows support, final layout, or bundling provider credentials.

## Linked dependencies

None. This feature can begin independently.
