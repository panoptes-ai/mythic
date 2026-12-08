# Repository conventions

This is the shared standard for new Mythic code, documentation and GitHub work.
Prefer established names over synonyms. Apply conventions to changed code without
unrelated renames; accepted external contracts and generated files retain their
required spelling. Record necessary exceptions in the linked ticket/PR.

## Naming and casing

| Surface | Convention | Example |
| --- | --- | --- |
| Rust crates/packages | `kebab-case`; Mythic-owned packages use `mythic-` | `mythic-core`, `mythic-factory` |
| Rust crate imports | `snake_case` | `mythic_core` |
| Rust module files, functions, variables, fields | `snake_case` | `task_state.rs`, `apply_change` |
| Types, traits, enum variants | `UpperCamelCase`; acronyms are words | `TaskId`, `HttpClient`, `Ready` |
| Constants and statics | `SCREAMING_SNAKE_CASE` | `MAX_PENDING_EVENTS` |
| Cargo features | `kebab-case`; name the capability | `runtime-tracing` |
| CLI subcommands and long flags | `kebab-case` | `validate-roadmap`, `--feature` |
| Mythic environment variables | `MYTHIC_` + `SCREAMING_SNAKE_CASE` | `MYTHIC_LOG_LEVEL` |
| New internal config keys | `snake_case`, unless an accepted schema requires otherwise | `stale_seconds` |
| Non-Rust directories and document filenames | `kebab-case` | `docs/engineering/repository-conventions.md` |
| Markdown headings and UI copy | Sentence case; preserve proper names | `Verification and delivery`, `GPUI` |
| GitHub labels | `category:value`, lowercase kebab-case | `type:feature`, `release:alpha` |
| Existing roadmap identities | Preserve exact stable IDs | `DSK-01`, `AC-01`, `R01` |

Keep ecosystem filenames unchanged: `Cargo.toml`, `Cargo.lock`, `README.md`,
`AGENTS.md`, `CONTRIBUTING.md`, `LICENSE`, `TRADEMARKS.md`, `.github/` and `.context/`.
Rust source/test directories follow Rust module naming. Existing schema keys such
as `schemaVersion` are not renamed by this standard. Examples for future surfaces
do not introduce configuration keys, features or schemas by themselves.

## Prefixes, suffixes and meaning

- Name a concrete responsibility. Prefer `TaskScheduler` to `TaskManager`; avoid
  catch-all `utils`, `helpers`, `common`, `misc` and `*Impl` containers.
- Use `is_`, `has_` or `can_` for predicate methods where they clarify meaning.
  Capability queries do not replace authorization at the effect boundary.
- Use `_id`, `_revision`, `_path`, `_url` and `_count` for those distinct meanings.
  Prefer typed IDs, paths and durations. Add units to untyped numeric boundaries
  (`timeout_ms`, `size_bytes`); do not append misleading units to typed durations.
- Use `*View` for a GPUI presentation entity, `*State` for state and `*Error` for
  an error type when the suffix adds information. Name actions by intent, such as
  `OpenProject`; avoid redundant `I`/`T` type prefixes and `*Struct` suffixes.
- Follow Rust conversion vocabulary (`as_`, `to_`, `into_`) according to borrowing,
  conversion and ownership. Use `try_` when distinguishing a fallible counterpart;
  a `Result` return alone does not require renaming every operation.
- Name tests by observable behavior: `stale_owner_cannot_integrate`. Put focused
  unit tests in `#[cfg(test)]` modules and integration tests in crate `tests/`.
  Use descriptive `snake_case` filenames; do not introduce a web-style `__tests__` tree.
- Avoid `new_`, `old_`, `final`, `v2` and dates as permanent disambiguators unless
  an actual versioned contract requires them. Prefer one vocabulary per concept.

## GitHub ticket identity

Every work branch, authored commit, PR and authored GitHub comment must identify
the relevant **GitHub issue**, including maintenance and documentation work.
Use the issue number, not a PR number or only a roadmap ID. `DSK-01` is useful
context but does not replace `#21`. Verify that the issue exists and covers the work;
do not invent numbers or use an unrelated rollup to make a check pass.

