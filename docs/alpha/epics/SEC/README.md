# [EPIC SEC] Enforce local authority and evidence integrity

## Outcome

Separate configured authority, local execution enforcement, provider credentials, and audit evidence.

## Context

This epic is an alpha capability milestone under [Portable knowledge and trust](../../themes/knowledge/README.md). Completion is demonstrated capability, not a calendar date.

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools.

## Feature rollup

- [SEC-01 — Define authority policy and its local enforcement boundary](../../features/SEC-01.md)
- [SEC-02 — Enforce local process and filesystem execution boundaries](../../features/SEC-02.md)
- [SEC-03 — Record auditable operations and verify integrity boundaries](../../features/SEC-03.md)
- [SEC-04 — Isolate credential access and redact sensitive diagnostics](../../features/SEC-04.md)
- [SEC-05 — Revoke and re-evaluate authority during execution](../../features/SEC-05.md)
- [SEC-06 — Control provider-bound context and resist instruction contamination](../../features/SEC-06.md)

## Exit criteria

Platform enforcement, credential isolation, running-task revocation, provider-egress controls, hostile-context handling, and audit integrity limits pass explicit adversarial fixtures.

Each child feature passes its acceptance and verification criteria; unresolved failures remain open rather than being masked by completion counts.

## Scope boundary

Only the child feature deliverables are in scope. This epic does not introduce post-alpha platforms, providers, live collaboration, or remote execution.

## Linked dependencies

- [DSK-01](../../features/DSK-01.md)
- [FMT-02](../../features/FMT-02.md)
- [FMT-03](../../features/FMT-03.md)
- [RUN-03](../../features/RUN-03.md)
