Start: failing matlab tests (Missing API entry: count_ratio_interval in docs/matlab.md). Will inspect matlab/ dir and docs, add MATLAB binding/docs for count_ratio_interval.
Plan: add count_ratio_interval/hardness_ratio_interval entries to docs/matlab.md, drop from Not-in-language, update functions.md Languages; verify w/ octave
docs added to matlab.md + functions.md; running octave test_docs, check_pages, matlab_coverage
added matlab/tests/test_count_ratio.m, updated test_replay pattern; octave run_tests FAILURES=0. Committing.
