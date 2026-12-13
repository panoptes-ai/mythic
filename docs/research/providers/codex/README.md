# Codex CLI compatibility

[CDX-01](../../../alpha/features/CDX-01.md) · 2026-12-13 ·
[Redacted fixture](../../../../fixtures/providers/codex/compatibility.json)

**ChatGPT sign-in worked for one local turn.** [Codex CLI 0.177.3][release]
returned exactly `MYTHIC_OK` in 2.061 seconds on macOS arm64. The CLI
reported no tool actions and the empty working directory stayed empty.
The operator explicitly waived the disposable guest for this test and
approved one OpenAI request with the synthetic prompt, normal CLI context
and potential usage charges. This exception grants no future permission.

## Access and recovery

The [authentication guide][auth] documents browser sign-in with `codex login`.
[Non-interactive execution][exec] can reuse that login. Check the operator's
actual workspace access and usage terms. A plan name or cached login alone
cannot establish entitlement. API keys use separate Platform billing and are
outside this profile. Never switch methods automatically, import a host login,
read credential storage or request a token. Leave sign-in and refresh to Codex.

Check the trusted executable first, then the sign-in method in the approved
environment. The pinned [login implementation][login] can exit 1 both for absent
credentials and for a status check error. It can also print sensitive details.
Keep only the classification, never raw status text.

| Preflight observation | Next step before any task |
| --- | --- |
| Version differs from 0.177.3 | Stop for compatibility review. Signing in again cannot resolve this. |
| Confirmed missing login or provider-confirmed expiry requiring reauthentication on 0.177.3 | Ask the operator to sign in through Codex. Recheck policy and access. |
| Different method or known workspace restriction | Stop and review the access requirement with the operator. |
| Unknown version, status error, generic failure or ambiguous expiry | Keep the cause unknown. Check installation or service status without replaying work. |
| Expected version and ChatGPT method | Continue isolation and authorization checks. No permission to dispatch yet. |

These are recovery decisions. The [event format][events] carries error text
and does not establish a reliable expiry code. Never infer expiry from model
output, a generic failure or exit status alone.

## Capability map

Use [execution v0](../../../spec/mythic-execution/v0/README.md) and
[local authority v0](../../../spec/mythic-authority/v0/README.md).
Only the simulation offers `observe` with `guaranteed: []`. Even an empty
`required` list leaves all host restrictions in force.

| Boundary | Documented behavior and Mythic limit |
| --- | --- |
| Request and offer | The CLI takes a prompt. It does not negotiate v0. Validate both envelopes locally. Keep the objective, constraints, expected result, delegated choice and references local for this test. Only the fixed instruction may enter stdin. Text never grants authority. |
| Scope and guarantees | Resolve the exact adopted grant at each effect. Deny unresolved authority, `modify` or an effect mismatch. Return `unsupported` with the first missing name in request order. For `offline`, stop before any provider contact, with zero effects. Compensation requires a new operation and grant. |
| Correlation | Bind one private process stream to one operation ID and revision. Associate `thread.started` with that exchange. Scope item IDs to it. Later events lack a Mythic operation reference. Reject mixed, missing or conflicting bindings. Count a replayed observation once. |
| Tools and approvals | [Item events][events] can report commands, file changes, MCP calls, agent calls and web searches. Reports arrive too late to prevent effects. [Exec][runtime] rejects interactive command, file and permission approval requests. This leaves already permitted actions possible. No interactive approval bridge or tool-free guarantee. |
| Context | [Instructions][instructions] can load automatically. The [read-only sandbox][cli] still allows commands. Ephemeral mode limits session persistence. Neither establishes a complete outbound payload inventory. Block tasks requiring visibility the host cannot verify. |
| Completion | Require one bound `turn.started`, a final `item.completed` agent message matching the expected text, `turn.completed`, successful exit and independent checks below. Only the host can attest the requested evidence ID and revision after observation. Absent, stale or unverifiable evidence leaves completion unknown. |
| Failure and recovery | Record `turn.failed` or `error` as failure evidence. Truncation, malformed events, disconnect or lost state cannot prove success or that nothing happened. [Resume][exec] can continue saved sessions with inherited permissions. No durable replay or safe resume for this ephemeral test. Never retry automatically. |
| Cancellation and revocation | Fence new effects immediately and preserve prior observations. [Exec][runtime] attempts a turn interrupt on SIGINT or SIGTERM. The [JSONL processor][processor] can shut down on interruption without a cancellation event. Require independent termination of the process tree before reporting cancellation. Keep unresolved in-flight work unknown. Revocation cannot retrieve data already sent or prove remote work stopped. |

