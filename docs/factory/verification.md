# Bootstrap verification

Executed locally on macOS on 2026-12-07 against the Rust implementation working
tree, using Rust/Cargo 1.100.1:

| Check | Observed result |
| --- | --- |
| `cargo test --manifest-path tools/factory/Cargo.toml --locked` | 37 Rust tests passed |
| `cargo fmt --manifest-path tools/factory/Cargo.toml --check` | Passed |
| `cargo clippy --manifest-path tools/factory/Cargo.toml --locked --all-targets -- -D warnings` | Passed without warnings |
| `cargo run --manifest-path tools/factory/Cargo.toml --locked -- validate-roadmap` | 52 features, 354 criteria, 26 mappings validated |
| Earlier read-only Project 7 inspection during bootstrap development | 69 issues read; UX-01, DSK-01, FMT-01 explicitly Ready with complete initial handoffs; the Rust reader is separately exercised with synthetic paginated responses |
| `cargo run --manifest-path tools/factory/Cargo.toml --locked -- status` before policy reaches main | Correctly denied activation; accepted main does not contain factory policy |
| Effective GitHub rules for main | Deletion/non-fast-forward protection and PR requirements present; no required status-check rule returned |

The Rust suite exercises actual racing pushes to disposable Git remotes, CAS retries,
remote rejection, distinct clone/worktree identities, scope/read/write conflicts,
stale recovery and fencing, Ready-only scheduling, malformed/partial API data,
dirty candidates and renamed paths, exclusive integration, failed verification,
changed head/base, explicit maintenance checks and acceptance/successor evidence.
It also executes the compiled CLI from a subdirectory with a synthetic GitHub CLI
and disposable remote, covering status, claim, duplicate rejection, token fencing,
heartbeat, release and refusal to trust proposed local policy.
Roadmap regression tests cover dependency cycles, duplicate/missing features,
required sections and criteria, blocked/Ready handoffs, successor coverage,
requirement coverage, broken/escaping links and symlinked input. A disposable Git
fixture proves integration builds the accepted Rust validator and does not execute
the candidate's replacement validator. The standalone validator needs no GitHub
authentication or executable scripts from the inspected tree.
It does not mutate live claims, issues, project status, or branch rules.

The initial macOS/Linux [CI run](https://github.com/panoptes-ai/mythic/actions/runs/47973369893)
passed. Subsequent factory CI is Linux-only; macOS CI returns with the DSK-01
desktop host. Required-check rollout and live feature integration have not been
executed. DSK/FMT/provider-specific commands have not run:
those implementations do not exist yet. Their configuration is not a passing
platform/provider result. Manual product acceptance and evidence authenticity
remain reviewer responsibilities.
