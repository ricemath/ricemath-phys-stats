Plan: cobol_uncertain_missing.py already exists and reports no missing COBOL forms. Add a pytest coverage test
(tests/test_bdd_cobol_uncertain_coverage.py + feature) with a reasoned exception list and a fake-tree failure proof,
wire into gate.sh, add a generator tools/gen_cobol_uncertain_docs.py (docs/cobol.md, with --check), CHANGELOG line.
Done: test, feature, generator, docs/cobol.md, gate wiring, changelog; lint ok, tests pass. Full gate not run (toolchains).
