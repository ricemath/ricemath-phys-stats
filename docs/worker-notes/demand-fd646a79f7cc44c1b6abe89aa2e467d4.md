Review failed: gate exit 1 because MANIFEST sha256 of formulas.py and gen_fixtures.py differed after the lint edits.
Fix (owner rule R2): update only those two sha256 lines in tests/fixtures/MANIFEST; generator not run; fixture files untouched.
Next: run tools/gate.sh.
