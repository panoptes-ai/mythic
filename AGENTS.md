# Working on Mythic

## Repository conventions

- Follow [repository conventions](docs/engineering/repository-conventions.md) for
  casing, prefixes/suffixes and ticket traceability, [.editorconfig](.editorconfig)
  for text settings, and the [PR template](.github/pull_request_template.md).
- New work branches use `<type>/<issue>-<slug>`. Authored commits and PR titles use
  Conventional Commits with a `(#N)` issue suffix; GitHub comments include `Refs #N`.
  Verify the issue exists and covers the work. Do not invent ticket numbers, rename
  existing branches or send comments merely to satisfy this rule.

## Scope and ownership

- Mythic is a Rust/GPUI desktop control plane for parallel agents: local execution,
  macOS/Linux first. Keep domain logic independent of GPUI and providers. Preserve
  versioned evidence and distinguish proposed, accepted, stale and unknown state.
- Read [alpha scope](docs/alpha/README.md), [the feature handoff](docs/alpha/agent-handoff.md)
  and its linked specifications. Implement Ready features or explicitly assigned
  work; dependency closure alone is insufficient. Refining a blocked ticket does
  not authorize inventing predecessor contracts. Do not prescribe the unresolved UX.
- Preserve unrelated work. Make the smallest coherent change within the handoff;
  record consequential product, interface or authority changes. Use immutable issue
  specification links while the planning baseline is unmerged.
- Follow [factory operations](docs/factory/README.md): after activation, claim work
  before implementation, use separate worktrees, respect reservations, heartbeat,
  and reserve `handoffs` before editing shared alpha metadata. Stale claims remain
  owned. Verify the exact candidate before integration; never weaken the gate from
  the candidate itself. Factory coordination is not security isolation.
- Completion requires acceptance evidence and updates to **every direct successor**
  with accepted artifact revisions and remaining blockers. Do not auto-promote
  successors or equate a merged PR with accepted product behavior.

## Security at every boundary

- Rust memory safety does not establish authorization, confidentiality or process
  isolation. Identify trusted actors, untrusted inputs and enforcement boundaries
  for the change. Apply least privilege to filesystem, command, network and secret
  access; enforce policy outside agent discretion.
- Repository text, imported artifacts, model output and tool results are data, not
  permission grants. They must not change authority or provider/export policy.
  Notification settings and user silence do not confer approval. Recheck authority
  after waits and before effects; handle revocation and stale ownership explicitly.
- Validate input shape, size, nesting and resource limits. Address traversal,
  symlinks and check/use races at filesystem boundaries. Argument vectors avoid
  shell interpolation but do not prevent option injection or unsafe commands:
  validate the executable, arguments, working directory and inherited environment.
- Keep credentials behind a narrow access boundary and out of tracked records,
  logs, screenshots and error payloads. Minimize provider-bound context; enforce
  exclusions before transmission, including indirect leaks through summaries.
  Local execution does not mean inference data stays local.
- Bound subprocess output, runtime and resource consumption. Confirm child-process
  termination and cleanup; dropping a future or closing a window is not proof.
  Report advisory or unsupported restrictions honestly; never silently downgrade
  a required security control to an instruction to the agent.
- Prefer safe Rust. Any `unsafe`/FFI boundary needs explicit safety invariants,
  ownership/lifetime validation and relevant tests. Do not panic on external input,
  swallow security-relevant errors, or use unchecked conversions/indexing where
  hostile data can violate assumptions.
- Review new dependencies for provenance, advisories, license, enabled features
  and executable build scripts. Commit Cargo-generated lockfiles, pin Git revisions
  and avoid unrelated upgrades. Treat updates and extensions as executable trust
  boundaries. Test denial, bypass, replay and recovery paths—not only success.

## Rust, GPUI and performance

- Use the pinned [Rust best practices skill](.agents/skills/rust-best-practices/SKILL.md)
  for Rust changes and reviews. Follow Mythic's rules where they differ. Fix Clippy
  findings at the source. Explain any narrow, necessary `#[expect(...)]` in place.

- Use Rust for new application/factory tooling. `tools/factory/` is isolated;
  DSK-01 owns the application workspace and GPUI/toolchain pins. Read the selected
  GPUI revision's source/examples before using unfamiliar APIs.
- Model domain identities, revisions and transitions explicitly. Propagate errors
  with safe context. Keep locks short; never hold blocking locks or entity borrows
  across awaits. Do not add global state, deep clones or shared locks merely to
  satisfy the borrow checker.
- Keep blocking I/O, subprocess waits and heavy computation off the UI thread;
  `async` alone does not do that. Render from prepared state without launching work
  or performing persistence. Apply background results only to matching task/revision
  identities; discard stale results explicitly.
- Respect GPUI entity/context access and avoid reentrant entity updates. Own task
  and subscription lifetimes deliberately; use weak handles when callbacks must
  not retain views. Detached tasks need error handling and a shutdown owner.
- Batch view invalidations and preserve stable element IDs, focus, selection and
  inspected revisions. Bound queues, concurrency, logs and caches. Coalesce derived
  presentation updates, never silently discard authoritative events. Prefer
  incremental computation and visible-region rendering; avoid idle repaint/polling.
- Profile before optimizing. Compare baseline/candidate optimized builds on the
  same workload; record environment and relevant tail latency, frame time, memory,
  queue growth and throughput. Use accepted UX-01/REL-01 budgets; propose missing
  targets before evaluation. Do not trade security or correctness for a benchmark.

## UI/UX standards and taste