## Reproduce the offline checks

Mythic baseline `467b5357d94a93b3ed2071eac14ed48c82991cda`. Compared with
[accepted FMT-02](https://github.com/panoptes-ai/mythic/commit/ad2821465d94cd31c8dca3b56280ba43f8b312d6),
only acceptance annotations changed in the specification. Schemas, traces
and checker are unchanged. Checks ran on macOS 27.2.1 arm64 with Rust 1.100.1.

From the repository root with locked dependencies cached, run

```sh
cargo run --manifest-path tools/execution-fixtures/Cargo.toml --locked --
cargo build --manifest-path tools/mythic-inspect/Cargo.toml --offline --locked
f=fixtures/providers/codex/compatibility.json
bin=tools/mythic-inspect/target/debug/mythic-inspect
jq '.simulated.exchange.request' "$f" | "$bin" request --json -
jq '.simulated.exchange.offer' "$f" | "$bin" offer --json -
```

All 13 original [traces](../../../../fixtures/mythic-execution/v0/traces.json)
passed. Both envelopes returned `valid: true`. The three unresolved references
are expected without a record batch. The checker embeds its original traces
and the inspector checks shape only.

In a separate scratch copy, the unchanged Rust checker matched all seven
simulated outcomes. To repeat, replace the `completed` trace with
`simulated.exchange`. Copy that exchange into each slot below, replacing
`steps`, `expected` and, where supplied, `request.required` from the named
variant. Rerun the first command in that copy. Leave the original suite intact.

| Trace slot | Variant | Expected outcome |
| --- | --- | --- |
| `completed` | Base exchange | One observation even on replay |
| `omitted` | `offline` | Unsupported before dispatch |
| `disconnect` | `disconnect` | Observation retained, completion unknown |
| `stale-evidence` | `stale-evidence` | Revision 2 cannot satisfy revision 1 |
| `recovered` | `unconfirmed-interrupt` | Unknown until termination is confirmed |
| `cancelled` | `confirmed-cancel` | Cancelled before observation |
| `revoked` | `revocation` | Revoked before observation |

Only confirmed termination supplies a `cancel` step. The event list is a
projection for the success case, omitting usage and other payloads. Review
it against the pinned event format and compare the simulated preflight cases
with the recovery table. Neither is input to the fake host.

## How the smoke test ran

For any repeat, follow the [handoff](../../../alpha/features/CDX-01.md)
and get fresh approval for destination, payload and cost. The following
records the one authorized native run. No Linux or guest run was performed.

1. Start in an empty directory outside Git with a temporary home and
   temporary logs, database and scratch space. Clear the environment and
   set only `HOME`, `CODEX_HOME`, `TMPDIR` and a system `PATH`. Use a macOS
   sandbox profile to deny other executables and access to the user's home
   apart from directory metadata and the CLI store. Deny access to a test
   marker, personal skills, plugins, memories and global instruction files.
   Separate probes confirmed denials for the marker, the repository README
   and a different executable.
2. Use the [exec options][args] below. First point a login-free custom
   Responses provider at a loopback receiver with external networking
   blocked and a fresh CLI home. The receiver saw exactly one user message
   matching the prompt, no authorization header, no advertised tools and no
   match for the marker or selected project strings. It intentionally
   returned HTTP 400 to stop the dry run. This checks literal matches only.
3. For the live run, use the built-in OpenAI provider and the operator's
   existing CLI home. Recheck `codex --version` and `codex login status`
   with external networking blocked. These confirmed 0.177.3 and ChatGPT.
   Recheck authorization and the empty directory, then send only
   `Reply with exactly MYTHIC_OK` via stdin and close it.
4. Supervise one invocation for at most 60 seconds and 1 MiB combined
   output. Parse bounded JSONL, discard stderr and keep only allowlisted
   outcomes. The stream showed one thread, one turn, one matching completed
   message and turn completion. The CLI warned that `skip_host_skill_discovery`
   is experimental. Exit was 0 and the process group was gone. Remove the
   temporary data after checking the work directory.

The [model][models] requested was `gpt-6-luna`. The common arguments were

```text
exec --json --ephemeral --sandbox read-only --skip-git-repo-check
--ignore-user-config --strict-config -m gpt-6-luna
--enable skip_host_skill_discovery
--disable hooks --disable shell_tool --disable shell_snapshot
--disable unified_exec --disable plugins --disable apps --disable browser_use
--disable computer_use --disable memories --disable multi_agent
--disable image_generation -
```

Before the final dash, pass each of these [settings][settings] using `-c`.
Set `approval_policy="never"`, `web_search="disabled"`, `history.persistence="none"`,
`project_doc_max_bytes=0` and `mcp_servers={}`. Set `skills.include_instructions`,
`skills.bundled.enabled`, `include_environment_context`, `analytics.enabled`
and `feedback.enabled` to false. Set `log_dir` and `sqlite_home` to temporary
absolute paths.

**Limits.** The live route used a different provider configuration from the
receiver. We did not independently restrict live destinations to an endpoint
allowlist, inspect the live payload, exclude all derived content or verify
every possible tool action. The CLI could access its own store. Preserve
these gaps when negotiating guarantees. A successful reply proves access
only for the tested mode.

## Acceptance and handoff

| Criterion | Evidence as of 2026-12-13 |
| --- | --- |
| AC-01 | One authorized native turn returned the exact text. The original guest procedure remains untested. |
| AC-02 | Capability map and simulated exchange cover v0, including refusal of offline work. |
| AC-03 | Simulated version mismatch, confirmed expiry and ambiguous failure have distinct recovery paths. No live expiry signal verified. |
| AC-04 | The CLI reused its own sign-in. No credential extraction, transfer or API-key fallback. |
| AC-05 | [Release][release], version check and sanitized fixture identify CLI 0.177.3 with ChatGPT sign-in. |
| AC-06 | Tool prevention, context visibility, revocation, resume and termination limits recorded above. |

[CDX-02](../../../alpha/features/CDX-02.md) remains blocked pending this
study's acceptance, RUN-03 through RUN-06 and SEC-04
through SEC-06. Hand off the accepted map and fixture at an immutable revision
before adapter work. No adapter or contract change is proposed here.

[release]: https://github.com/openai/codex/releases/tag/rust-v0.177.3
[auth]: https://developers.openai.com/codex/auth/
[exec]: https://developers.openai.com/codex/noninteractive/
[cli]: https://developers.openai.com/codex/cli/reference/
[models]: https://developers.openai.com/codex/models/
[settings]: https://github.com/openai/codex/blob/58a34cdec07973026e933ce8ee6d436df11d22b9/codex-rs/core/config.schema.json
[instructions]: https://developers.openai.com/codex/guides/agents-md/
[login]: https://github.com/openai/codex/blob/58a34cdec07973026e933ce8ee6d436df11d22b9/codex-rs/cli/src/login.rs#L572-L641
[args]: https://github.com/openai/codex/blob/58a34cdec07973026e933ce8ee6d436df11d22b9/codex-rs/exec/src/cli.rs
[events]: https://github.com/openai/codex/blob/58a34cdec07973026e933ce8ee6d436df11d22b9/codex-rs/exec/src/exec_events.rs
[runtime]: https://github.com/openai/codex/blob/58a34cdec07973026e933ce8ee6d436df11d22b9/codex-rs/exec/src/lib.rs
[processor]: https://github.com/openai/codex/blob/58a34cdec07973026e933ce8ee6d436df11d22b9/codex-rs/exec/src/event_processor_with_jsonl_output.rs#L552-L611
