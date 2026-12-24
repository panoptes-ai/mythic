# Source relationship proposals

[MAP-07](../../docs/alpha/features/MAP-07.md) · [Issue #65](https://github.com/panoptes-ai/mythic/issues/65)

[Café](fixtures/catalog.rs) and [Mirror](fixtures/worker.txt) both claim pricing.
Mirror also forwards to Ledger. The [Loom assembly](fixtures/assembly.loom)
includes a policy module, but only the [operator statement](fixtures/operator.txt)
attributes the dispatch decision to Loom. An [agent](fixtures/agent.txt)
suggests another flow. The result is five proposals, including both owners.
None establishes authority, acceptance or observed behavior.

## Host workflow

1. On a blocking worker, give [Analysis::run](src/rules.rs) an approved
   [MAP-01 capture](../mythic-inventory/README.md) and a trusted local
   `Provider`. Use `Declarations` for the language-independent baseline.
   Read `analysis.report()` for listing entries, omissions, per-file coverage,
   revision and rule. Each item in `cues()` pairs a kind with two ordered
   spans in the same source. Retain that report with the cues.
2. Call [analysis.draft](src/lib.rs) with the host's inspection scope,
   a resolver and optional human or agent statements. Resolve each cue
   from its exact path, digest, ranges and approved bytes to a proposed
   relationship reference, subject, object and source evidence reference.
   The host decides relevance and roles. Never take IDs, permissions or
   a predicate from repository text. Return `None` when uncertain and
   report `draft.unmapped()`. Each proposed relationship needs a distinct
   revision key. Keep competing claims under distinct identities.
3. Use `draft.source_ids()` for the first source digest of each independently
   meaningful v0 proposal. The host controls any persistence separately.
   A change to the store requires a fresh scan and draft. The digest
   binds the interpretation independently of the local generation.
   The [fixture host](tests/analysis.rs) demonstrates both passes.
4. Supply a [MAP-05 Context](../mythic-relationships/README.md) with the
   original report, corresponding project, matching validated snapshot
   and independently approved evidence. Call `draft.validate(&context)`.
   Inspect `Checked::assertions()` alongside the report revision. This
   checks current v1 evidence, exact endpoint identities and latest usable
   revisions. A relationship must be proposed and carry no adoption.
   The library performs no I/O, adoption, correction or schema changes.

Keep authorization stable through use. Recheck approvals and rescan after
waits, including quiet periods. Invalidate on event loss. Rotate the host
scope on project, observer or listing replacement. Discard work on revocation.
A stale, missing or unknown revision permits no current result. A draft or
source digest alone cannot establish freshness. Preserve old evidence only
under host policy. Refresh the capture, mappings and bindings before retrying.

## Rules and coverage

`source/declarations/v1` reads complete lines, optionally prefixed by
`//` or `#`. It matches `A owns B` and `A forwards to B` with whitespace
between tokens. Names allow Unicode alphanumerics, underscore, dot and
hyphen up to 128 UTF-8 bytes. Both anchors cover the name alone. Matching
is lexical and case-sensitive. Examples, comments and string contents can
be misleading. Every match stays a low-confidence analyzer inference.
Imports alone supply no flow. Decision authority requires a statement.
An attributed statement uses its exact evidence record and digest instead
of invented source spans.

No matches means unsupported by this rule. A match says nothing about
other lines. Check skipped entries and omissions even for successful
reports. MAP-01 bounds discovery to 512 entries, 1 MiB per file and 8 MiB
per pass. The baseline scans once. A failed provider, invalid UTF-8 range
or overflow discards the file's batch, retaining earlier files. Respect
the 256-link limit and stop on a refused cue. Drafts cap endpoints and
assertions at 256 each. MAP-05 enforces its 1 MiB document limit and
evidence limits. Resolve ambiguous identities before retrying.

Local providers are trusted in-process code responsible for their own
runtime. Run no project code or dynamically supplied plugins. The only
external analysis exercise is an [offline test](tests/egress/mod.rs).
Its host tracks the exact parent revision of a summary and uses
[SEC-06](../mythic-context/README.md) for selection and one synchronous
in-memory delivery. The selector caps aggregate input at 64 KiB, 64
sources and eight derivation steps. Keep paths, text, derived data and
digests private. No network transport or live provider is supported.

## Verification

Starting main `ee163497b67f94fbcd864ed187d6a231908b51cb`. The three trees
matched the [accepted inputs](../../docs/alpha/features/MAP-07.md#prerequisite-artifacts).
The Cargo lockfile reuses the relationship crate's registry versions and
checksums. The additional local test dependencies are context and its
credential types. Cargo Audit 0.23.0 found no known vulnerabilities with
local advisory database `c5d0516f42507460e57f18636b3dccc07e4344cb`.

Run the [prerequisite and library checks](../../docs/alpha/features/MAP-07.md#verification-commands-and-procedures)
from the repository root. Rust 1.100.1 on macOS 27.3.1 arm64 and offline
Docker Debian 12.15 arm64 passed formatting, strict Clippy, locked builds,
all 22 [integration cases](tests/analysis.rs) and the focused rerun.
Inventory passed 24 and 25 cases respectively. Both hosts passed 23
relationship and 17 egress cases. Tested source tree
`d9a9ba3400b88372bc778236e32993711e29cf68`, test tree
`305005cd7208c68cea0c06862228dff69ebe2195` and fixtures
`adf69ca0f9543451819a826d76bbb9bad4c27af3`.

| Criterion | Observed result |
| --- | --- |
| AC-01 | The Rust module and Python pipeline yielded two owners and one directed flow. The unfamiliar assembly needed a statement for the decision. |
| AC-02 | Verified scope, generation, exact evidence references, digests, rule and UTF-8 offsets including Café at 207..212. A silent edit, restoration, lost events and changed scope fenced prior work. |
| AC-03 | Loom retained separate human and agent statements despite unsupported syntax. |
| AC-04 | Includes, imports and instructions alone produced zero cues. Observation by statement and decision by analyzer failed. |
| AC-05 | Both pricing proposals survived. Reusing a key or substituting another component failed. |
| AC-06 | Generated, denied, unreadable, hidden and unsupported inputs stayed distinguishable from unresolved cues. |
| AC-07 | Excluded lineage, withdrawal and excess bytes produced zero disclosures. Only the selected summary reached the recorder once. Invalid spans and overflow rolled back the affected source. |
| AC-08 | All five relationships stayed proposed. Accepted records and proposed records carrying adoption both failed. |
