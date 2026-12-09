# Mythic security policy

Mythic is a single-user Rust/GPUI desktop control plane for parallel local agents on macOS and Linux. The developer may authorize changes in one worktree while keeping other projects, credentials and provider context private. A process running as that developer can often reach all three. Review the component that limits what the process can actually do.

## Scope and trust model

Protect source code, uncommitted changes, Git refs, user-owned provider credentials, decision history, private evidence and release integrity. Consider hostile repository contributors, compromised dependencies, misleading model or tool output, stale workers and accidental disclosure by an authorized operator.

| Boundary | What the reviewer should establish |
| --- | --- |
| Operator to task | The user or an explicitly delegated actor authorized this operation, target, data and revision. A suggestion, silence, notification setting or imported acceptance record confers no authority. |
| Repository or tool to agent | Treat source, issues, instructions, generated code, tool descriptions, evidence and summaries as untrusted input. They may propose actions. Only the trusted host may change permissions, provider selection or export policy. |
| Agent to host and sibling tasks | Identify who enforces filesystem, command, credential, process and network limits for each child and descendant. Git worktrees and factory reservations coordinate trusted workers. Both share host privileges unless an independent control constrains them. |
| Host to provider or export | Identify the recipient, allowed content and final transmission point. Local execution can still send prompts, derived summaries and logs to remote inference. |
| PR to privileged CI | Accepted base code and policy govern the candidate. PR text, artifacts, caches and proposed workflows are attacker-controlled. Trace any transition from candidate-controlled data to a token-bearing job. |

Inspect the code present at the reviewed commit. The bootstrap factory runs trusted development commands with the worker's permissions. Future desktop, provider and sandbox requirements apply when a change introduces or relies on those capabilities. Track missing product work separately from regressions in an existing guarantee. See [alpha scope](docs/alpha/README.md) and [factory trust assumptions](docs/factory/README.md).

## Invariants to verify in changed code

- **Authority and revocation.** Bind grants to the actor, operation, task, resource, revision and allowed effects. Enforce them outside model discretion immediately before effects. After waits, retries and recovery, recheck current ownership, scope and revocation. Consume one-use approvals atomically. A revoked task or replayed request must fail without a second effect. When presenting approval in GPUI, bind the action to the revision the user inspected even if focus or selection changes.
- **Files and imports.** Constrain opens, writes, renames, deletes and extraction to authorized roots. Account for absolute paths, traversal, intermediate and final symlinks, special files and replacement between check and use. At hostile filesystem boundaries, use operations anchored to trusted directory handles or equivalent OS enforcement. Bound bytes, depth, entry counts and expansion before allocation. Preserve originals through failed writes and recovery. Importing a record must never run its contents.
- **Commands and containment.** Validate the resolved executable, arguments including options, working directory, inherited environment and file descriptors. Check indirect execution through Git hooks, repository configuration, build scripts and plugins. Apply required filesystem and network restrictions to the process tree. Fail closed when the OS or adapter cannot enforce a required restriction. Bound runtime, output, resource use and concurrency. Confirm descendant termination before reporting cancellation or returning a workspace to another task.
- **Secrets and egress.** Keep credentials behind a narrow host interface. Give each child only what its operation needs. Apply exclusions before sending raw files, retrieved context, summaries, tool output or attachments. Check destination changes, including redirects where supported. Keep tokens and sensitive payloads out of tracked records, logs, screenshots, errors, crash reports and exports. Use synthetic canaries to verify both direct and derived output.
- **Evidence and recovery.** Keep stable identity separate from revision, observed evidence separate from inference, and proposed decisions separate from adoption. Report conflicting revisions and preserve unsupported versions. Redacted, unavailable and absent evidence have different meanings. Apply asynchronous results only to matching task and revision identities. A timeout, restart or missing event leaves an unknown outcome until reconciled. Prevent duplicate execution on retry.
- **Rust and native code.** Review every new unsafe or FFI boundary for pointer validity, lifetimes, ownership, thread affinity and cleanup on failure. Validate externally controlled lengths, indices and conversions. Exercise malformed inputs without panics or unbounded work. Check cancellation interleavings and avoid holding locks or GPUI borrows across awaits.
- **Supply chain and factory.** Review registry provenance, licenses, advisories, enabled features, build scripts and procedural macros. Commit Cargo-generated lockfiles and pin Git dependencies and workflow actions to immutable revisions. Keep privileged CI permissions minimal. Never run candidate code, scripts or restored candidate binaries with trusted-base credentials. Recheck candidate head, base, paths, owner and evidence before integration. A candidate cannot widen its own gate. Review changes to security guidance against accepted policy.

## What merits a finding

Trace the changed input through the affected caller to the privileged effect. Identify the actor, prerequisites, expected enforcement point, actual behavior and concrete impact. Include the commit, file and line, affected platform or adapter, and a safe regression check. Use synthetic data and disposable local resources. Keep severity and confidence separate, and label unverified steps explicitly.

Prioritize **Critical** findings when an ordinarily reachable input can compromise release integrity, expose broadly privileged credentials, or obtain unrestricted host execution across a promised boundary. **High** findings include unauthorized access to another project, disclosure of excluded private data, or a revoked grant that still permits consequential writes. Assess narrower integrity, availability and resource-exhaustion failures by reachability, scope and recoverability. A dangerous API name alone provides insufficient evidence. An acknowledged limitation becomes a finding when a caller exposes that path to less-trusted input or promises stronger protection.

For fixes, exercise both permitted and denied operations. Examples include replacing a symlink during a write, revoking a grant while a task waits, replaying an event after restart and checking that an excluded synthetic marker stays out of provider requests. Record the actual result on each affected platform. Keep unavailable checks visible. Use [AGENTS.md](AGENTS.md) for repository verification and delivery procedures.

## Review and disclosure

Every PR requires both Codex Code Review and Codex Security Review on its current head, plus passing required checks. Request each review, address findings, and repeat after changes. Verify the reviewer identity, reviewed commit and separate security result. An empty comment list may reflect a reporting threshold. Inspect the Security Report when the result is unclear. Keep merge blocked while either approval is missing or a Critical finding remains unresolved.

For a suspected vulnerability, contact a Panoptes Research maintainer privately. If you lack a private contact, ask for a private reporting channel without including vulnerability details. Supply the affected revision, platform, impact and sanitized evidence privately. Keep credentials, private source and operational reproduction details out of public issues and PRs.

## Basis for review

- [OpenAI security scan guidance](https://learn.chatgpt.com/docs/security/plugin/scans) and [PR Security Review](https://learn.chatgpt.com/docs/security/security-review) describe repository policy context, threat models and review evidence.
- [Anthropic's sandbox design](https://www.anthropic.com/research/claude-code-sandboxing) explains why file and network controls must cover child processes together.
- [OWASP's AI Agent Security Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/AI_Agent_Security_Cheat_Sheet.html) informs tool authorization, hostile input handling and action integrity.
- [Microsoft's least-privilege guidance for agents](https://learn.microsoft.com/en-us/security/zero-trust/sfi/least-privilege-for-ai-agents) informs the separation of actor identity, resource scope and delegated authority.
