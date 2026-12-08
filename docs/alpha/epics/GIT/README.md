# [EPIC GIT] Preserve product knowledge through Git and external change

## Outcome

Map the open format to repository history without coupling decision identity to commit hashes.

## Context

This epic is an alpha capability milestone under [Portable knowledge and trust](../../themes/knowledge/README.md). Completion is demonstrated capability, not a calendar date.

## Moat contribution

An open, inspectable history of why and how the product evolved compounds across providers and tools.

## Feature rollup

- [GIT-01 — Persist portable records in the repository with stable Git references](../../features/GIT-01.md)
- [GIT-02 — Detect external edits and maintain revision-specific evidence](../../features/GIT-02.md)
- [GIT-03 — Merge concurrent metadata and preserve recoverable conflicts](../../features/GIT-03.md)

## Exit criteria

A clean checkout recovers records, external edits invalidate affected claims, and concurrent metadata changes preserve conflicts.

Each child feature passes its acceptance and verification criteria; unresolved failures remain open rather than being masked by completion counts.

## Scope boundary

Only the child feature deliverables are in scope. This epic does not introduce post-alpha platforms, providers, live collaboration, or remote execution.

## Linked dependencies

- [FMT-03](../../features/FMT-03.md)
- [FMT-04](../../features/FMT-04.md)
