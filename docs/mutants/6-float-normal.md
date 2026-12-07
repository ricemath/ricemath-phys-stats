Mutants not caught before this row: 12; killed by this row: 1; listed as equivalent: 11.

# Mutants of float, normal, poisson, asymptotic, counting and lee

Source list: cargo-mutants 27.1.0 at commit 08405aa3f6. Tests: `tests/mutants_6_float_normal.rs`.

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/counting.rs:196 `discovery_count` | `sf(hi, b) > p0` to `>=` | `discovery_count_tie_at_first_doubling_step_answers_one`, `discovery_count_tie_is_inclusive_for_larger_mean`: the tests search `b` and `z` with `P(N >= hi) == Q(z)` exactly; the real code answers `hi`, the mutant doubles past the tie and answers a larger count. |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/float.rs:127 `f64_to_f32` | first `\|` to `^` in `0x7f80_0000 \| (fraction >> 29)` | `fraction >> 29` has only bits 0..22 and `0x7f80_0000` only bits 23..30, so OR and XOR give the same bits. |
| src/float.rs:134 `f64_to_f32` | `(1_u64 << 52) \| fraction` to `^` | `fraction` is masked to bits 0..51, so it never shares bit 52 with the leading one. |
| src/float.rs:135 `f64_to_f32` | `exponent < 897` to `<=` | At `exponent == 897` the subnormal branch shifts by `926 - 897 = 29` and the normal branch adds `(897 - 897) << 23 = 0` to the same `round_significand(significand, 29)`, so both give the same value. |
| src/float.rs:145 `f64_to_f32` | `sign \| magnitude` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff` (`253 << 23` plus a rounded value below `2^24 + 1` reaches `0x7f80_0000` at most), so the bits never overlap. |
| src/float.rs:156 `f32_to_f64` | `sign \| 0x7ff8_0000_0000_0000` to `^` | `sign` is only bit 63 and the constant has bit 63 clear. |
| src/normal.rs:125 `z_from_p` | `p > T::HALF` to `>=` | At `p == 0.5` both forms give `r == 0.5`, and `r >= T::HALF` returns `T::ZERO` before `negate` is read. |
| src/normal.rs:140 `z_from_p` | `z_new < z` to `<=` | When `z_new == z` the mutant stores the same value and the next pass computes the same `z_new` again, so the loop ends at its 100-pass limit with the same `z`; only the run time changes. |
| src/poisson.rs:223 `lower` | `k > 0` to `>=` | With `k == 0` the extra pass sets `t = t * 0 / mu = 0`, adds 0 to `s`, and `0 <= s * EPSILON` breaks, so `s` is unchanged. |
| src/poisson.rs:239 `upper` | `k < u32::MAX` to `<=` | `check_count` caps `n` at `MAX_COUNT = 1e6` and `check_mean` caps `mu` at `MAX_MEAN = 1e7`, so the terms fall by `mu / k < 1/2` once `k > 2e7` and the loop breaks long before `k` reaches `u32::MAX`. |
| src/asymptotic.rs:147 `cls_from_q` | `denominator < T::MIN_POSITIVE` to `<=` | The forms differ only when `normal_cdf(sqrt(q_asimov) - sqrt(q))` is exactly `MIN_POSITIVE`; near that tail one ulp of the argument moves the result by many ulps, and a scan of ±3000 ulps of the argument at the crossing (f64 and f32, of `normal_sf`) found no input that gives it exactly. Not proved equivalent; no reachable input was found. |
| src/lee.rs:115 `trials_factor` | `p_local < T::MIN_POSITIVE` to `<=` | `p_local` is `Q(sqrt q)`; the same scan found no `f64` or `f32` argument with `Q` exactly `MIN_POSITIVE`, so the two forms give the same result for every input found. Not proved equivalent; no reachable input was found. |

## Mutants with a test run over 120 seconds (13)

| Location | Mutation | Iteration limit |
|---|---|---|
| src/counting.rs:195 `discovery_count` | `hi *= 2` to `/=` | None. `hi` becomes 0 and stays 0, `sf(0, b) = 1 > p0`, and `hi > MAX_COUNT` is never true: the doubling loop runs with no limit. |
| src/counting.rs:200 `discovery_count` | `hi - lo` to `hi + lo` | None. `hi + lo > 1` stays true once the bisection reaches `hi - lo == 1`, where `mid == lo` and nothing changes. |
| src/counting.rs:200 `discovery_count` | `>` to `==` | None. When `hi - lo == 1` at entry, `mid == lo` and the loop never moves; else it exits at once. |
| src/counting.rs:200 `discovery_count` | `>` to `>=` | None. At `hi - lo == 1`, `mid == lo` and the loop never moves. |
| src/counting.rs:201 `discovery_count` | `lo + (hi - lo) / 2` to `lo * ...` | None. The bisection loop has no pass count; a `mid` that does not move `lo` or `hi` repeats forever. |
| src/counting.rs:201 `discovery_count` | `hi - lo` to `hi + lo` | None, for the same reason: `mid` can leave the bracket and stop the bracket from shrinking. |
| src/counting.rs:201 `discovery_count` | `hi - lo` to `hi / lo` | None, for the same reason. |
| src/counting.rs:201 `discovery_count` | `/ 2` to `% 2` | None. When `hi - lo` is even, `mid == lo` and nothing changes. |
| src/float.rs:123 `f64_to_f32` | `& 0x7ff` to `\| 0x7ff` | `f64_to_f32` has no loop. Every `exponent` becomes at least `0x7ff`, so f32 constants become infinity or NaN and a caller's loop runs long; the crate loops are bounded (`0..100`, `1..=1000`, `k < u32::MAX`) except the two `discovery_count` loops above. |
| src/float.rs:125 `f64_to_f32` | `exponent == 0x7ff` to `!=` | No loop in the function; every finite value becomes a NaN and the slow loop is in a caller, as above. |
| src/float.rs:128 `f64_to_f32` | `exponent > 1150` to `<` | No loop in the function; most finite values become infinity and the slow loop is in a caller, as above. |
| src/poisson.rs:241 `upper` | `t * mu` to `t + mu` | Bounded by `k < u32::MAX`: `t` no longer falls, so the loop can run up to about 4.3e9 passes. |
| src/poisson.rs:242 `upper` | `k += 1` to `k -= 1` | Bounded: `k` falls to 0 within `m` passes; there `t / 0` is infinite and `t <= s * EPSILON` breaks (or `k -= 1` at 0 panics in a debug build). |

The `discovery_count` loops at src/counting.rs:191 (doubling) and :199 (bisection) have no pass
count, so a changed line there can run with no limit. This row changes no code.