Use `#N` within this repository, `panoptes-ai/mythic#N` across repositories, and a
full issue URL in portable handoffs. Choose one primary issue per branch and list
additional affected issues in the commit body/PR. Dependencies do not imply closure.

### Branches

```text
<type>/<issue-number>-<short-kebab-summary>
feat/21-gpui-host
docs/24-format-contract
```

Use the commit types below as prefixes, a positive issue number without leading
zeroes, and lowercase hyphen-separated words. Omit usernames, dates and duplicate
ticket IDs. Keep the branch focused on its primary issue.

`main` and the machine-owned `factory/coordination` ref are operational branches,
not work branches. Their generated ledger commits are also exempt. Existing
branches/history are not rewritten by this rollout. Rename the current branch
only when the user explicitly requests it; document its issue in the PR meanwhile.
Apply the standard when creating subsequent branches. Naming does not grant a
factory claim or make a blocked ticket Ready.

### Commits and PR titles

Follow [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/),
with Mythic's required issue suffix:

```text
<type>[optional scope][!]: <imperative description> (#N)
feat(desktop): add GPUI host (#21)
fix(factory): reject stale integration evidence (#N)
```

`#N` is a placeholder: replace it with the actual issue before publishing.
Use lowercase types/scopes, an imperative description and no terminal period.
Aim for a subject of 72 characters or fewer. A scope names the affected subsystem,
not the ticket; omit it for genuinely cross-cutting changes.

| Type | Use |
| --- | --- |
| `feat` | New capability |
| `fix` | Correct behavior |
| `perf` | Measured performance improvement |
| `refactor` | Restructure without behavior change |
| `docs` | Documentation |
| `test` | Tests/fixtures |
| `build` | Toolchain, dependencies, packaging |
| `ci` | Automation workflows |
| `style` | Formatting only, not visual UI changes |
| `chore` | Other maintenance |
| `revert` | Reverse a change; identify its commit |

Use scopes such as `core`, `desktop`, `factory`, `format`, `security`, `agents` or
`providers` consistently; extend the vocabulary only for a distinct responsibility.
Mark incompatible changes with `!` and explain impact/migration in a
`BREAKING CHANGE:` footer. Link additional issues using `Refs: #N` footers.

PR titles use the same format so a squash commit retains its ticket reference.
Each authored commit needs its own issue suffix during development. Before final
PR handoff, fetch the latest `origin/main`, rebase onto it, and squash all commits
introduced by the PR into one Conventional Commit retaining the primary issue
suffix. Rerun required checks on the resulting revision. Use `--force-with-lease`
for an already published branch and inspect unexpected remote changes first.
Never squash main's history or unrelated/shared work. Do not add incidental merge
commits; after review fixes, repeat the final rebase and squash.

### PR bodies and comments

- PR bodies name the primary issue with `Refs #N`. Use `Closes #N` only when the
  PR delivers the complete issue, including its evidence and successor obligations.
  Include the outcome, relevant decisions, verification and remaining limitations.
- Every human- or agent-authored GitHub issue, PR or review comment includes an
  explicit issue reference, even when the surrounding thread already has one.
  Prefer a short first line: `Refs #21 — verification results`. Link exact commits,
  artifacts and findings where applicable. Use full references in other repositories.
- Source comments explain invariants and rationale; do not repeat a ticket on
  every line. Track actionable debt as `TODO(#N): ...` or `FIXME(#N): ...` with a
  real issue. Add ticket links to non-obvious workarounds when useful.
- Configure comments produced by Mythic-owned automation to include the issue.
  Do not rewrite third-party bot output. This standard does not authorize sending
  comments, requesting reviews or creating issues outside the assigned work.

## Formatting and adoption

Use `.editorconfig` for basic text settings and `cargo fmt` for Rust formatting.
Do not hand-format generated files or lockfiles. Follow the formatter/schema for
external formats, and avoid renaming public identifiers without migration analysis.

Before publishing, check naming on newly introduced surfaces, the branch's primary
issue, each authored commit subject, the PR title/body and intended comments.
Review exceptions explicitly. The PR template and agent rules support this review;
there is currently **no automated branch/commit/comment convention gate**. Existing
factory checks enforce ownership and acceptance, not these naming rules.

Keep this document authoritative. Add a convention only when it resolves a real
ambiguity; put implementation-specific details in the relevant crate's guidance.
