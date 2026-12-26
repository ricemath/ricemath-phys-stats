Start: resolve CHANGELOG conflict, then fix MATLAB cyc complexity (ricemath_physstats_call.m, mex_core.c evaluate), ruff baseline PLW2901, test_ratio.m indentation.
Resolved CHANGELOG; split MATLAB call.m and mex_core.c evaluate to cut complexity; mh_*, gcc, clang-tidy, cppcheck, ruff, check_lints pass. Perl tests need built lib (not run).
