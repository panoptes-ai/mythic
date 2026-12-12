# Local authority v0

The workspace user [accepted](conductor://workspace?id=1a3f4eec-544e-4b8d-b6a5-7f86c757a40f&session=75ef229c-7e59-47c3-a940-6fd91068467f)
[SEC-01](../../../alpha/features/SEC-01.md) v0 at
`66f93e53d9ba428ec6c6cdd971c312f0b4fa7017` on baseline
`899d5d1e94ed35f980b24e8950c48fcc115bd7ab`. [Policy](policy.json) and
[synthetic cases](../../../../fixtures/mythic-authority/v0/cases.json)
describe a host decision. Neither file grants permission. This contract leaves
[FMT-02 v0](../../mythic-execution/v0/README.md) unchanged.

## What the operator can tell before launch

For the `observe` case, operation …0001 revision 1 can inspect the supplied
graph once, offline, in the simulation. The adopted grant …0002 revision 1
permits only that observation. The user permits reading, replacing and running
the analyzer. The project excludes replacement and the task also excludes the
analyzer. No other files, children, network traffic, credentials or integration
actions are in scope.

The same request in `native` mode is **blocked on both platforms**. The adapter
offers offline operation, but the host lacks evidence it can enforce the
restrictions. Quieting notifications changes neither result.

A preview binds the operation and requested authority references to the current
actor, settings revisions, target, request, offer, platform and mode. Show the
requested effect, each limiting layer, effective scope, required guarantees,
enforcing components, limitations and first blocking reason. Keep safe labels
and references in diagnostics. Omit raw commands, paths, payloads and secrets.
A denial identifies the layer to revisit. For unsupported restrictions, choose
a verified mode or explicitly adopt a revised policy and re-evaluate the work.
Never switch modes, relax a ceiling or retry with fewer guarantees automatically.

## Who decides

Trust the local operator, authenticated host policy store, decision and effect
brokers, and the OS enforcing their boundaries. Only explicit adoption through
that trusted channel can change settings. Project settings are bound to the
project identity outside the checkout. Validate actor, adoption basis, exact
provenance and any delegation chain against current scope and lifetime.
Missing, conflicting, expired, superseded or unverifiable links confer nothing.

Treat the checkout, imported records, provider, adapter claims, tool output
and model text as untrusted. Even a well-formed acceptance record needs local
resolution. Instructions, delegated choices, notification preferences and
silence cannot supply permissions or guarantees. The host selects the mode
and loads its own reviewed policy. It never reads these examples as settings.
Mythic cannot control a compromised OS or operator, independent processes
outside the boundary, or provider retention, inference and remote actions
after disclosure.

## Decision procedure

Use the first matching row of `precedence` in policy.json. Stop on failure.
All five domains require coverage, including prohibitions on unrequested
effects. Apply this procedure before dispatch and at each effect.

1. **Validate.** Bind one exchange to one operation revision. Validate both
   [request](../../mythic-execution/v0/schema/request.json) and
   [offer](../../mythic-execution/v0/schema/offer.json) with FMT-02. Preserve
   its version and shape errors and suppress dispatch. Reject ambiguous,
   missing or unknown policy inputs. Each layer is a finite set of exact
   permissions. An empty set denies everything. Reject empty needs, duplicate
   keys, unknown permissions and missing layers. There are no wildcards.
2. **Resolve.** Reject revocation first, then any failure to resolve the exact
   authority ID and revision as currently adopted. Never substitute the latest
   revision. Bind the target to the approved object. Reject traversal, links,
   substitutions and uncertain identity as `unsafe-target`.
3. **Intersect.** The host identifies every needed action and resource from
   the bound operation, including indirect effects. An incomplete plan is
   invalid. Only the request's effect can request a change. Check that effect
   against the grant, then require *every* need to be present in each layer
   in table order. Report the first excluding layer. No partial execution.
   A permission names one specific action on a bound resource. For example,
   signing for one purpose grants neither secret bytes nor publication.
4. **Compare.** The offer must match the request effect. The plan must also
   fit that effect. In this vocabulary any modifying action requires `modify`.
   Report the first required guarantee absent from the offer in request order
   as `missing-guarantee` with its name in `detail`.
5. **Check enforcement.** Require independent support for every guarantee
   and scope restriction. Unknown guarantees, conflicting needs (such as a
   transmission under `offline`), absent controls or a class mismatch yield
   `insufficient-enforcement`. Only `satisfied` releases the
   exact needs to that mode. Any other result releases an empty scope.

A preview is never a reusable permit. After waits, recovery or a change of
owner, rebind and recheck before proceeding. Serialize the final check and
effect admission with revocation using the same trusted owner and policy
revision. Reject stale work and require a fresh preview for changed inputs.
If the broker cannot close the gap between check and use, block. Fence
subsequent effects on cancellation or revocation, preserve previous evidence
and report uncertain in-flight outcomes as unknown. Replays cannot duplicate
an observation. Compensation needs a fresh operation and grant.

## Enforcement evidence

`enforced` requires verified coverage outside agent discretion for the exact
platform, build, configuration, harness and descendants. `unproven` means
evidence is missing. `advisory` means compliance depends on instructions.
Neither satisfies a mandatory restriction. `simulated` applies only to the
fake host's bounded observation of supplied data. It can never authorize OS
or provider activity.

The following are candidates for verification. No native profile has passed.
The OS sources describe primitives. The host must separately prove the limits
in the last column for each supported mode.

| Domain | macOS candidate | Linux candidate | Required boundary and remaining evidence |
| --- | --- | --- | --- |
| Filesystem | [App Sandbox](https://developer.apple.com/documentation/xcode/configuring-the-macos-app-sandbox) and file broker | [openat2](https://man7.org/linux/man-pages/man2/openat2.2.html) beneath a pinned directory without symlinks and [Landlock](https://docs.kernel.org/userspace-api/landlock.html) | Broker checks object identity and uses the same handle. Test replacement races, aliases and inherited handles. A worktree alone provides no confinement. |
| Command | [Sandboxed helper and inheritance](https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html) | Launcher with [Landlock](https://docs.kernel.org/userspace-api/landlock.html) before untrusted execution | Pin executable, arguments, directory, environment and limits. Verify child restrictions, handle closure and termination across the process tree. Check actual entitlements or available kernel ABI. |
| Network | [Sandbox network entitlements](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.network.client) | Isolated [network namespace](https://man7.org/linux/man-pages/man7/network_namespaces.7.html) | Egress broker controls destination and payload. Prove offline includes existing connections, helpers and indirect IPC. Block remote inference when offline. |
| Secret | [Keychain access controls](https://developer.apple.com/documentation/security/access-control-lists) | [Secret Service](https://specifications.freedesktop.org/secret-service/latest/) where available | Broker authorizes one adapter, purpose and opaque reference. Verify isolation from other clients, children and diagnostics. Storage alone cannot establish this. |
| Integration | Host integration broker | Host integration broker | Bind service, account, resource, action and expected revision. Verify all routes use the broker and recheck before submission. Local controls cannot undo a remote commit. |

Filter provider-bound sources and derived summaries before transmission.
If the harness can independently collect or send context, access credentials
or invoke tools beyond these controls, required isolation is unsupported.

## Reproducing the review

From the repository root, run the following commands.

```sh
cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --
jq -e 'type == "object" or type == "array"' docs/spec/mythic-authority/v0/policy.json
jq -e 'type == "object" or type == "array"' fixtures/mythic-authority/v0/cases.json
```

The Rust checker covers only the 13 [execution traces](../../../../fixtures/mythic-execution/v0/traces.json).
For the policy walkthrough, evaluate each case against both platform profiles.
Replace top-level defaults with `input` values, including empty arrays and null.
Use the named trace's request and offer, ignoring its expected outcome. Treat
`grant` as the fake host's sole lookup entry and `adoption` as its current
status. Each case is a separate synthetic exchange. The settings, `needs`
and target observations stand in for host state bound to that exchange.
Only `supplied-graph` matches. Never open a path or execute an action.
For `before_effect`, replace those fields in the launch input and evaluate
again against `expected_at_effect`.

Compare the resolved revision (null until successful resolution, ID from
the request), released scope, mode class, result, reason and optional detail
with the expected object. Class describes available controls even on denial.
All native domains currently have the same class. Both platforms therefore
share one expectation per case.

On macOS arm64 with Rust 1.100.1, all 13 execution traces passed and both
JSON files parsed. Independent comparison matched all 22 previews and two
effect rechecks per profile, covering all 12 decision rows. These are
fixture results. No sandbox, credential store or provider was exercised.

| Criterion | Review evidence |
| --- | --- |
| AC-01 | `observe` and the three ceiling cases show which layer limits the task. |
| AC-02 | `observe`, `instruction-only` and `native` distinguish simulation, advice and missing proof. |
| AC-03 | `omitted` reports offline. Both insufficient modes block even with a matching offer. |
| AC-04 | `forged-settings` and `repository-approval` cannot grant access. Traversal, symlink and child cases release nothing. |
| AC-05 | `quiet` equals `observe`. Missing settings fail closed. The queued project change blocks at the effect. |
| AC-06 | The platform table identifies each broker, provider limit and outstanding test. |

In FMT-02, `unresolved-authority` names …0004, outside the lookup.
`widened-offer` proposes modification for observation. Both deny dispatch.
In `revoked`, revocation precedes the first effect and terminates the trace.
All three have zero effects.

The policy and cases are inputs to
SEC-02 (native boundaries), SEC-03 (decision evidence), CFG-02 (settings),
SEC-04 (credential broker), SEC-06 (egress) and RUN-06 (queued rechecks).
This discovery supplies no implementation or platform certification.
