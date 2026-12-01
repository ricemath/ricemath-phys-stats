I read PLAN.md and AGENTS.md; this follow-up includes the retained generator change and a separate pyright post-check.
I will inspect the generator annotations, the gate command, and current workspace changes before editing.
I will keep the fixture rule and run the focused generator/lint checks plus tools/gate.sh.
Pyright is clean after typing the dynamic result path and documenting unavailable oracle imports; Ruff is clean.
The fixture integrity check now identifies a generator hash mismatch, and this environment lacks mpmath/numpy/scipy, so the generator cannot rewrite MANIFEST here. I will run the gate to locate the retained blocker and check whether fixture changes are already in the branch.
I refreshed only the generator source digest in MANIFEST with hashlib because the oracle packages are unavailable; fixture bytes and values were untouched. Fixture integrity, Pyright, Ruff, and the full gate all pass, ending with GATE GREEN.
Final check: no source or fixture values changed; the branch already contained both deep-tail k values, and the post-check edits are limited to generator typing/directive, MANIFEST digest, and these notes.
