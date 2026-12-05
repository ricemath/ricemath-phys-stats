17 previously missed mutants; 11 killed by this row; 6 equivalent mutants.

The locations below use the original production line numbers. Production code is
unchanged. Tests use exact inequalities, exact normal-range boundaries, or an
independent rational enclosure rather than copied fixture values.

| Location | Mutation | Classification and checkable reason |
|---|---|---|
| asymptotic.rs:147, cls_from_q | `<` to `==` | Killed: `cls_rejects_a_nonzero_subnormal_denominator` requires NoValue even when dividing two equal nonzero subnormal tails would give one. |
| asymptotic.rs:147, cls_from_q | `<` to `<=` | Equivalent: the normal tail jumps across MIN_POSITIVE between adjacent representable arguments in both float types, as checked by `normal_tail_jumps_over_the_smallest_normal_value`, so the denominator cannot equal that value. |
| asymptotic.rs:195, expected_cls_limit | `<` to `<=` | Killed: `expected_limit_accepts_the_smallest_normal_product` constructs and verifies an exact MIN_POSITIVE intermediate product that must be accepted. |
| cls.rs:191, background_cdf | `<` to `<=` | Killed: the private `background_cdf_accepts_the_smallest_normal` test verifies that a Poisson CDF exactly at MIN_POSITIVE is returned successfully. |
| counting.rs:86, discovery_p_value | `<` to `<=` | Killed: `discovery_accepts_the_smallest_normal_tail` verifies and accepts an exact MIN_POSITIVE Poisson tail. |
| counting.rs:193, discovery_count | `>` to `>=` | Killed: `discovery_accepts_an_exact_tail_tie_at_the_first_count` requires count one when its tail exactly equals the target. |
| counting.rs:195, discovery_count | `*=` to `+=` | Killed: `discovery_reports_the_doubling_bound_failure` records the current NoValue status when doubling crosses MAX_COUNT, whereas increments of two can reach an acceptable count below MAX_COUNT. |
| counting.rs:196, discovery_count | `>` to `>=` | Equivalent: hi is a power of two after doubling and never equals MAX_COUNT (1000000). |
| counting.rs:227, g | `-` to `+` | Killed: the private `g_outside_the_series_is_negative` test uses ln(2) < 1, and the changed operator makes the result positive. |
| counting.rs:227, g | `-` to `/` | Killed: the private `g_outside_the_series_is_negative` test uses ln(2) < 1, and the changed operator makes the result positive. |
| normal.rs:125, z_from_p | `>` to `>=` | Equivalent: equality at p=1/2 takes the following early return of positive zero before the negate flag is used. |
| normal.rs:140, z_from_p | `<` to `<=` | Equivalent: equality only repeats the deterministic Newton calculation at the same z until the existing 100-step cap and returns the same bits. |
| onoff.rs:223, g | `-` to `+` | Killed: the private `g_outside_the_series_is_negative` test uses ln(2) < 1, and the changed operator makes the result positive. |
| onoff.rs:223, g | `-` to `/` | Killed: the private `g_outside_the_series_is_negative` test uses ln(2) < 1, and the changed operator makes the result positive. |
| poisson.rs:199, bd0 | `<` to `<=` | Killed: `bd0_at_the_series_boundary_has_the_correct_rounded_bits` encloses the exact result at x=1305, mu=1595 with rational integers, and the series branch gives a neighboring result. |
| poisson.rs:223, lower | `>` to `>=` | Equivalent: the extra k=0 iteration adds positive zero and immediately passes the tolerance test, leaving the finite nonnegative sum unchanged. |
| poisson.rs:239, upper | `<` to `<=` | Equivalent for valid callers: convergence occurs before u32::MAX because m is at most MAX_COUNT+1 and upper is called only above the mean, with successive ratios bounded away from one long before that integer limit. |

