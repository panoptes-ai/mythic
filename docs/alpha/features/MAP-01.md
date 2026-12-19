# MAP-01: Discover project structure with language-independent evidence

## Outcome

Any repository can yield an inspectable initial model without a language/framework admission gate.

## Context

Flexible support must not imply equally deep analysis for every stack.

Epic: [MAP](../epics/MAP/README.md). Release: [Alpha](../README.md).

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools. This feature contributes by delivering: any repository can yield an inspectable initial model without a language/framework admission gate.

## Scope

- Implement repository inventory, source anchors, build/config discovery, and adapter extension points
- Record analysis coverage, confidence category, exclusions, and derivation

## Acceptance Criteria

### Happy paths

- [ ] **AC-01:** An unfamiliar-language fixture opens and provides file/config evidence with explicit analysis limits
- [ ] **AC-02:** Supported deeper analysis adds relationships without changing stable identities

### Edge cases / unhappy paths

- [ ] **AC-03:** Generated, binary, huge, or unreadable files are bounded and listed as excluded/unknown
- [ ] **AC-04:** Symlinks and repository instructions cannot escape allowed analysis scope

### Cross-cutting requirements

- [ ] **AC-05:** Coverage reports identify analyzed, skipped, and unsupported sources with reasons and revision context.
- [ ] **AC-06:** Opening an unfamiliar stack never requires an agent login merely to inspect available local source evidence.

## Delivery boundary

**Inputs:** Accepted, versioned outputs of FMT-03, GIT-02.

**Outputs:** Any repository can yield an inspectable initial model without a language/framework admission gate.

**Ownership:** Own only the listed scope, its fixtures, and verification. Consume prerequisite interfaces; changes to a predecessor contract require an explicit recorded amendment before downstream pickup.

## Agent handoff

**Readiness:** blocked · **Work type:** implementation

Read [the pickup and Ready policy](../agent-handoff.md).

### Read first

- docs/alpha/README.md
- docs/alpha/agent-handoff.md
- docs/alpha/coverage.md
- docs/alpha/epics/MAP/README.md
- docs/alpha/features/MAP-01.md
- CONTRIBUTING.md
- src/README.md

### Remaining blockers

- MAP-01 needs a separate readiness review and a factory scope for inventory and analysis. GIT-02 observes only approved paths in supported local checkouts.
- A reviewer must supply current code entry points, exact owned output paths, runnable commands and expected results, and decision limits before marking Ready.

### Prerequisite artifacts

- FMT-03 v0 [inspector tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/ac01f396b49bdfafcef9322b73d6587ddfc6addd) at `58d49635ac308aafb9dc6efcd4abd8de5f824adc` received [user acceptance](conductor://workspace?id=bf26eecc-35fb-44f8-8606-0bdec04e8067&session=fb542b50-e0ce-42cf-9f18-04389ae9f05d) on 2026-12-12. Use `mythic-inspect inspect --json -` for a record array or `request` and `offer` for one envelope each. See the [CLI codes](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/b9515cb0567bc75860cbaf8ee7ca13c63b090ed4) and [JSON and text goldens](https://api.github.com/repos/panoptes-ai/mythic/git/trees/24f08b1bcd58cf2b2838b3beca6f8305a552a2eb). Exit 0 includes partial exports, 1 rejects input and 2 signals a usage or operational failure. Keep `unknown_reference` separate from `unavailable_evidence` when importing partial project maps.
- GIT-02 [observer tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/f2812725a787ee77c06da9a3f36fa0c75725c5f2) received [user acceptance](conductor://workspace?id=779cbec4-e07a-4f13-93ee-47aad30cdd6b&session=fd7d2bd0-0dce-4a47-b911-3a4893de4f2d) on 2026-12-19. Use [Observer::open and rescan](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/2def54870f1a57432755987a4366e651e221b578) on a blocking worker. Approve paths separately. Analyze captured bytes and compare snapshot handles at use time. Keep results under their original generation. On loss or overflow call `Invalidator::invalidate` and show unknown freshness until a stable rescan. Only matching pinned identity and bytes verify a move. Retain ambiguous candidates. See [limits and platform evidence](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/226c3888d9e3c2f4ecf094db6d687592d46650f2) for polling, detached HEAD and loose local branches. Linked worktrees and packed-only branches remain unsupported. Run `cargo test --manifest-path crates/mythic-watch/Cargo.toml --locked --test observation` for the [20 tests](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/6fd8b11d78bba8304b4dfe3020c8c9813e4f90f2) with the [stock fixture](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/f6de6a8b5a5afd0b1e13069015641f354c48adae).

### Decision authority

Routine implementation choices inside accepted contracts are delegated. Do not invent missing product behavior, widen authority, select a new UX, or redesign predecessor interfaces. Record contract changes and keep dependent work blocked.

### Completion and downstream handoff

Supply an AC-to-evidence table, exact commit and command results, changed contracts, failure evidence, and downstream handoff updates. Never claim a platform check passed without executing it. Before completion, update each listed direct successor with accepted output links, changed interfaces, and remaining blockers; do not auto-promote it.


Direct successors: MAP-02, CFG-01, MAP-05, MAP-07

## Verification

- Run mixed-language, monorepo, unfamiliar-stack, and adversarial path fixtures
- Check every displayed relationship has evidence or an explicit inference marker
- Attach check results, relevant revisions/fixtures, and any limitations to the implementation PR; demonstrate each AC before closing.

## Out of scope

Universal semantic completeness or mandatory framework adapters.

## Linked dependencies

- [FMT-03](FMT-03.md) — must satisfy its relevant contract before this feature is Ready.
- [GIT-02](GIT-02.md) — must satisfy its relevant contract before this feature is Ready.
