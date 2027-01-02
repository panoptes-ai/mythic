# Mythic bootstrap factory

This repository tool coordinates trusted agents building the alpha. It is not the
Mythic runtime, a sandbox, or the proposed `.mythic` portable format. It borrows
Panoptes Web's atomic ownership and deliberate integration model, adds explicit
Ready handoffs, concrete path checks, and evidence-aware completion, and leaves
the alpha's Rust and format discovery tickets intact.

## Status and activation

The implementation and tests are ready for review. Live pickup intentionally reads
policy and handoffs from remote **main**, never the worker's proposed changes.
Until this tooling and the alpha planning baseline merge, pickup fails closed.
No task is claimed merely by installing the tooling. No agents are launched.

Activate after review:

1. Merge this tooling and its planning baseline through the repository's normal
   review process. The initial rollout cannot validate itself with an already
   installed factory gate; use the tests and review for this first merge.
2. Require `factory/integration` and the Factory tests `test` job for subsequent
   merges. Require current-main branches and restrict bypasses. Protect
   `factory/coordination` against deletion/force-push while allowing ordinary
   fast-forward writes. Confirm these settings actually work; shipping YAML does
   not install branch rules.
3. Supply Git, Rust 1.100.1 (verified toolchain), authenticated `gh` with repository write and Project
   read access (write for synchronization), and a clean independent branch/worktree per worker. Feature
   tooling (Rust, GPUI dependencies, schema validator dependencies) comes from
   that feature's handoff. Do not copy credentials into notes or evidence.
4. Read `cargo run --manifest-path tools/factory/Cargo.toml --locked -- status`.
   Each registered scope in [the policy](policy.json) still requires a reviewed
   Ready handoff and live Ready status. Prepare later scopes in reviewed policy
   changes after accepted predecessor handoffs land.

Factory CI runs on Linux to keep bootstrap costs down. DSK-01 will add macOS CI
with the GPUI desktop host; the product still targets macOS and Linux. A local
pass is not evidence that CI, platform-specific alpha checks or branch rules passed.

## Desktop inspection

[DSK-02](../alpha/features/DSK-02.md) reserves the core and desktop sources
and tests, desktop manifest, workspace lockfile and desktop guide. The
inspection writer conflicts with readers and writers of the foundation.
It can share the evaluation protocol with UX-08. Read the recorded SEC-05
source and assertions as fixed data. The desktop checks neither invoke
process helpers nor change the toolchain, GPUI pins or startup workflow.

