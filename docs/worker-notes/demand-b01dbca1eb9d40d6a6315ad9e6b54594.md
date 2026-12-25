# Worker notes demand-b01dbca1eb9d40d6a6315ad9e6b54594
- Plan: add cash, cstat, cstat_expected, wstat to matlab/ with vector-arg call form via tools/matlab/ table, gen_mex.py and mex_core.c.
- Tests first: compare to tests/data/fraction_cash.tsv; coverage test reading capi/include headers.
- Docs: matlab user page, docs/pages/functions.md, CHANGELOG.md line.
- Only run focused tests (no whole gate).
- Found branch already has matlab files, gen_mex vector table, coverage test, docs. Added MATLAB to functions.md line 883. Now checking generator output and tests.
- Generator --check clean, matlab_coverage 3/3 pass, check_pages ok. Committing; MATLAB .m tests not run (no Octave check here).
