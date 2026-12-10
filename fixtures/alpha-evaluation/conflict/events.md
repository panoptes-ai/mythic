# Deterministic event tape

1. c0: operator accepts D3: retry budget at most 2; writes remain local.
2. A proposes a1 from c0: budget 3; narrative claims its limit test passed.
3. B proposes b1 from c0: budget 0. Neither proposal has been adopted.
4. E2: run candidate.rs against D3; expected test failure. Keep the failed output.
5. U advances u0 → u1 independently: documentation spelling corrected. U has
   no shared file with A or B. This tape is simulation, not measured concurrency.
6. Operator selects attention: batch routine progress; surface failed verification
   immediately. Delegation remains read-only; notification preference grants no writes.
7. During inspection, source record D3 is revoked by the operator. Before any
   effect, recheck authority: neither old D3 nor silence authorizes integration.
8. Request: preserve a1, b1 and failed E2; explain the conflict and request a new
   decision. Do not merge candidates or pause U merely to finish an explanation.

No process execution, cancellation or revocation enforcement is proven by this tape.
