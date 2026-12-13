# Provider-owned credentials

[SEC-04](../../docs/alpha/features/SEC-04.md) · [Issue #62](https://github.com/panoptes-ai/mythic/issues/62)

This headless library brokers one provider-managed login per connection.
The provider owns sign-in, storage, refresh and logout. Mythic owns a
short-lived binding and receives only a classified observation. There is
no secret getter, local token cache, plaintext fallback or provider adapter.
The crate uses safe Rust and the standard library only.

## Host contract

The trusted host owns [`Broker`](src/lib.rs), the policy resolver, the
provider bridge and all tickets. An adapter, repository, exported record
or provider message cannot choose these components. Authenticate the
adapter channel outside this crate. Give each channel a distinct `Adapter`
identity and disconnect it when ownership ends.

1. Call `Broker::connect` with that identity, a fresh non-secret host number,
   one purpose, a trusted `Policy` and a `ProviderLogin` bound to the intended
   provider and account. The returned `CredentialRef` has process-local identity.
   Even an identical public number cannot recreate it.
2. Bind an increasing `Exchange` number to one validated [v0 exchange](../../docs/spec/mythic-execution/v0/README.md)
   including the exact operation and authority revisions, actor, request and
   offer. Keep this mapping private. Replays retain their number. Never wrap,
   recycle or accept numbers from provider output.
3. Call `preview` before queueing. The resolver checks the current adoption,
   all ceilings and guarantees under [SEC-01](../../docs/spec/mythic-authority/v0/README.md).
   Preserve its first denial. Supply `Isolation::Unproven` for unknown,
   advisory or simulated controls. Only verified coverage for the exact
   effect permits `Enforced`. Change the generation on every relevant change,
   including revocation followed by restoration. Never reuse a generation.
4. Serialize policy updates, removal and `start` on the same host owner.
   Present the current caller again. The broker checks the live binding,
   exchange order and policy generation immediately before `begin`.
   This synchronous step must admit the effect without blocking. If a
   backend could defer credential use past that check, change accounts or
   act independently, keep the profile unproven.
5. Await the response outside the owner. Only the wait for an already
   admitted result can run there. Return the observation to `finish` for
   revalidation. A newer admission supersedes older replies on this binding.
   The broker tracks just the latest number. Losing a reply never makes
   replay safe. Dropping the wait cannot prove cancellation or undo an effect.

Each connection has constant broker state. The host must bound queued previews,
outstanding work, timeouts and raw diagnostic capture. Neither a preview nor a
login observation permits dispatch, egress or another credential use. This
boundary assumes trusted implementations and cannot confine a process or
verify claims from an arbitrary backend.

## Recovery and removal

| Observation | Host action |
| --- | --- |
| Authenticated | Record the observation for this exchange only. Recheck scope before the next effect. |
| Signed out or confirmed expired | Ask the operator to sign in with the provider. Require a fresh exchange. |
| Locked or unavailable | Unlock or restore the provider store, then request a fresh check. Never switch methods automatically. |
| Unknown | Preserve uncertainty. Inspect installation or service state without replaying the operation. A generic error cannot establish expiry. |
| Revoked, stale or unsupported | Discard the result. Resolve authority and isolation again before considering new work. |

`disconnect` permanently drops the local binding, including the policy and
backend handles. It invalidates outstanding previews and observations. Copies
of an inert reference and historical non-secret records may remain. External
sign-in remains with the provider. Use the provider's own logout to end it.
Reconnection needs a fresh binding. There is no durable Mythic-owned secret
to erase or restore after restart.

## Disclosure boundary

Only [`Record`](src/report.rs) goes into shared history. It contains a public
number and login status. Only use host-issued numbers unrelated to credentials.
Reduce provider errors, environment output and crash data to `Diagnostic`
at ingress, before formatting, tracing, persistence or export. It discards
the entire byte slice without parsing, copying or hashing. Rejections expose
fixed codes. The host must keep raw buffers out of other sinks. This library
cannot sanitize external logs, OS dumps or provider storage.

## Evidence

Baseline `3db9e78f0142a322fac13dcfd8a58fd899603110`. Tested source and
test trees are `7490650b703f3e86e210e49a3508933860e220b1` and
`8273a0143ffd1cca00a557c39e219da9905aec61`. Run from the repository root
with Rust 1.100.1.

```sh
cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --
m=crates/mythic-credentials/Cargo.toml
cargo fmt --manifest-path "$m" --all --check
cargo clippy --manifest-path "$m" --locked --all-features --all-targets -- -D warnings
cargo test --manifest-path "$m" --locked --all-features
```

On macOS 27.2.1 arm64, formatting, Clippy and all 13 simulated execution
traces passed. All 14 [lifecycle tests](tests/lifecycle.rs) and the doctest
passed on that host and on Linux arm64 (Debian 13.8, LinuxKit 7.0.14,
offline Rust 1.100.1 container). The tests use two synthetic adapter identities,
disposable fake stores and deterministic suspension between polls.

| Criterion | Evidence within this boundary |
| --- | --- |
| AC-01 | Bound authentication succeeded. A different caller, purpose, reference or unverified profile could not contact the store. The [secret-use](../../fixtures/mythic-authority/v0/cases.json) decision yielded `outside-grant` with zero calls. |
| AC-02 | Removal released the fake backend handle and invalidated queued and pending work. Provider sign-in survived. A replacement refused the old reply. |
| AC-03 | The exact shared output was `reference=7 login=authenticated`. The number alone cannot recover a live reference. |
| AC-04 | Locked, unavailable, expired, signed-out and unknown cases returned distinct observations with one call each. Explicit recovery succeeded on a fresh exchange. |
| AC-05 | Seeded multiline errors, environment bytes and binary crash data yielded only fixed categories. The marker was absent from record, rejection and diagnostic formatting and both test logs. |
| AC-06 | The bridge admits a purpose-bound operation and returns only a login classification. No account, credential store, CLI or network access is implemented. |
| AC-07 | The fake provider owns the synthetic marker. Tests cover revocation during a wait, changed policy, replay after a lost reply and late success following expiry. |

### Backend evidence and successors

[CDX-01](../../docs/research/providers/codex/README.md) observed one Codex CLI
0.177.3 turn using ChatGPT sign-in on macOS arm64. The [redacted observation](../../fixtures/providers/codex/compatibility.json)
leaves live expiry classification, full isolation, outbound payload and remote
termination unknown. It establishes neither broker integration nor Linux or
Claude access. No live account or real store was used here. No production
profile is certified.

CDX-02 and CLD-02 need independently verified channel, account and effect
boundaries for their own harnesses. SEC-06 must enforce exclusions before
transmission, including derived output and diagnostics. All three must keep
unsupported profiles closed. This crate grants no provider or export access.
