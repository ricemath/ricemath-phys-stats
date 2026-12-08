Mutants not caught before this row: 12; killed by this row: 0; listed as equivalent: 12.

# Mutants of float, normal, poisson, asymptotic, counting and lee (row 8)

Source list: cargo-mutants 27.1.0 at commit 8a9700146f. Tests: `tests/mutants_8_float_normal.rs`.
The line numbers of the list match the code of this row. The list is the same as the list of row 7;
each line was checked against the code of this row. The tests of this row scan the floats next
to the two `MIN_POSITIVE` crossings and check the status on each side; they cannot kill an
equivalent mutant.

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/asymptotic.rs:147 `cls_from_q` | `denominator < T::MIN_POSITIVE` to `<=` | The forms differ only when `normal_cdf(sqrt(q_asimov) - sqrt(q))` is exactly `MIN_POSITIVE`, and no argument gives that value: a scan of every `f32` in `[-14.5, -12]` and of 8e6 `f64` ulps around the crossing near `-37.52` found none (the steep tail moves the result by many ulps per ulp of the argument); `tests/mutants_8_float_normal.rs` checks a window of the scan. |
| src/counting.rs:196 `discovery_count` | `hi > MAX_COUNT` to `>=` | `hi` starts at 1 and is only doubled, so it is a power of two and never equals `MAX_COUNT = 1_000_000`. |
| src/float.rs:127 `f64_to_f32` | first `\|` to `^` in `0x7f80_0000 \| (fraction >> 29)` | `fraction >> 29` has only bits 0..22 and `0x7f80_0000` only bits 23..30, so OR and XOR give the same bits. |
| src/float.rs:134 `f64_to_f32` | `(1_u64 << 52) \| fraction` to `^` | `fraction` is masked to bits 0..51, so it never shares bit 52 with the leading one. |
| src/float.rs:135 `f64_to_f32` | `exponent < 897` to `<=` | At `exponent == 897` the subnormal branch gives `round_significand(significand, 926 - 897 = 29)` and the normal branch adds `(897 - 897) << 23 = 0` to the same value. |
| src/float.rs:145 `f64_to_f32` | `sign \| magnitude` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff`, so the bits never overlap. |
| src/float.rs:156 `f32_to_f64` | `sign \| 0x7ff8_0000_0000_0000` to `^` | `sign` is only bit 63 and the constant has bit 63 clear. |
| src/lee.rs:115 `trials_factor` | `p_local < T::MIN_POSITIVE` to `<=` | `p_local` is `Q(sqrt q)`, and no `q` gives exactly `MIN_POSITIVE`: a scan of every `f32` `q` in `[100, 300]` and of 8e6 `f64` ulps around the crossing near `q = 1407.7` found none; `tests/mutants_8_float_normal.rs` checks a window of the scan. |
| src/normal.rs:125 `z_from_p` | `p > T::HALF` to `>=` | At `p == 0.5` both forms give `r == 0.5`, and `r >= T::HALF` returns `T::ZERO` before `negate` is read. |
| src/normal.rs:140 `z_from_p` | `z_new < z` to `<=` | When `z_new == z` the mutant stores the same value, the next pass computes the same `z_new`, and the loop ends at its 100-pass limit with the same `z`; only the run time changes. |
| src/poisson.rs:223 `lower` | `k > 0` to `>=` | With `k == 0` the extra pass sets `t = t * 0 / mu = 0`, adds 0 to `s`, and `0 <= s * EPSILON` breaks before `k -= 1`, so `s` is unchanged. |
| src/poisson.rs:239 `upper` | `k < u32::MAX` to `<=` | `check_count` caps `n` at `1e6` and `check_mean` caps `mu` at `1e7`, so the terms fall by `mu / k < 1/2` once `k > 2e7` and the loop breaks long before `k` reaches `u32::MAX`. |

## Mutants with a test run over 120 seconds (13)

| Location | Mutation | Iteration limit |
|---|---|---|
| src/counting.rs:195 `discovery_count` | `hi *= 2` to `/=` | None. `hi` becomes 0 and stays 0, `sf(0, b) = 1 > p0`, and `hi > MAX_COUNT` is never true: the doubling loop runs with no limit. |
| src/counting.rs:200 `discovery_count` | `hi - lo` to `hi + lo` | None. `hi + lo > 1` stays true when the bracket is `hi - lo == 1`, where `mid == lo` and nothing changes. |
| src/counting.rs:200 `discovery_count` | `>` to `==` | None. With `hi - lo == 1`, `mid == lo`; when `sf(lo, b) > p0` the loop never moves. |
| src/counting.rs:200 `discovery_count` | `>` to `>=` | None. With `hi - lo == 1`, `mid == lo` and the loop never moves when `sf(lo, b) > p0`. |
| src/counting.rs:201 `discovery_count` | `lo + (hi - lo) / 2` to `lo * ...` | None. The bisection loop has no pass count; a `mid` that moves neither end repeats forever. |
| src/counting.rs:201 `discovery_count` | `hi - lo` to `hi + lo` | None, for the same reason: `mid` can leave the bracket and stop it from shrinking. |
| src/counting.rs:201 `discovery_count` | `hi - lo` to `hi / lo` | None, for the same reason. |
| src/counting.rs:201 `discovery_count` | `/ 2` to `% 2` | None. When `hi - lo` is even, `mid == lo` and nothing changes. |
| src/float.rs:123 `f64_to_f32` | `& 0x7ff` to `\| 0x7ff` | `f64_to_f32` has no loop. Every `exponent` becomes at least `0x7ff`, so `f32` constants become NaN and a caller's loop runs long; the crate loops are bounded (`0..100`, `k < u32::MAX`) except the two `discovery_count` loops. |
| src/float.rs:125 `f64_to_f32` | `exponent == 0x7ff` to `!=` | No loop in the function; every finite value becomes a NaN and the slow loop is in a caller, as above. |
| src/float.rs:128 `f64_to_f32` | `exponent > 1150` to `<` | No loop in the function; most finite values become infinity and the slow loop is in a caller, as above. |
| src/poisson.rs:241 `upper` | `t * mu` to `t + mu` | Bounded by `k < u32::MAX`: `t` falls only like `mu / k`, so the tolerance is not met and the loop runs up to about 4.3e9 passes. |
| src/poisson.rs:242 `upper` | `s + t` to `s - t` | Bounded by `k < u32::MAX`: `s` becomes 0 and then negative, so `t <= s * EPSILON` is never true and the loop runs up to about 4.3e9 passes. |

The `discovery_count` loops at src/counting.rs:193 (doubling) and :200 (bisection) have no pass
count, so a changed line there can run with no limit. This row changes no code.
