# FMT-01 decision record

Status: user-approved under #24 on 2026-12-08.

FMT-01 v0 schema accepted by the user on 2026-12-08 in the implementing Conductor session (conductor://workspace?id=6e3f79eb-7593-4570-83f7-07e966a84884&session=ed9895ed-f4b8-42ef-ac92-64136f58af9d), following review of candidate 1999443d6451ddac6d1572f7e970c0a2a0d58710. Immutable schema Git blob: [e55816fe85c8ff0fb8ef4279c77dae732c7ba18a](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/e55816fe85c8ff0fb8ef4279c77dae732c7ba18a). The final PR retains these exact schema bytes; acceptance is not inferred from merge or issue closure.

Accepted companion artifacts (semantics include the approval-status annotation): [semantics blob](https://api.github.com/repos/panoptes-ai/mythic/git/blobs/025584c1ee767a886bc4077ff60c9af4a06bd4fa), [fixture tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/dc7c4be7c1613ce38e86f949d20dda64ea6426b0), and [checker tree](https://api.github.com/repos/panoptes-ai/mythic/git/trees/3546bd2c1a9868f9b7f32c8c914f8ef9b2df50fc). Git tree/blob references pin content independently of the final squash commit.


- Use UTF-8 JSON and draft 2020-12 rather than a bespoke binary format: ordinary
  independent readers can inspect records. A single discriminated envelope keeps
  identity/provenance rules consistent across six kinds.
- Use UUID v4 URNs rather than Git hashes or text hashes: editing or rebasing
  cannot rename domain entities. Revision integers detect incompatible duplicates,
  but do not solve distributed revision allocation.
- Keep classification, lifecycle, availability and verification separate rather
  than one confidence/status enum. Acceptance is provenance, not model confidence.
- Store authority references rather than executable policy. Validation is not
  authorization; SEC contracts must resolve scope, revocation and actor identity.
- Reject unknown v0 fields; preserve unknown-version original bytes without
  mutation. No production migration engine or persistence layout is prescribed.

## Dependency review

The isolated crate uses serde_json (MIT/Apache-2.0) and jsonschema 0.65.0
(MIT), sourced from crates.io with Cargo checksum lockfile. jsonschema default
features are disabled to remove HTTP and filesystem reference retrieval.
API reference: https://docs.rs/jsonschema/0.65.0/jsonschema/.
Transitive dependencies remain executable build trust; Cargo compilation runs
their procedural macros/build scripts. The lockfile pins registry artifacts,
not a sandbox. On 2026-12-08 cargo-audit 0.23.0 checked all 77 lockfile
entries against RustSec database commit 35cac1c5054654c38bccc4e77818412dd03f1f3d:
zero known vulnerabilities and no warnings, with no advisory exclusions.
Cargo metadata license inventory includes permissive MIT/Apache alternatives,
BSD-2-Clause, Zlib, MIT-0 and Unicode-3.0; no new mandatory copyleft dependency
was identified (the local crate is AGPL-3.0-only). This is an inventory review,
not legal advice or a full source audit. Direct dependencies are registry releases,
with no Git dependencies or unrelated upgrades.

Build-script inventory: ahash, getrandom (0.3/0.4), jsonschema-value, libc,
num-traits, parking_lot_core, proc-macro2, quote, ref-cast, rustversion,
serde/serde_core/serde_json, unicode-general-category, wasm-bindgen/shared,
wit-bindgen, zerocopy and zmij. Target-specific scripts are not all executed on
macOS. Source spot checks of ahash, jsonschema-value, ref-cast, serde,
serde_json and unicode-general-category found compiler/config probes and OUT_DIR
generation; jsonschema-value's Python configuration is feature-gated off.
Procedural macros and remaining transitive code retain ordinary compiler-process
trust. Compilation and a clean advisory scan do not prove absence of malicious code.

## Direct successor review packet

FMT-02 consumes revision references, authority provenance and operation identity.
It still needs accepted execution/authority semantics; this proposal is not a
provider protocol. FMT-03 consumes record.json, fixtures and conflict rules, and
must add secure production imports, duplicate-key rejection and unknown-byte
preservation. FMT-04 consumes exact version rejection and immutable revisions,
but migration/rollback contracts remain unresolved.

All three successors remain blocked. Their repository packets and roadmap now name
the accepted schema blob, code entry points, fixture commands and remaining gates.
FMT-02 needs a reviewed bounded discovery packet/scope; FMT-03 still needs FMT-02;
FMT-04 still needs FMT-03. No successor was promoted automatically.

Open questions: revision allocation across writers; provenance trust and external
reference resolution; calendar validation and clock uncertainty; canonical signing
encoding; extensions; accepted migration and evidence-retention policies. These
are explicit downstream gates rather than invented accepted contracts.

## Review correction

PR #72 Codex findings r4848681884 and r4848682685 identified a numeric
revision conflict bypass. Equivalent integral numeric spellings are now
normalized in conflict keys and record/reference comparisons. Negative conflict
and positive replay fixtures cover this correction; the v0 schema is unchanged.
Companion fixture/checker links above identify the corrected revision, whose
current-head approvals must be obtained before merge.
