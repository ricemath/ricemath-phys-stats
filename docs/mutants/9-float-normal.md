Mutants not caught before this row: 12; killed by this row: 2; listed as equivalent: 10.

# Mutants of float, normal, poisson, asymptotic, counting and lee (row 9)

Source list: cargo-mutants 27.1.0 at commit d322ba982d. The new tests are in the test module of
`src/poisson.rs`, because both kills need a private function; this row found no test of the public
functions that kills a mutant of this list, so it has no file under `tests/`. The two killed
mutants were applied by hand and each made its test fail. The tool was not run for this row, so
the tables below come from the source list.

## Killed

Rows 5 to 8 list these two as equivalent for the callers of the crate. A direct call tells them
from the real code.

| Location | Mutation | Test that fails with the mutant |
|---|---|---|
| src/poisson.rs:223 `lower` | `k > 0` to `>=` | `lower_sum_from_zero_has_one_term`: `lower(0, 0)` is 1, and the mutant forms `0 / 0` and then overflows at `k -= 1`; `mu = 0` is outside the stated range `n < mu` of the helper, and `cdf` answers it before the call. |
| src/poisson.rs:239 `upper` | `k < u32::MAX` to `<=` | `upper_sum_stops_at_the_largest_count`: with `m = u32::MAX` the mutant overflows at `k += 1`; the public functions never pass so large a count. |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/asymptotic.rs:147 `cls_from_q` | `denominator < T::MIN_POSITIVE` to `<=` | The forms differ only if `normal_cdf` returns exactly `MIN_POSITIVE`, and the scan recorded by row 8 found no such argument (a bounded scan, not a proof, for `f64`). |
| src/counting.rs:196 `discovery_count` | `hi > MAX_COUNT` to `>=` | `hi` starts at 1 and is only doubled, so it is a power of two and never equals `MAX_COUNT = 1_000_000`. |
| src/float.rs:127 `f64_to_f32` | first `\|` to `^` | `fraction >> 29` has only bits 0 to 22 and `0x7f80_0000` only bits 23 to 30, so OR and XOR give the same bits. |
| src/float.rs:134 `f64_to_f32` | `\|` to `^` | `fraction` is masked to bits 0 to 51, so it never shares bit 52 with the leading one. |
| src/float.rs:135 `f64_to_f32` | `exponent < 897` to `<=` | At `exponent == 897` the shift is `926 - 897 = 29` and the other branch adds `0 << 23` to the same `round_significand(significand, 29)`. |
| src/float.rs:145 `f64_to_f32` | `sign \| magnitude` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff`, so the bits never overlap. |
| src/float.rs:156 `f32_to_f64` | `sign \| 0x7ff8_0000_0000_0000` to `^` | `sign` is only bit 63 and the constant has bit 63 clear. |
| src/lee.rs:115 `trials_factor` | `p_local < T::MIN_POSITIVE` to `<=` | The forms differ only if `sf(sqrt q)` returns exactly `MIN_POSITIVE`, and the scan recorded by row 8 found no such `q` (a bounded scan, not a proof, for `f64`). |
| src/normal.rs:125 `z_from_p` | `p > T::HALF` to `>=` | At `p == 0.5` both forms give `r == 0.5`, and `r >= T::HALF` returns zero before `negate` is read. |
| src/normal.rs:140 `z_from_p` | `z_new < z` to `<=` | When `z_new == z` the mutant stores the same value on each pass until the limit of 100 passes, so only the run time changes. |

## Mutants with a test run over 120 seconds (13)

| Location | Mutation | Iteration limit |
|---|---|---|
| src/counting.rs:195 `discovery_count` | `*=` to `/=` | No: `hi` becomes 0 and stays 0, so `hi > MAX_COUNT` is never true. |
| src/counting.rs:200 `discovery_count` | `-` to `+` | No: `hi + lo > 1` stays true when the bracket has width 1 and no end moves. |
| src/counting.rs:200 `discovery_count` | `>` to `==` | No: at width 1, `mid == lo` and the loop has no pass count. |
| src/counting.rs:200 `discovery_count` | `>` to `>=` | No: at width 1, `mid == lo` and the loop has no pass count. |
| src/counting.rs:201 `discovery_count` | `+` to `*` | No: with `lo == 0`, `mid` is 0 and the bracket does not shrink. |
| src/counting.rs:201 `discovery_count` | `-` to `+` | No: `mid` can leave the bracket, and the loop has no pass count. |
| src/counting.rs:201 `discovery_count` | `-` to `/` | No: `mid` can equal `lo`, and the loop has no pass count. |
| src/counting.rs:201 `discovery_count` | `/` to `%` | No: an even width gives `mid == lo`, and the bracket does not shrink. |
| src/float.rs:123 `f64_to_f32` | `&` to `\|` | The function has no loop; a NaN from `from_u32` can keep `upper` running to its limit `k < u32::MAX`. |
| src/float.rs:125 `f64_to_f32` | `==` to `!=` | The function has no loop; a NaN from `from_u32` can keep `upper` running to its limit `k < u32::MAX`. |
| src/float.rs:128 `f64_to_f32` | `>` to `<` | The function has no loop; the slow loop is in a caller of the conversion, and this row did not find which one. |
| src/poisson.rs:241 `upper` | `t * mu` to `t + mu` | Yes: `k < u32::MAX`, about 4.3e9 passes. |
| src/poisson.rs:242 `upper` | `s + t` to `s - t` | Yes: `k < u32::MAX`, about 4.3e9 passes. |

The two loops of `discovery_count` (src/counting.rs:193 and :200) have no limit under a changed
line. This row changes no library code.
