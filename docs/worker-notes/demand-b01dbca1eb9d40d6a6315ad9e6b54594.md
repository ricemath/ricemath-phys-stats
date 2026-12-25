# Worker notes demand-b01dbca1eb9d40d6a6315ad9e6b54594
- Plan: add cash, cstat, cstat_expected, wstat to matlab/ with vector-arg call form via tools/matlab/ table, gen_mex.py and mex_core.c.
- Tests first: compare to tests/data/fraction_cash.tsv; coverage test reading capi/include headers.
- Docs: matlab user page, docs/pages/functions.md, CHANGELOG.md line.
- Only run focused tests (no whole gate).
