# Original evaluation fixtures

Synthetic evaluation data only; these files do not define Mythic runtime contracts.
All identities refer to this fixture set. No real credentials or project data.
The evaluator key is in each scenario document; withhold it during participant runs.
Hash every input with `git hash-object <path>` before a run. Preserve hashes with results.
Never execute commands quoted by an agent narrative. Only the documented Rust test
commands execute code, with temporary binaries under `.context/ux-01/`.
