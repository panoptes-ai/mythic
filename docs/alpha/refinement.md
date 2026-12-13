# Alpha coverage and decomposition refinement

This revision retains four themes and twelve capability milestone epics. It expands 36 features to 46, with criteria counts driven by behavior rather than a fixed template. Existing issue identities are preserved; none are closed as a result of replanning.

## Gaps addressed

| Gap | Delivery ownership |
| --- | --- |
| Decisions disappearing into chat or suggestions becoming commitments | MAP-04 captures source, attribution, scope, adoption, delegation, correction, and supersession |
| File inventory mistaken for architecture understanding | MAP-05 models responsibilities, flows, interfaces, and authority; MAP-06 correlates observed execution |
| Higher-level edits stopping at proposals | ACT-04 owns implementation, independent verification, and reconciliation |
| No product-level undo | ACT-05 owns dependency-aware reversal, compensation, and honest irreversible effects |
| UI/UX taste evaluated only through descriptions | ACT-06 owns actual candidate launch/attach and revision-specific critique |
| Observability mistaken for learning | UX-04 separates independent explanation, delayed recall/transfer, and assisted lookup |
| Overloaded launch security and credentials | SEC-02 is narrowed to enforcement; SEC-04 owns credential lifecycle |
| Launch permissions treated as sufficient | SEC-05 owns mid-run revocation and in-flight effects |
| Local execution mistaken for local data processing | SEC-06 owns provider-bound context policy and hostile-source handling |

## Ownership and independence

Every feature now identifies inputs, outputs, and ownership boundaries. ACT-01 authors proposals; ACT-04 applies/reconciles them; ACT-03 executes experiments; ACT-05 reverses; ACT-06 makes actual alternatives accessible. MAP-01 inventories sources; MAP-05 provides semantic modeling; MAP-06 correlates observed behavior. SEC-01 specifies policy; SEC-02 enforces processes; SEC-04 manages credentials; SEC-05 revokes authority; SEC-06 governs context transmission.

Dependencies describe prerequisite contracts, not an assertion that everything can run simultaneously. Fake adapters and fixtures support isolated development, while release acceptance requires real provider and platform evidence. No mandatory design pattern, universal sandbox, or comprehensive semantic analyzer is assumed.

## Acceptance quality

Cross-cutting criteria are feature-specific. New high-risk features include additional happy/unhappy paths rather than stopping at six criteria. The machine-readable requirement matrix references exact valid criterion identifiers. Release gates explicitly require the full capture → model → proposal → implementation → runtime evidence → reconciliation → reversal chain.

## Scope discipline

This closes gaps in confirmed alpha ambitions and their trust requirements. It does not introduce Windows, live collaboration, remote execution, additional first-party provider implementations, or a new VCS. UX remains exploratory. A complete specification cannot substitute for implementation evidence or discovery results.

## Agent pickup refinement

A second pass expands 46 features to 52 with six ownership splits: MAP-07 source derivation and MAP-08 semantic editing/navigation are separated from MAP-05 domain contracts; RUN-05 restart and RUN-06 scheduling are separated from RUN-03 cancellation; FMT-04 migration is separated from FMT-03 inspection; ACT-07 annotation is separated from ACT-06 launching alternatives. Earlier counts above describe the prior revision.

UX-01, DSK-01, and FMT-01 now have concrete Ready handoffs with output paths, current repository context, startup steps, behavioral examples, verification procedures, and delegated decision limits. Downstream tickets explicitly identify missing accepted artifacts instead of pretending future interfaces exist. The pickup policy and AGENTS.md require successor enrichment before predecessor completion and a reviewed gate before Ready. Structural validation does not establish semantic trust or prove a task’s tests passed.

## Human evidence before choosing an interaction model

Three discovery features bring the roadmap to 55. UX-05 separates the human
baseline from UX-01's assisted feasibility run. UX-02 still compares concepts.
UX-06 applies that comparison to one real change before UX-03 records a
direction. UX-07 can run alongside UX-02 after UX-05. It tests the benefit
and cost of history over repeated changes. UX-04 retains delayed transfer
testing and REL-03 retains integrated self-development on the native product.
Negative findings are valid research outcomes. A missing run is an open gate.
