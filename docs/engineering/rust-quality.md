# Rust quality checks

The pre-push hook and the **Factory tests / test** job on pull requests and pushes
to main run the same [Rust command](../../tools/factory/examples/quality/main.rs).
To reproduce the checks from a trusted checkout, install the
[desktop build prerequisites](../development/desktop.md) and run from the root:

```sh
rustup component add clippy rustfmt llvm-tools-preview
CARGO_TARGET_DIR="$PWD/tools/factory/target" cargo run --manifest-path tools/factory/Cargo.toml --locked --example quality
```

With Homebrew Rust, check that `rustc -vV` matches `rust-toolchain.toml` and install
the matching LLVM version. The runner looks for `llvm-cov` and `llvm-profdata`
beside Rust's target libraries, under Homebrew's `opt/llvm/bin`, then on PATH.

## Enable the hook

Review [pre-push](../../tools/factory/hooks/pre-push) before enabling it.
It runs code from the checkout. Check `git config --show-origin --get core.hooksPath`
and your current hooks first. Integrate with existing hooks if present. For a
worktree with `extensions.worktreeConfig` already enabled and no custom hooks:

```sh
git config --worktree core.hooksPath tools/factory/hooks
```

For a standalone clone without linked worktrees, use `--local` instead.
To undo, use the same scope and `--unset core.hooksPath`.

Push from the checked-out revision with tracked changes committed or stashed.
Deletions skip checks. Multiple updates at HEAD run once. The hook requires
`timeout` or `gtimeout` (Homebrew coreutils) and stops after 45 minutes.
The local run can see untracked files. CI independently checks a fresh checkout.
The existing desktop matrix, trusted integration check and review rules still apply.

## What fails the check

The application workspace, independent libraries and isolated tools must
pass rustfmt, locked compilation and linking, Clippy and tests with all features.
Checks and Clippy cover all targets. Warnings, redundant clones and needless
collections fail the build. The runner tests all targets and separately runs
library doctests.
The [security libraries](../factory/README.md#security-implementations),
[runtime, decision and context libraries](../factory/README.md#parallel-headless-libraries),
[event stream](../factory/README.md#durable-task-events),
[scheduler and migration tool](../factory/README.md#scheduling-and-migration),
[repository storage, observation and merge libraries](../factory/README.md#repository-storage),
[task workspace and inventory libraries](../factory/README.md#task-workspaces-and-project-inventory),
[cancellation, recovery and relationship libraries](../factory/README.md#cancellation-restart-and-semantic-relationships),
[revocation library](../factory/README.md#running-task-revocation)
and [source analysis library](../factory/README.md#source-analysis)
use independent workspaces. Each manifest triggers its checks as soon as it exists.
Register new isolated manifests and library doctests in the runner when adding them.

LLVM counts covered lines under each tool's `src/` using fresh profiles per run.
Each tool must reach at least 90% before rounding. Execution fixtures retain
their higher minimum. Missing, empty or inconsistent reports fail.

| Tool | Minimum | Instrumented workload |
| --- | ---: | --- |
| Factory | 90% | Tests including current and stale revisions against a local remote, plus roadmap validation |
| Execution fixtures | 92% | Tests and full trace suite |
| Format fixtures | 90% | Tests, round trips and rejection of empty, oversized or non-file fixtures |
| Inspector | 90% | Partial export, request and offer validation, conflicts, malformed input, limits and CLI usage |
| Migration tool | 90% | Fixture migration, recovery and rejection tests plus the `transitions` command |

The inspector's integration tests clear the environment and assert that no extra
files appear. They still run without instrumentation. The [coverage cases](../../tools/factory/examples/quality/cli.rs)
run the same CLI separately with LLVM profiles directed to a private temporary
directory. They check exit codes and diagnostics for both accepted and rejected
inputs.

Core currently has a doctest and no executable domain logic. The native
host has separate desktop smoke checks. Neither application crate has a numeric
coverage floor. Add focused tests with new behavior and review thresholds when
the workloads change.
