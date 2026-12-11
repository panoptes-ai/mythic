# Execution contract v0

Accepted under FMT-02 (#25) on baseline 90966abb25daa38d85df067719c54ffd423eedd2.
A single exchange addresses one operation revision. The caller binds the reply
and all events to that exchange. A transport that cannot establish this binding
must report unknown. Each fixture represents a separate exchange.

The caller sends a [request](schema/request.json). Objective, precise instruction,
optional delegated choice, constraints and expected result describe the work.
The evidence field names the required evidence revision. Text is opaque. Only
the effect field requests an effect. Operation and optional compensates carry
the stable revision references defined by FMT-01. Compensation is another
operation subject to a fresh grant.

Authority identifies an exact adopted record revision. The host resolves its
actor, adoption basis, provenance and any delegated authority against current
policy. An unresolved, superseded or revoked grant denies dispatch. In the
fake host a fixed lookup recognizes just the synthetic authority ending in
0002 at revision 1 and permits observe. The request cannot populate that lookup.

The adapter returns an [offer](schema/offer.json) before dispatch. Both envelopes
use JSON Schema 2020-12 and exact version 0. Reject malformed or incompatible
input and retain original bytes. Required capability names use request order.
Report the first missing guarantee in unsupported.detail. An adapter unable to
guarantee a capability omits it. Dispatch requires the offered effect to match
the request and fit the current grant. The host must validate and enforce real
guarantees at the effect boundary. Free text cannot satisfy a guarantee.

The fake adapter's clock advances one step per trace entry. Each step is a
barrier before the next observation. An effect records one observation per
operation revision, including on replay. Disconnect suspends delivery. Recover
restores the same exchange and its replay state. Completion requires the
observation followed by matching terminal evidence while connected. Missing or
stale evidence leaves completion unknown. Cancel and revoke fence subsequent
effects, preserve previous observations and terminate the simulation. Cancel
represents confirmed cancellation in this fixture. Real adapters need evidence
of termination before reporting that outcome.

Each fixture declares the exact reason, effect count and missing capability
(or null). JSON input is embedded read-only, with a 64 KiB suite limit, the
parser's default recursion limit, at most 64 steps per exchange and at most
one simulated effect. Schema bounds apply to text and lists. This development
tool takes trusted checkout files at build time. Production ingestion, actor
authentication, OS enforcement and provider transport remain downstream work.

| Criterion | Fixture evidence |
| --- | --- |
| AC-01 | completed carries precise instructions, delegated choice and bounded observation |
| AC-02 | omitted names the missing offline guarantee with zero effects |
| AC-03 | widened-request, widened-offer, unresolved-authority and revoked deny effects |
| AC-04 | future, malformed and omitted distinguish version, shape and capability failures |
| AC-05 | best-effort and widened-offer reject silent changes to guarantees and scope |
| AC-06 | completed replays an observation across a trace with disconnect/recovery, disconnected and stale evidence traces retain unknown, cancelled fences further work |

Run the following with Rust 1.100.1 from the repository root. The standalone
checker reuses FMT-01's locked registry dependencies and disables jsonschema's
default features. Its runtime has no provider, network or filesystem input.

~~~sh
cargo fmt --manifest-path tools/execution-fixtures/Cargo.toml --check
cargo clippy --manifest-path tools/execution-fixtures/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path tools/execution-fixtures/Cargo.toml --locked
cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --
cargo run --manifest-path tools/factory/Cargo.toml --locked -- validate-roadmap
~~~