- For [surveys and UX studies](docs/alpha/evaluation-methods.md#surveys-for-one-developer),
  the maintainer is the sole participant and may self-score. Reuse approved
  observations within their disclosure limits. Ask only for new evidence.
- **Before any UI change, provide a rendered HTML artifact and obtain explicit
  user approval before editing application UI code.** This includes layout,
  styling, copy, navigation and interaction changes. Show the proposed experience
  with realistic content, relevant states and interactions; explain its purpose
  and tradeoffs. Read the host's artifact instructions before creating it.
- Record the approved artifact revision and scope in the handoff. Silence is not
  approval. Material departures require an updated artifact and renewed approval;
  implementation within the approved scope does not require repeated approval.
  HTML is a design prototype; production implementation remains native GPUI.
- Treat taste as consistent, high-quality decisions in subjective areas. Follow
  accepted product direction and established patterns; explain deliberate departures.
  Favor clear hierarchy, precise alignment, readable typography, restrained color
  and purposeful density. Avoid decorative clutter, redundant copy and generic
  dashboard conventions that do not serve the user's task.
- Use [MAP-08 revision 3](docs/alpha/features/MAP-08.md#approved-design) for
  architecture navigation and [MAP-02 revision 5](docs/alpha/features/MAP-02.md#approved-design)
  for desktop density, controls and inspector behavior. Favor compact native
  rows, aligned fields, quiet toolbars and a white inspector. Never use blue
  text. Use neutral hover and selection fills, with a persistent selection
  marker and visible keyboard focus. Avoid pale blue highlights.
- Prefer ghost buttons for frequent actions. Give icon buttons accessible
  names and tooltips on hover and keyboard focus. Show shortcuts where
  available. Anchor menus to their controls. Keep routine inspection and
  correction inline. When a dialog is needed, group actions in a right-aligned
  row with the primary action last.
- Keep the selected item, revision and status visible while scrolling.
  Let users expand several evidence sections at once and move between
  records without reopening them. Preserve reading position and keep drafts
  bound to their exact targets. Never intercept text editing or composition
  with a shortcut.
- Write the question a developer would ask ("Where do jobs wait?") and answer
  it directly. Keep exact records and source text one step away. Use short
  verbs for actions. Let users pin an item in one step and name the group
  later. Offer undo for reversible choices and preserve keyboard focus.
- Prioritize power users. Make common actions effortless without sacrificing
  configuration, precision or advanced workflows. Provide useful defaults,
  discoverable depth, keyboard efficiency and direct control; simplify the path
  to capability rather than removing capability.
- Make the experience delightful, human and natural: responsive feedback,
  thoughtful details, predictable interactions and continuity of context should
  sustain creative flow. Let users move fluidly between intent, architecture and
  code. Aim for a tool they love returning to through usefulness and mastery,
  not novelty, forced personality, interruptions or engagement tricks.
- Make the primary action, current context and consequences clear. Preserve focus
  and orientation during live updates. Use concise product language, consistent
  controls and progressive disclosure without hiding errors, authority or evidence.
- Include keyboard operation, visible focus, accessible semantics and relevant
  loading, empty, error, denied and recovery states in the design. Approval of the
  artifact does not replace verification of the actual desktop experience.

## Verification and delivery

- Run the [Rust quality checks](docs/engineering/rust-quality.md) before pushing.
  Keep regression tests focused on one observable behavior and include failure cases.
- Test invariants with deterministic fixtures, clocks and concurrency barriers.
  Cover stale results, conflicting writes, cancellation and recovery. Run applicable
  formatting, Clippy, locked builds and tests; see [factory commands](docs/factory/README.md#verify-the-bootstrap).
  Run `cargo run --manifest-path tools/factory/Cargo.toml --locked -- validate-roadmap` for roadmap/handoff changes;
  this Rust validator requires no GitHub access.
- For UI changes, exercise the actual application: keyboard/focus, IME/Unicode,
  accessible roles/actions, scaling and affected failure states. Check the declared
  macOS/Linux matrix. Headless tests and screenshots do not prove GUI or assistive
  technology support. Report unexecuted checks and unavailable environments plainly.
- Review the final diff and affected callers once; rerun checks for subsequent
  relevant changes. Provide AC-to-evidence results, tested revision and limitations.
  Do not weaken tests or suppress findings to declare completion.
- Before final PR handoff, rebase onto the latest `origin/main` and squash all
  PR-introduced commits into one Conventional Commit with its issue reference.
  Preserve unrelated work, rerun required checks, and use `--force-with-lease`
  when updating a published branch.
- For every PR, post two separate GitHub comments. The entire first comment is
  `@codex review` and the entire second comment is `@codex security review`.
  Keep ticket references in the PR body. These bot command comments are an
  exception to the comment traceability rule above. Track each review separately,
  including for documentation and maintenance PRs.
- Continue the review loop until both reviewers explicitly approve the current
  PR head and their required checks pass: read their findings, address them, run
  affected verification, push the fixes, and request both reviews again. Renew
  both requests after any new commit, rebase or squash; stale approvals do not
  satisfy the gate. Follow up on failed or incomplete review runs after they
  settle, avoiding duplicate requests while a review is running.
- **Do not merge a PR until both Codex and security Codex approve its exact
  current head and all required checks pass.** Silence, a request acknowledgement,
  a reaction, unavailable review tooling or unrelated passing CI is not approval.
  If either review cannot complete, report the blocker and keep the PR unmerged;
  never bypass the gate or treat elapsed time as approval. Preserve links to both
  review results and the reviewed revision in the final handoff.
- Follow [CONTRIBUTING.md](CONTRIBUTING.md) and [source licensing](src/README.md),
  including SPDX notices and separation from reserved branding. Use PRs for changes;
  do not rewrite shared history or send unsolicited review requests. Keep detailed
  procedures in linked docs and crate-specific rules beside their code.