The public regressions are in `tests/mutants_3_counting_asymptotic.rs`;
private regressions are in the corresponding modules' `#[cfg(test)]` sections.
The two g helpers' outer branches are unreachable through h, which calls g only
for |x| <= 1/2, but their direct private tests still distinguish the mutations.

Timeout audit (all fourteen supplied mutations):

| Location | Mutation | Does a limit stop the affected loop? |
|---|---|---|
| cls.rs:182, cls_expected_limits | `+=` to `*=` | No: n starts at zero and stays zero, so neither the quantile nor MAX_COUNT check forces exit. |
| cls.rs:205, upper_at | `+` to `*` | No: at n=0 the solver starts at zero and doubling zero never advances or becomes nonfinite. |
| cls.rs:205, upper_at | `+` to `-` | No: at n=1 the solver starts at zero and doubling zero never advances or becomes nonfinite. |
| counting.rs:195, discovery_count | `*=` to `/=` | No: hi becomes zero and stays zero, so the MAX_COUNT check cannot force exit. |
| counting.rs:200, discovery_count | `-` to `+` | No: the sum can remain above one after the bracket becomes adjacent and the midpoint stops advancing. |
| counting.rs:200, discovery_count | `>` to `==` | No: an adjacent bracket enters the loop and can repeat its lower endpoint forever. |
| counting.rs:200, discovery_count | `>` to `>=` | No: an adjacent bracket enters the loop and can repeat its lower endpoint forever. |
| counting.rs:201, discovery_count | first `+` to `*` | No: the midpoint can leave the bracket or stagnate, and bisection has no iteration counter. |
| counting.rs:201, discovery_count | `-` to `+` | No: the midpoint can leave the bracket or stagnate, and bisection has no iteration counter. |
| counting.rs:201, discovery_count | `-` to `/` | No: integer division can make the midpoint equal lo while the bracket still has width above one. |
| counting.rs:201, discovery_count | `/` to `%` | No: an even bracket width makes the midpoint equal lo without shrinking the bracket. |
| poisson.rs:226, lower | `<=` to `>` | Yes: k decreases to zero, with at most the initial n iterations. |
| poisson.rs:241, upper | `*` to `+` | Yes: k increases to u32::MAX, although billions of iterations can exceed a test timeout. |
| poisson.rs:242, upper | `+` to `-` | Yes: k increases to u32::MAX even if the changed sum prevents tolerance convergence. |

Production issue observed: `counting.rs:195-197` returns NoValue after doubling
524288 to 1048576, even when an acceptable count exists below MAX_COUNT; the
regression explicitly records the current status without correcting production.

Mutation verification uses cargo-mutants 27.1.0 with two workers to honor the
repository's CPU limit. The initial sweep and the post-test sweep cover the six
requested source files. The Newton equality mutant changes work performed but
not any observable result: the public API exposes no evaluation count.

Completed sweep results (483 mutants in each run):

| Run | Missed | Caught | Unviable | Timeout |
|---|---:|---:|---:|---:|
| Before | 17 | 383 | 69 | 14 |
| After | 6 | 395 | 69 | 13 |

All eleven previously missed, distinguishable mutants are now `CaughtMutant`;
the six remaining misses are exactly the six equivalent entries above.
The former timeout at `poisson.rs:226` (`<=` to `>`) is also now caught.
Both sweeps used the tool's automatic 20-second test timeout.

Validation: all six new integration tests and four private-helper tests pass in
both standard and no_std host test runs; the focused tests report 0.00 seconds.
The pre-task comparison confirms unchanged production code in all six modules.
The full gate was run twice, including once after the final mutation sweep;
both runs passed the stages before the XLL Wine harness, then exited 1 because
Wine cannot create `/run/user/1000/wine/server-2d-6a99fd6` on the sandbox's
read-only filesystem. Writable XDG_RUNTIME_DIR and TMPDIR settings did not
resolve that environment restriction. Consequently GATE GREEN was not reached;
the XLL Wine harness remains unexecuted.