The approved [Workbench revision 5](../alpha/features/DSK-02.md#approved-experience)
supersedes `agent-review` revision 3. Run the native
interaction and burst checks in the handoff separately from the automated
workspace checks. Reserve `handoffs` before updating RUN-04 and REL-01.

[DSK-03](../alpha/features/DSK-03.md) shares the inspection write reservation
with DSK-02, so either writer conflicts with RUN-04. Its narrower paths
exclude the core, recordings, workload and startup entry point. The
[approved input design](../alpha/features/DSK-03.md#approved-input-design)
preserves the workbench layout. Verify native input, keyboard return and
screen readers separately on macOS, X11 and Wayland.
Reserve `handoffs` before updating the six successors.

[MAP-08](../alpha/features/MAP-08.md) adds the Dispatch architecture
inspector under the same desktop reservation. Keep the default cancellation
replay intact. Run the workspace checks and both focused relationship and
analysis suites. The approved design uses a fixed fixture, window-local
corrections and pins. It grants no access to a user repository or provider.
Check the native desktop separately and reserve `handoffs` before updating
MAP-02, MAP-06 and REL-03.

[MAP-02](../alpha/features/MAP-02.md) reserves the same inspector for
decision links. Its inputs include the decision and audit libraries.
Keep the Dispatch fixture separate from the MAP-04 sample history.
The policy checks the synthetic export with the existing v0 inspector.
A valid export alone cannot establish adoption or prove observed behavior.
The [approved design](../alpha/features/MAP-02.md#approved-design) covers
window-local corrections only. Reserve `handoffs` separately for MAP-03
and ACT-01.

[MAP-03](../alpha/features/MAP-03.md) compares held and current Dispatch
evidence in the Changes inspector. It reserves both MAP-02 and RUN-04
inputs. Only `crates/mythic-events/tests/freshness.rs` is writable in the
event workspace. Use its existing core dev-dependency to test verified
replay without adding a runtime dependency to the desktop. Keep predictions
separate from tests and observations. Verify the
[approved comparison](../alpha/features/MAP-03.md#approved-design) and
refresh costs separately. Reserve `handoffs` for the five successors.

## Execution contract scope

FMT-02 / [#25](https://github.com/panoptes-ai/mythic/issues/25) owns only
`docs/spec/mythic-execution/v0/`, `fixtures/mythic-execution/v0/` and
`tools/execution-fixtures/`. It reads `contract/portable-format` and writes
`contract/execution`, so a portable-format writer conflicts with its prerequisite
read. The isolated Rust checker is a discovery deliverable; its policy commands
become runnable when that feature implements it. No application workspace,
provider adapter or existing format checker is included.

Scope registration alone does not mark a feature Ready or accept its proposed
contract. FMT-02's discovery packet and scope were reviewed in
[PR #80](https://github.com/panoptes-ai/mythic/pull/80), merged at
`776ac8ef1750b7f6aee3a43e0fff36d6c5c16859`. Its Ready handoff authorizes
bounded discovery only. The issue and Project Status must match that handoff;
live pickup reads accepted main, never a candidate policy.

## Execution contract consumers

These four scopes share read access to `contract/execution`. They can coexist
once individually Ready. Each conflicts with an FMT-02 writer. FMT-03 also
reads `contract/portable-format` and conflicts with an FMT-01 writer.

| Feature | Reserved outputs | Verification to include in the handoff |
| --- | --- | --- |
| [FMT-03](../alpha/features/FMT-03.md) | Standalone Rust CLI, examples and golden tests under `tools/mythic-inspect/` | Use a local `[workspace]` and lockfile for the policy's format, Clippy and test commands. Verify inspection preserves input bytes. |
| [SEC-01](../alpha/features/SEC-01.md) | Authority specification and fixtures under `{docs/spec,fixtures}/mythic-authority/v0/` | Review the policy matrix and threat fixtures against the claimed platform support. |
| [CDX-01](../alpha/features/CDX-01.md) | Codex research in `docs/research/providers/codex/` and redacted fixtures in `fixtures/providers/codex/` | Document a supported integration and retain redacted evidence of a minimal real task. |
| [CLD-01](../alpha/features/CLD-01.md) | Claude research in `docs/research/providers/claude/` and redacted fixtures in `fixtures/providers/claude/` | Verify supported access and retain redacted evidence of a minimal real task. |

The three discovery scopes have no automated policy commands. Their handoffs
must specify manual procedures and expected results before pickup. Registration
grants no provider access and reserves no application or adapter code.

## Security implementations

Three workers can share read access to the accepted authority and execution
contracts. Each owns one headless Rust library, including its fixtures, tests
and documentation. Use a local `[workspace]` and lockfile in each directory
so workers can build independently without editing the root manifests.

| Feature | Owned directory | Additional read reservations |
| --- | --- | --- |
| [SEC-02](../alpha/features/SEC-02.md) | `crates/mythic-enforcement/` | Desktop foundation |
| [SEC-03](../alpha/features/SEC-03.md) | `crates/mythic-audit/` | Portable format and inspector |
| [SEC-04](../alpha/features/SEC-04.md) | `crates/mythic-credentials/` | Desktop foundation and Codex login evidence |

The handoffs pin the accepted SEC-01 artifacts. The historical ledger recorded
an incomplete merge because its packet omitted successor entries. The explicit
policy acceptance and matching fixture revisions are the basis for pickup.
No native enforcement, credential access or audit implementation is accepted
by registering these scopes.

The policy runs formatting, Clippy and tests once each crate exists. The
shared quality runner also checks each library as it lands. Keep platform
evidence separate from automated results. Reserve `handoffs` before editing
shared alpha metadata and include every successor in the integration packet.

## Parallel headless libraries

These three scopes can run together in separate worktrees. Each owns a Rust
library with its own workspace, lockfile, fixtures, tests and evidence. The
root workspace stays unchanged. The policy reserves the following inputs for
reading, so a writer of any listed input blocks that particular worker.

| Feature | Owned directory | Read reservations |
| --- | --- | --- |
| [RUN-01](../alpha/features/RUN-01.md) | `crates/mythic-runtime/` | Execution, authority, enforcement and audit |
| [MAP-04](../alpha/features/MAP-04.md) | `crates/mythic-decisions/` | Portable format, inspector, audit and their execution and authority fixtures |
| [SEC-06](../alpha/features/SEC-06.md) | `crates/mythic-context/` | Authority, execution and credentials |

RUN-01 dispatches to a fake adapter only. MAP-04 checks adoption through
trusted host input and exports v0 records. SEC-06 tests provider exclusions
offline with synthetic data. None requires another worker's proposed API,
live provider access or application UI changes. Use the checks in each
handoff and reserve `handoffs` separately for successor updates.

## Durable task events

[RUN-04](../alpha/features/RUN-04.md) owns the isolated Rust workspace
`crates/mythic-events/`. It reads the runtime, scheduler, desktop inspection
and their reserved inputs. It can share the evaluation protocol with UX-08.
Use disposable private histories and the fake adapter. Keep persistence
independent of view delivery. Run the release workload separately from CI.
Reserve `handoffs` before updating CDX-02, CLD-02, MAP-03 and REL-01.

## Scheduling and migration

These two scopes can run concurrently. Each worker owns one isolated Rust
workspace, including its lockfile, tests and evidence. Both read the execution
contract through their prerequisite tests.

| Feature | Owned directory | Other read reservations |
| --- | --- | --- |
| [RUN-06](../alpha/features/RUN-06.md) | `crates/mythic-scheduler/` | Task lifecycle, authority, enforcement and audit |
| [FMT-04](../alpha/features/FMT-04.md) | `tools/mythic-migrate/` | Portable format and inspector |

RUN-06 schedules the existing graph simulation. It grants no process or
provider access. FMT-04 exercises a fixture-only transition into v0 with
recoverable originals. The inspector remains read-only. No production schema
transition is authorized. Reserve `handoffs` separately for successor updates.

## Repository storage

[GIT-01](../alpha/features/GIT-01.md) owns only `crates/mythic-store/`.
Use an isolated Rust workspace and disposable local repositories for the
clone and recovery tests. Leave this checkout’s Git configuration, index
and tracked product data alone. The scope reserves the format, inspector
and migration tool for reading, including the execution fixtures used by
the inspector tests. Storage can proceed alongside human evaluation.

The handoff covers v0 persistence. External edit detection and conflict
resolution belong to GIT-02 and GIT-03. Reserve `handoffs` separately
before recording accepted storage evidence in successors.

[GIT-02](../alpha/features/GIT-02.md) observes external changes read-only in
`crates/mythic-watch/`. [GIT-03](../alpha/features/GIT-03.md) reconciles
validated records in `crates/mythic-merge/`. Each owns an isolated Rust
workspace. Both reserve the store, v0 schema and inspector for reading.
The store’s persistence suite includes the inspector’s partial export.
Both workers can run alongside UX-06. Use disposable repositories for Git
operations and reserve `handoffs` separately for successor updates.

## Task workspaces and project inventory

[RUN-02](../alpha/features/RUN-02.md) and [MAP-01](../alpha/features/MAP-01.md)
can run concurrently in separate worktrees. Each owns an isolated Rust
library with its own manifest, lockfile, fixtures and evidence. Both read
the store and the v0 format and execution contracts.

| Feature | Owned directory | Additional read reservations |
| --- | --- | --- |
| RUN-02 | `crates/mythic-workspace/` | Task lifecycle, authority, enforcement, audit and metadata reconciliation |
| MAP-01 | `crates/mythic-inventory/` | Source observation and portable inspection |

Use disposable local repositories. RUN-02 tests integration against a
host-controlled target. MAP-01 inspects approved inputs read-only. Neither
worker needs the other’s proposed API or permission to run project code.
Reserve `handoffs` separately, one worker at a time, for successor updates.

## Cancellation, restart and semantic relationships

These three headless libraries can run concurrently in separate worktrees.
Each owns an isolated Rust workspace, lockfile, tests, fixtures and evidence.
The policy also reserves the inputs used by each predecessor's checks.

| Feature | Owned directory | Accepted inputs |
| --- | --- | --- |
| [RUN-03](../alpha/features/RUN-03.md) | `crates/mythic-cancellation/` | Managed task workspaces |
| [RUN-05](../alpha/features/RUN-05.md) | `crates/mythic-recovery/` | Managed task workspaces and anchored audit history |
| [MAP-05](../alpha/features/MAP-05.md) | `crates/mythic-relationships/` | Source inventory and portable inspection |

Both runtime workers start from the host-bound RUN-02 `Job` and distinguish
individual launches. RUN-03 owns live process control. RUN-05 reconciles
durable evidence and must independently verify identity before reattachment.
Neither worker depends on the other's proposed interface. Use only disposable
test helpers. MAP-05 validates hand-authored relationships without extending
the v0 wire format. Reserve `handoffs` separately for successor updates.

## Source analysis

[MAP-07](../alpha/features/MAP-07.md) owns only `crates/mythic-analysis/`.
Its isolated Rust workspace reads inventory, semantic relationships,
provider context and their inputs. Use approved captures and disposable
fixtures. Preserve competing proposals and report gaps in coverage.
Decision authority requires an attributed statement. External analysis
is limited to the offline context simulation. Reserve `handoffs` separately
before updating the four successors.

## Running task revocation

[SEC-05](../alpha/features/SEC-05.md) owns only `crates/mythic-revocation/`,
an isolated Rust workspace. It reads enforcement, audit, cancellation and
their inputs, including the managed workspace publication checks. It can
share those inputs with recovery. Reserve `handoffs` separately for the
three successor updates.

Use the fixed marker, trusted two-process fixture and disposable Git history.
Revoking task authority grants no permission to signal a process, remove
files or publish a change. Require independent stop evidence and preserve
any effects already admitted. General commands and providers remain outside
the scope.

## Human evaluation and concept studies

UX-05 can document the [approved guided extract](../alpha/evaluation-methods.md)
without private session access. UX-08 records the maintainer’s approval and
the limits of that same extract. Do not repeat the survey. Follow the
[survey policy](../alpha/evaluation-methods.md#surveys-for-one-developer)
for future studies. The maintainer may self-score. Keep identifying information and raw
responses outside the repository, issues and coordination ledger. Automated
checks cannot attest human judgment.

| Feature | Owned directory under `docs/research/` | Input |
| --- | --- | --- |
| [UX-05](../alpha/features/UX-05.md) | `guided-review/` | Protocol and approved completion, elapsed times and limitations |
| [UX-02](../alpha/features/UX-02.md) | `interaction-concepts/` | Protocol and accepted guided report |
| [UX-03](../alpha/features/UX-03.md) | `interaction-decision/README.md` | Accepted UX-02 recordings and UX-06 walkthroughs |
| [UX-06](../alpha/features/UX-06.md) | `change-walkthrough/` | Concept comparison and pinned scheduler evidence |
| [UX-07](../alpha/features/UX-07.md) | `history-study/` | Protocol and accepted UX-08 reference |
| [UX-08](../alpha/features/UX-08.md) | `human-baseline/` | UX-01 revision 2 and the approved v3 extract in the evaluation methods |

UX-03 can run alongside UX-08. It uses only the accepted study artifacts
to propose provisional behavior. UX-07 and REL-03 still require the
accepted UX-08 reference. No study grants authority to contact a participant, call a
provider or edit application UI. Reserve `handoffs`
separately when recording accepted evidence in successors.

## Worker startup

Create/select your own isolated worktree and branch at current `origin/main`.
For new work, inspect status, choose an eligible candidate, create a branch using
the [repository conventions](../engineering/repository-conventions.md), and claim
that exact feature. For example, `feat/24-format-contract` pairs with
`claim --feature FMT-01`. Selection is not ownership: another worker may win the
claim first. Do not start implementation until the claim succeeds.
The coordinator never renames, creates, switches, resets, or deletes your branch.
Multiple conversations in the same worktree deliberately share one identity and
must not implement separate tickets. Independent clones coordinate through the
same origin ledger; different remotes do not share ownership.

```sh
cargo run --manifest-path tools/factory/Cargo.toml --locked -- status
# After creating/selecting the correctly named branch; all pickup gates apply:
cargo run --manifest-path tools/factory/Cargo.toml --locked -- claim --feature FMT-01
```

Automatic `claim` remains available for legacy workflows, but does not name or
rename branches. New standard-named branches use explicit selection so their issue
matches the claim. The naming convention is reviewed, not enforced by the current
coordinator. Never rename an active claim's branch behind the ledger's back.

The result names the feature, issue, branch, baseline, policy revision, packet
digest, owned paths, reservations and ownership token. Save the token; pass it
explicitly on mutations. It is a fencing value, not a secret or authentication
credential. The authenticated GitHub actor and persistent Git-private worktree ID
must also match. If the response is lost, inspect `status` for the retained claim;
do not create a second worker to retry the same work.

Wait for a successful claim before implementation. Read the claimed feature's
[handoff](../alpha/agent-handoff.md). The ledger owns execution. Pickup still
requires a live Ready item and a reviewed Ready handoff on main. See
[Project synchronization](#project-synchronization) for status updates.

```sh
cargo run --manifest-path tools/factory/Cargo.toml --locked -- heartbeat --feature FMT-01 --token TOKEN
```

Renew at least every 15 minutes. A claim is stale after 30 minutes without renewal,
but **retains all reservations**. A long test run can renew the same owner after
verification; a recovered/replaced token cannot integrate its old result.

## Project synchronization

Use an authenticated `gh` to preview or apply the proposed Status changes.

```sh
cargo run --manifest-path tools/factory/Cargo.toml --locked -- sync-project
cargo run --manifest-path tools/factory/Cargo.toml --locked -- sync-project --apply
```

The factory uses remote main and the live coordination ledger. It only updates
the Status of mapped, unarchived feature issues. Keep issue numbers in
`backlog_issues` until moving them into `features` with a reviewed scope.
A backlog mapping grants no scope or pickup permission.

| Factory state, in priority order | Project Status |
| --- | --- |
| Claim with the integration slot | In review |
| Any other claim, including stale ownership | In progress |
| Recorded completion | Done |
| Open issue, approved Ready handoff, reviewed scope and no reservation conflict | Ready |
| Otherwise, including a closed issue without completion | Backlog |

An incomplete merge releases ownership. Its remaining work can return to Ready.
Closing a dependency cannot promote its successors. Before writing Ready the
coordinator also checks the issue's `**Readiness:** ready ·` marker. Keep the
issue mirror current. To defer an unclaimed Ready feature, archive its Project
item. Pickup excludes archived items and sync preserves their Status. Unarchive
the item to resume normal eligibility checks. Archiving never releases a claim.
If the handoff itself is no longer ready, block it on main. A manual column
move may be repaired on the next run.

Local CLI ownership changes trigger sync after the ledger commit. Heartbeats
and read-only commands skip it. A warning means the ledger operation succeeded
but the board may lag. Retry `sync-project --apply` separately. Each write
rechecks the item and remote refs. Git and Projects cannot commit atomically.
An interruption or concurrent update can leave partial changes. The next run
reads current state and writes only outstanding differences.

For hosted sync configure the Actions secret `FACTORY_PROJECT_TOKEN` with
organization Projects read/write and repository Issues and metadata read.
[GitHub's repository token cannot access organization Projects](https://docs.github.com/en/issues/planning-and-tracking-with-projects/automating-your-project/automating-projects-using-actions).
The sync steps use accepted main with the credential supplied only at runtime.
The Factory tests workflow runs sync on manual dispatch on main and twice per
hour. Factory integration runs it after merge reconciliation. Missing
credentials or failed writes surface as workflow errors. To retry, run
`gh workflow run factory.yml --ref main`.

## Ownership and scope changes

`policy.json` uses hierarchical logical `writes` and `reads`, plus exact files or
directory prefixes in `paths`. Read/read overlap is allowed; a writer conflicts
with any equal, ancestor or descendant reader/writer. Overlapping owned paths
also conflict even if logical scopes have different names. There are no glob
patterns or substring-prefix matches.

Claims retain the policy they started with. New policy does not silently rewrite
an active claim. Integration compares its feature packet and reservations with
current main; changed/revoked grants require a new reviewed plan and claim.

The initial features have independent outputs. Common planning documents are
versioned inputs, not exclusive locks. Before updating successors in the shared
alpha metadata, reserve the reviewed supplemental scope:

```sh
cargo run --manifest-path tools/factory/Cargo.toml --locked -- expand --feature FMT-01 --token TOKEN \
  --scope handoffs --note 'Updating accepted FMT-01 artifacts in direct successors'
```

This adds `docs/alpha/` ownership atomically. It does not authorize changing other
features' requirements or declaring decisions accepted. Other workers can continue
their independent implementation, but a second metadata writer must wait. The
bootstrap only adds reviewed scopes; it does not support arbitrary scope shrinking.
If more ownership is needed, prepare a policy amendment in a separate maintenance
PR, then explicitly hand off/reclaim work. Never narrow a declaration to evade a
real conflict. Git diffs catch unreserved paths at integration, not at edit time.

## Verification and integration

Finish the candidate, rebase onto current main, commit it, and run the feature's
verification. Preserve logs and manual/platform evidence outside the candidate
when necessary to avoid circular references to its own commit. Prepare the JSON
evidence packet described below in the worktree's Git-private directory or another
untracked-outside-worktree location. An untracked evidence file inside the worktree
will correctly make the candidate dirty.

```sh
cargo run --manifest-path tools/factory/Cargo.toml --locked -- integrate --feature FMT-01 --token TOKEN \
  --evidence /absolute/path/outside/worktree/acceptance.json
```

Integration checks the exact branch, clean tree, current main ancestry, all changed
paths (including deletions and both sides of renames), current contract/reservation,
and complete acceptance evidence. It executes the feature's policy-pinned command
vectors without a shell, and validates candidate roadmap metadata using the
validator from accepted main. UX-01 has manual research procedures rather than an
automated pass claim. DSK-01 runs formatting, workspace checking and headless core
tests; FMT-01 runs its fixture validator. Manual macOS/Linux GUI and research
procedures still need real evidence. Candidate test code executes locally with
the worker's permissions; this bootstrap does not sandbox it.

Only after verification does it atomically reserve the single integration slot.
It rechecks head/base/ownership on CAS retry. Verification failure retains the
claim without acquiring a new slot. A previous reservation remains tied to its old
head; it cannot validate a changed candidate. Use `unintegrate` to release it.

Push that exact head and open a PR with `Closes #<feature issue>`. Opening,
reopening, pushing, marking ready for review and adding or removing labels
request **Factory tests**. Its `workflow_run: requested` event starts **Factory
integration** from the default branch in parallel. This avoids depending on
`pull_request_target`, which GitHub blocks by default on public repositories.

The event supplies a branch and commit, never an approval. The check requires
one open same-repository PR to main matching both, even when GitHub omits the
run's PR list. It builds only the coordinator from main, consumes no candidate
artifacts or caches, and checks ownership, scope, current target and stored
evidence against that exact head. A stale or ambiguous lookup cannot publish
success for a newer commit. Require both `factory/integration` on the PR head and
`test` in main's ruleset. A missing status must block merging.

The PR can change its own copy of Factory tests, including its label triggers.
As an independent backstop, main schedules a fresh check of open same-repository
PRs to main twice per hour. This also catches removed maintenance labels and
expired reservations. Scheduled checks write only changed verdicts. The resolver
rejects a sweep with more than 100 eligible PRs. Forks do not count toward
that limit. Event and manual checks query their target directly.
GitHub can delay scheduled runs. After a label or reservation change, wait for
a fresh check or dispatch one before merging. Do not rely on an earlier success.

The automatic trigger takes effect once the workflow is on main. Rerunning
Factory tests does not emit another `requested` event. To recheck an existing
PR after reserving integration, or retry the check, dispatch it from main:

```sh
gh workflow run factory-integration.yml --ref main -f pull_request=PR_NUMBER
```

After rollout, verify a same-repository PR to main from the Actions tab.
Match the head SHA in **Factory tests** to the commit carrying the
`factory/integration` status. Its details link must lead to **Factory integration**
on main. Check that a label change triggers a fresh verdict on the same SHA
and a new push gets its own verdict. A missing feature reservation must fail.

Any new commit or advancement of main requires a fresh integration. Keep the claim
alive during review. To release only the integration slot:

```sh
cargo run --manifest-path tools/factory/Cargo.toml --locked -- unintegrate --feature FMT-01 --token TOKEN \
  --note 'Review changes pending; retaining implementation ownership'
```

The check is point-in-time, not an atomic GitHub merge transaction. Required checks,
strict current-base rules, restricted bypasses and trusted writers remain necessary.
Local command receipts and supplied review links are not remote attestations.

## Evidence packet and completion

The example shows one criterion and one successor for brevity. Before running
`integrate`, include **every** AC ID and exactly the features listed in
`handoff.direct_successors`. Use `"successors": {}` for a feature with none.
`procedure` identifies the actual command or reproducible
manual steps; `evidence` links immutable logs, fixtures, observations and environment.
Do not put raw secrets, private transcripts or sensitive payloads in this packet:
it is stored on the remote coordination branch.

```json
{
  "version": 1,
  "feature": "FMT-01",
  "head": "exact candidate commit SHA",
  "target": "exact main SHA used for verification",
  "criteria": {
    "AC-01": {
      "result": "pass",
      "procedure": "actual executed procedure and environment",
      "evidence": "immutable evidence reference"
    }
  },
  "review": {
    "accepted_by": "maintainer identity",
    "url": "explicit acceptance review reference"
  },
  "decisions": [],
  "successors": {
    "FMT-02": {
      "artifact_url": "accepted immutable artifact reference",
      "revision": "artifact revision",
      "handoff_url": "updated successor packet reference",
      "remaining_blockers": ["other prerequisite still pending"]
    }
  }
}
```

Failed, missing, unknown or unexecuted AC results block integration. This schema
checks coverage and references; a reviewer must assess their truth and authority.
`decisions` is explicitly empty when no decisions changed; otherwise include the
decision, status, authority and versioned reference. It does not define the future
FMT record schema.

Automatic reconciliation uses the packet stored at integration. Both `integrate`
and the trusted pre-merge check validate successor handoffs. If an older
reservation lacks a handoff, correct the packet, rerun `integrate` for the
current candidate and request a fresh check before merging.

Update the repository and GitHub handoffs before completion, retaining other
blockers. Do not mark successors Ready. Manual `complete` may enrich successor
entries while preserving all other accepted evidence.

```sh
cargo run --manifest-path tools/factory/Cargo.toml --locked -- complete --feature FMT-01 --token TOKEN \
  --pr PR_NUMBER --evidence /absolute/path/outside/worktree/acceptance.json \
  --note 'Exact candidate merged; acceptance and successor references verified'
```

### Automatic post-merge reconciliation

The Factory integration workflow runs `reconcile-merge --pr NUMBER` on the
`pull_request` closed event for same-repository merges into main. This works
independently of the pre-merge check. It builds accepted main only and writes
the coordination ledger using the Actions token; branch rules must permit that
ordinary fast-forward write. It does
not run candidate commands, require the original worktree identity or edit issues.
A separate step syncs Project status after the ledger update. The Actions job
summary records the outcome.

A matching claim with complete stored integration evidence follows the same exact
head, closing-issue and successor checks as manual `complete`. Otherwise the
coordinator releases the matching claim and integration slot with a
`merged-incomplete` event preserving the old claim, evidence and failure reason.
That outcome is unfinished acceptance, not Done; remaining product acceptance and
successor work must still be handed off. Other claims and slots remain reserved.
Events retain the existing 100-event window; older evidence remains in Git history.

Retries with no matching claim are no-ops. Claims updated at or after the merge (including ambiguous same-second changes) are
refused, so delayed events cannot release newer ownership. An owner must explicitly
reconcile these cases using the existing completion/release procedures. A failed
workflow leaves ownership intact and must be retried after resolving access errors.
For earlier merges or missed events, run:

```sh
gh workflow run factory-integration.yml -f pull_request=PR_NUMBER -F reconcile=true
```

`integrate` still runs before merge. Manual `complete` remains available after merge
for enriched successor evidence; `release` is for an unfinished handoff before
merge. Merge automation never bypasses the required pre-merge reviews and checks.

Completion verifies a merged same-repository PR to main with the claimed branch,
exact reserved head and closing reference to the feature. It records evidence and
releases ownership. It does not close issues or auto-promote successors. GitHub
may close the issue when its PR merges. Factory completion requires evidence.
Keep the slot until completion, or use explicit release/handoff if the
work needs a different owner. Completion references are structurally checked;
semantic validation of successor updates remains a reviewer responsibility.

## Recovery and maintenance

To hand off unfinished work, first preserve/push useful commits, then:

```sh
cargo run --manifest-path tools/factory/Cargo.toml --locked -- release --feature FMT-01 --token TOKEN \
  --note 'WIP commit/PR and remaining work references'
```

Release records a handoff; it never marks work Done or deletes files. An old worker
must stop making changes. For a stale owner, inspect its worktree, processes, branch,
PR and notes, stop the old process, and check out the preserved branch in the new
workspace before recovery:

```sh
cargo run --manifest-path tools/factory/Cargo.toml --locked -- recover --feature FMT-01 --previous EXACT_OLD_TOKEN \
  --note 'Old process stopped; preserved branch inspected; recovery rationale'
```

Recovery rotates the token and clears that feature's integration slot. It does not
prove the old OS process stopped; killing/reaping processes belongs to the launcher
now and SEC/RUN later. Never reclaim by deleting the ledger or force-pushing it.

Factory/roadmap maintenance uses a separate branch and the explicit
`factory:maintenance` PR label applied by a trusted maintainer. The trusted gate
also requires every changed path to be on the accepted maintenance allowlist; a
branch name alone never bypasses ownership. Maintenance still requires ordinary
tests/review and cannot claim feature completion. Policy changes are evaluated by
the old main policy; widening this exception requires its own prior reviewed change.
The label is a cooperative trusted-writer control, not an independent authorization
system. The gate rejects maintenance paths overlapping an active feature reservation,
including `handoffs`. Maintainers still coordinate maintenance writers with one
another; the maintenance exception does not acquire its own reservation.

## State, limitations and migration

The remote `factory/coordination` branch contains only versioned `state.json`.
Each mutation commits on the observed head and uses a non-force push. A race loser
reloads state and scheduling inputs. Only ledger pushes skip local Git hooks;
application pushes keep their normal hooks. The latest 100 events are materialized;
older events remain in Git history. The ledger retains completed feature IDs
as events leave the window. When a legacy writer omits this index, the factory
rebuilds it from overlapping windows in Git history. The latest transition
for each feature wins. Reads fail closed on missing or discontinuous history
or if recovery would require looking back more than 10,000 commits. The next
ledger mutation stores the index. Upgrade writers together to avoid repeated
recovery. Protected refs make history auditable. Repository administrators
can still rewrite it.

The private `mythic-factory-id` file lives in each worktree's Git directory. Do not
copy it to another active workspace. The factory works across separate clones and
machines sharing origin, but mutations require network/GitHub availability. It has
no offline reconciliation, provider orchestration, automatic heartbeats, runtime
resource pool, or semantic conflict detector. Shared local test resources must be
isolated explicitly by each feature until RUN resource scheduling is implemented.

The Rust bootstrap lives in `tools/factory/`, with its own manifest and committed
lockfile. Its headless library separates deterministic state transitions from
Git/GitHub adapters and a thin CLI. This avoids preempting DSK-01's application
workspace or FMT-01's format design. Its state and receipts are operational test
cases, not accepted product interfaces. Reuse the library in the application after
its contracts are accepted; keep a recovery CLI independent of GPUI.
Future contracts should connect intent, decisions, architecture, authority and
evidence, support configurable optimistic versus exclusive coordination, and expose
invalidation without pausing unrelated workers. Candidate changes to that machinery
must be evaluated by the previously accepted verifier and policy.

## Verify the bootstrap

```sh
cargo fmt --manifest-path tools/factory/Cargo.toml --check
cargo clippy --manifest-path tools/factory/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path tools/factory/Cargo.toml --locked
cargo run --manifest-path tools/factory/Cargo.toml --locked -- validate-roadmap
```

Repository tooling, including roadmap validation, is Rust. The future FMT-01
fixture checker is assigned to the isolated `tools/format-fixtures/` crate; its
handoff explicitly requires implementing that command before it can run.
Build once with `cargo build --manifest-path tools/factory/Cargo.toml --locked` to
run `tools/factory/target/debug/mythic-factory` directly. All examples assume the
repository root; the binary discovers its root when invoked from a subdirectory.
`validate-roadmap` needs no Git/GitHub authentication and defaults to the current
directory; use `--root /path/to/repository` to inspect a different tree. During
integration the factory builds the validator from accepted main and applies it to
the candidate's data; candidate code cannot weaken its own validation.

Tests use disposable local Git remotes, real competing pushes, linked worktrees,
and synthetic GitHub responses. They do not create live claims or mutate issues.
