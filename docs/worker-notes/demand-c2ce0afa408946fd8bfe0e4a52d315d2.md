# Worker notes demand-c2ce0afa
- Plan: fix the open gate failures on the MATLAB branch: gen_mex.py line length, miss_hit line length in test_vector_args.m, mex_core.c null deref and run_vector complexity, rustfmt of tests/matlab_coverage.rs.
- Run only the focused checks (gen_mex --check, rustfmt, gcc MEX warnings, coverage test), not the full gate.
- Done: split run_vector in mex_core.c (analyzer and complexity), bounded input loop, to_counts NULL guard, shortened test_vector_args.m comment.
- Checks passed: gen_mex --check, gcc MEX warnings, clang-tidy, mh_style/lint/metric, matlab_coverage test, check_lints.py, ruff.
- Next: check_pages.py and commit.
