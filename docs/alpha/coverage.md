# Alpha requirement-to-acceptance coverage

Each row maps a confirmed requirement or necessary trust implication to explicit numbered acceptance criteria. Coverage means specified, not implemented, verified, or proven UX value. Verification procedures live in each feature. Cross-feature end-to-end ownership is REL-03; security fault coverage is REL-02.

| ID | Requirement | Acceptance owners |
| --- | --- | --- |
| R01 | Understand product change, architecture, and its decisions | [MAP-02](features/MAP-02.md#acceptance-criteria) (AC-01–AC-07); [MAP-05](features/MAP-05.md#acceptance-criteria) (AC-01–AC-07); [MAP-07](features/MAP-07.md#acceptance-criteria) (AC-01–AC-08); [MAP-08](features/MAP-08.md#acceptance-criteria) (AC-01–AC-08); [REL-03](features/REL-03.md#acceptance-criteria) (AC-01–AC-09) · [UX-06](features/UX-06.md#acceptance-criteria) (AC-01–AC-06) |
| R02 | Decision capture during conversation and action; suggestions are not acceptance | [MAP-04](features/MAP-04.md#acceptance-criteria) (AC-01–AC-09) |
| R03 | Live, exact versioned evidence with visible uncertainty | [GIT-02](features/GIT-02.md#acceptance-criteria) (AC-01–AC-06); [MAP-03](features/MAP-03.md#acceptance-criteria) (AC-01–AC-06); [SEC-03](features/SEC-03.md#acceptance-criteria) (AC-01–AC-06) |
| R04 | Control both application and system architecture | [ACT-01](features/ACT-01.md#acceptance-criteria) (AC-01–AC-08); [MAP-05](features/MAP-05.md#acceptance-criteria) (AC-01–AC-07); [MAP-08](features/MAP-08.md#acceptance-criteria) (AC-01–AC-08) |
| R05 | Complete bidirectional implementation/verification/reconciliation | [ACT-04](features/ACT-04.md#acceptance-criteria) (AC-01–AC-09) |
| R06 | Direct code, English, and delegated control with fluid scope | [ACT-01](features/ACT-01.md#acceptance-criteria) (AC-01–AC-08); [ACT-02](features/ACT-02.md#acceptance-criteria) (AC-01–AC-07) |
| R07 | Follow actual behavior, manipulate structure, and exercise failures | [MAP-06](features/MAP-06.md#acceptance-criteria) (AC-01–AC-08); [MAP-07](features/MAP-07.md#acceptance-criteria) (AC-01–AC-08); [MAP-08](features/MAP-08.md#acceptance-criteria) (AC-01–AC-08); [ACT-04](features/ACT-04.md#acceptance-criteria) (AC-01–AC-09); [ACT-03](features/ACT-03.md#acceptance-criteria) (AC-01–AC-06) |
| R08 | Learn through participation; retain and defend understanding | [UX-04](features/UX-04.md#acceptance-criteria) (AC-01–AC-07); [REL-03](features/REL-03.md#acceptance-criteria) (AC-01–AC-09) · [UX-08](features/UX-08.md#acceptance-criteria) (AC-01–AC-06) · [UX-07](features/UX-07.md#acceptance-criteria) (AC-01–AC-07) |
| R09 | Preserve and evolve taste, vision, UI, and UX | [ACT-02](features/ACT-02.md#acceptance-criteria) (AC-01–AC-07); [ACT-06](features/ACT-06.md#acceptance-criteria) (AC-01–AC-08); [ACT-07](features/ACT-07.md#acceptance-criteria) (AC-01–AC-08) |
| R10 | Share inspectable understanding outside Mythic | [CFG-03](features/CFG-03.md#acceptance-criteria) (AC-01–AC-06); [FMT-03](features/FMT-03.md#acceptance-criteria) (AC-01–AC-06) |
| R11 | Open, versioned format and contract mapped to Git | [FMT-01](features/FMT-01.md#acceptance-criteria) (AC-01–AC-07); [FMT-02](features/FMT-02.md#acceptance-criteria) (AC-01–AC-06); [FMT-03](features/FMT-03.md#acceptance-criteria) (AC-01–AC-06); [FMT-04](features/FMT-04.md#acceptance-criteria) (AC-01–AC-08); [GIT-01](features/GIT-01.md#acceptance-criteria) (AC-01–AC-06) |
| R12 | External changes and stable identity beyond commits | [GIT-02](features/GIT-02.md#acceptance-criteria) (AC-01–AC-06); [GIT-03](features/GIT-03.md#acceptance-criteria) (AC-01–AC-06) |
| R13 | Configurable attention and autonomy without needless interruption | [CFG-02](features/CFG-02.md#acceptance-criteria) (AC-01–AC-06); [RUN-04](features/RUN-04.md#acceptance-criteria) (AC-01–AC-06) |
| R14 | Preserve parallel agent throughput and UI responsiveness | [RUN-02](features/RUN-02.md#acceptance-criteria) (AC-01–AC-06); [RUN-04](features/RUN-04.md#acceptance-criteria) (AC-01–AC-06); [RUN-06](features/RUN-06.md#acceptance-criteria) (AC-01–AC-08); [REL-01](features/REL-01.md#acceptance-criteria) (AC-01–AC-06) |
| R15 | Local single-user operation with safe lifecycle recovery | [RUN-01](features/RUN-01.md#acceptance-criteria) (AC-01–AC-06); [RUN-03](features/RUN-03.md#acceptance-criteria) (AC-01–AC-07); [RUN-05](features/RUN-05.md#acceptance-criteria) (AC-01–AC-08); [REL-02](features/REL-02.md#acceptance-criteria) (AC-01–AC-06) |
| R16 | Codex and Claude first, supported user-owned access | [CDX-01](features/CDX-01.md#acceptance-criteria) (AC-01–AC-06); [CDX-02](features/CDX-02.md#acceptance-criteria) (AC-01–AC-07); [CLD-01](features/CLD-01.md#acceptance-criteria) (AC-01–AC-06); [CLD-02](features/CLD-02.md#acceptance-criteria) (AC-01–AC-07) |
| R17 | Open capability contract for broader model participation | [FMT-02](features/FMT-02.md#acceptance-criteria) (AC-01–AC-06) |
| R18 | Both new and existing projects without framework gates | [CFG-01](features/CFG-01.md#acceptance-criteria) (AC-01–AC-06); [MAP-01](features/MAP-01.md#acceptance-criteria) (AC-01–AC-06); [MAP-05](features/MAP-05.md#acceptance-criteria) (AC-01–AC-07) |
| R19 | Rust/GPUI and macOS/Linux; usable accessible input | [DSK-01](features/DSK-01.md#acceptance-criteria) (AC-01–AC-06); [DSK-03](features/DSK-03.md#acceptance-criteria) (AC-01–AC-06); [REL-04](features/REL-04.md#acceptance-criteria) (AC-01–AC-06) |
| R20 | Secure execution and credential isolation | [SEC-01](features/SEC-01.md#acceptance-criteria) (AC-01–AC-06); [SEC-02](features/SEC-02.md#acceptance-criteria) (AC-01–AC-06); [SEC-04](features/SEC-04.md#acceptance-criteria) (AC-01–AC-07) |
| R21 | Authority revocation while execution continues | [SEC-05](features/SEC-05.md#acceptance-criteria) (AC-01–AC-08) |
| R22 | Provider-bound context privacy and hostile-instruction boundaries | [SEC-06](features/SEC-06.md#acceptance-criteria) (AC-01–AC-08) |
| R23 | Auditable history and honest integrity limits | [SEC-03](features/SEC-03.md#acceptance-criteria) (AC-01–AC-06); [REL-02](features/REL-02.md#acceptance-criteria) (AC-01–AC-06) |
| R24 | Safe correction, reversal, and conflict handling | [MAP-04](features/MAP-04.md#acceptance-criteria) (AC-01–AC-09); [GIT-03](features/GIT-03.md#acceptance-criteria) (AC-01–AC-06); [ACT-05](features/ACT-05.md#acceptance-criteria) (AC-01–AC-08) |
| R25 | Discover UX without anchoring to familiar or rejected screens | [UX-01](features/UX-01.md#acceptance-criteria) (AC-01–AC-06); [UX-02](features/UX-02.md#acceptance-criteria) (AC-01–AC-06); [UX-03](features/UX-03.md#acceptance-criteria) (AC-01–AC-06) · [UX-05](features/UX-05.md#acceptance-criteria) (AC-01–AC-06) · [UX-06](features/UX-06.md#acceptance-criteria) (AC-01–AC-06) · [UX-08](features/UX-08.md#acceptance-criteria) (AC-01–AC-06) · [REL-03](features/REL-03.md#acceptance-criteria) (AC-04) |
| R26 | Use Mythic to build Mythic, with capability release gates | [REL-03](features/REL-03.md#acceptance-criteria) (AC-01–AC-09); [REL-04](features/REL-04.md#acceptance-criteria) (AC-01–AC-06) |

For R01 and R25, UX-06 AC-03 tests the path from proposal to replay.
A participant may skip the prediction. Record that measure as unmeasured.
For R08 and R25, UX-03 AC-03 requires a revised experiment when comparison
is missing or fails. UX-08 records the approved walkthrough under the
[survey policy](evaluation-methods.md#surveys-for-one-developer). UX-07 and
REL-03 AC-04 (R26) use its timing and method limits. Guided work provides
no unaided score. The maintainer can self-score new tasks.
For R08, [the waiting task](product-judgment.md) illustrates UX-04 AC-03
(explanation and choice) and UX-07 AC-07 (equal facts with different links).
Neither the worked example nor the short pair measures delayed retention.

For R19, DSK-01 AC-01 verifies the native window lifecycle, including on
software-rendered Linux displays. REL-04 AC-01 and AC-05 require the packaged
alpha to run on physical Linux graphics hardware before release.

## Remaining discovery gates

- UX-01–08 must establish actual interaction behavior, evaluation protocol, and measured budgets. No visual layout is approved by this matrix.
- SEC-01/02/05/06 and provider feasibility tickets must validate OS/harness enforcement and context-visibility limits. An incompatible mode cannot silently claim compliance.
- FMT and GIT tickets select exact schemas/layouts and preservation mechanisms; a format proposal is not an implemented interoperability guarantee.
- MAP-05/06 must demonstrate semantic and observed-behavior evidence; a source inventory or generated summary alone cannot pass.
- ACT-04/05/06 must demonstrate real application, verification, reversal, and product experience; fixtures labeled as simulation cannot stand in for the release proof.
- UX-04/REL-03 test an individual operator's understanding; they do not establish universal learning outcomes.

## Explicit alpha exclusions

Windows, remote execution, live multi-user collaboration, additional first-party providers, replacing Git, enterprise administration, and universal automatic analysis/instrumentation are excluded. These are not missing alpha features. Shared taste informs solo-user judgment records; team consensus is deferred.
