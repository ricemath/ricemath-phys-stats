# Worker notes demand-c2ce0afa
- Plan: fix the open gate failures on the MATLAB branch: gen_mex.py line length, miss_hit line length in test_vector_args.m, mex_core.c null deref and run_vector complexity, rustfmt of tests/matlab_coverage.rs.
- Run only the focused checks (gen_mex --check, rustfmt, gcc MEX warnings, coverage test), not the full gate.
