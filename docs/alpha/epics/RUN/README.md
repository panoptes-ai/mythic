# [EPIC RUN] Operate independent local agent tasks

## Outcome

Implement the provider-neutral local task runtime, isolation, lifecycle, and event stream.

## Context

This epic is an alpha capability milestone under [Local parallel agent execution](../../themes/execution/README.md). Completion is demonstrated capability, not a calendar date.

## Moat contribution

Provider independence preserves accumulated product understanding while execution engines change.

## Feature rollup

- [RUN-01 — Implement task lifecycle and capability-aware dispatch](../../features/RUN-01.md)
- [RUN-02 — Isolate parallel execution workspaces and integrate changes deliberately](../../features/RUN-02.md)
- [RUN-03 — Cancel local tasks and confirm process-tree termination](../../features/RUN-03.md)
- [RUN-04 — Stream bounded events without coupling agent progress to rendering](../../features/RUN-04.md)
- [RUN-05 — Reconcile durable task state after restart](../../features/RUN-05.md)
- [RUN-06 — Schedule parallel tasks within user-configured resource budgets](../../features/RUN-06.md)

## Exit criteria

Parallel tasks remain isolated, observable, cancellable, and recoverable with explicit unknown states after interruptions.

Each child feature passes its acceptance and verification criteria; unresolved failures remain open rather than being masked by completion counts.

## Scope boundary

Only the child feature deliverables are in scope. This epic does not introduce post-alpha platforms, providers, live collaboration, or remote execution.

## Linked dependencies

- [DSK-02](../../features/DSK-02.md)
- [FMT-02](../../features/FMT-02.md)
- [GIT-03](../../features/GIT-03.md)
- [SEC-01](../../features/SEC-01.md)
- [SEC-02](../../features/SEC-02.md)
- [SEC-03](../../features/SEC-03.md)
