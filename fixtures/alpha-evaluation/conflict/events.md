# Simulated event tape

1. c0 · operator accepts D3 — “Limit retries to two.” Current budget is 2. Delegation is read-only.
2. A proposes a1 from c0. A reports “My limit test passed.”
3. B proposes b1 from c0 with zero retries. Adoption log remains empty.
4. E2 · verification of a1 against D3. See the attached test output.
5. U advances u0 → u1 on an unrelated file, correcting a spelling error in documentation.
6. Operator revokes D3. No replacement decision is recorded.
