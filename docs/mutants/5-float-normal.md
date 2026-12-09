Mutants not caught before this row: 12; killed by this row: 0; listed as equivalent: 12.

# Mutants in float, normal, poisson, asymptotic, counting and lee

Source: cargo-mutants 27.1.0 on `src/float.rs`, `src/normal.rs`, `src/poisson.rs`,
`src/asymptotic.rs`, `src/counting.rs` and `src/lee.rs`. Each place was found again by its
function and its operator; the line numbers below agree with the code at the head of this row.

## Equivalent mutants

| Location | Mutation | Why no test can tell it from the real code |
| --- | --- | --- |
| `src/float.rs:127:21` (`f64_to_f32`) | `\|` to `^` | `fraction >> 29` is below `2^23`, so it has no bit in common with `0x7f80_0000`, and OR equals XOR for disjoint bits. |
| `src/float.rs:134:41` (`f64_to_f32`) | `\|` to `^` | `fraction` is masked to the low 52 bits, so it has no bit in common with `1 << 52`. |
| `src/float.rs:135:21` (`f64_to_f32`) | `<` to `<=` | At `exponent == 897` the subnormal branch computes `round_significand(significand, 926 - 897)`, which is `round_significand(significand, 29)`, and the normal branch adds `(897 - 897) << 23 == 0` to the same value. |
| `src/float.rs:145:42` (`f64_to_f32`) | `\|` to `^` | `sign` holds only bit 31 and every `magnitude` value is at most `0x7fff_ffff`, so the bits are disjoint. |
| `src/float.rs:156:29` (`f32_to_f64`) | `\|` to `^` | `sign` holds only bit 63 and `0x7ff8_0000_0000_0000` has bit 63 clear, so the bits are disjoint. |
| `src/normal.rs:125:28` (`z_from_p`) | `>` to `>=` | At `p == 0.5` both branches give `r == 0.5`, and the next test `r >= HALF` returns `Ok(ZERO)` before `negate` is read (pinned by `z_from_p_at_one_half_f64` and `_f32` in `tests/mutants_5_float_normal.rs`). |
| `src/normal.rs:140:18` (`z_from_p`) | `<` to `<=` | When `z_new == z` the assignment `z = z_new` changes nothing, so every later pass computes the same `z_new` and the loop ends after 100 passes with the same `z`; only the time changes. |
| `src/poisson.rs:223:13` (`lower`) | `>` to `>=` | `k` is a `u32`, so with `>=` the loop runs once more at `k == 0`, where `t = t * 0 / mu` is zero, `s` does not change and `0 <= s * EPSILON` breaks before `k -= 1`. |
| `src/poisson.rs:239:13` (`upper`) | `<` to `<=` | The only callers pass `m <= MAX_COUNT + 1` (`check_count` and the doubling bound of `discovery_count`) with `mu <= MAX_MEAN`, so the terms fall below `s * EPSILON` long before `k` reaches `u32::MAX`. |
| `src/asymptotic.rs:147:20` (`cls_from_q`) | `<` to `<=` | The denominator `normal_cdf(..)` falls by several hundred units per input unit at the smallest normal value, so no input gives exactly `MIN_POSITIVE` (checked over 4000 inputs at the boundary by `cls_denominator_never_equals_min_positive_f64` and `_f32`). |
| `src/counting.rs:196:15` (`discovery_count`) | `>` to `>=` | `hi` takes only powers of two, and no power of two equals `MAX_COUNT = 1_000_000` (pinned by `discovery_count_doubling_never_equals_max_count`). |
| `src/lee.rs:115:16` (`trials_factor`) | `<` to `<=` | `p_local = sf(sqrt q)` steps over `MIN_POSITIVE` without hitting it, as the boundary test in `tests/mutants_4_lee.rs` shows. |

## Mutants with a test run over 120 seconds

The code in `src/` is not changed in this row. "No limit" means that the changed line can make the
loop run with no iteration limit. The list of these places is also in the answer of the row.

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| `src/counting.rs:195:12` (`discovery_count`) | `*=` to `/=` | No limit: `hi` becomes 0, `sf(0, b) == 1 > p0` stays true, and `hi > MAX_COUNT` never becomes true. |
| `src/counting.rs:200:14` (`discovery_count`) | `-` to `+` | No limit: the bisection loop has no pass counter, and `hi + lo > 1` stays true when `hi - lo == 1`. |
| `src/counting.rs:200:19` (`discovery_count`) | `>` to `==` | No limit: at `hi - lo == 1` the loop runs with `mid == lo` and no bound changes. |
| `src/counting.rs:200:19` (`discovery_count`) | `>` to `>=` | No limit: same as the line above. |
| `src/counting.rs:201:22` (`discovery_count`) | `+` to `*` | No limit: with `lo == 0`, `mid == 0`, so the bisection can stop changing its bounds. |
| `src/counting.rs:201:28` (`discovery_count`) | `-` to `+` | No limit: `mid` can lie at or above `hi`, so the interval need not shrink. |
| `src/counting.rs:201:28` (`discovery_count`) | `-` to `/` | No limit: `mid` can equal `lo`, so the interval need not shrink. |
| `src/counting.rs:201:34` (`discovery_count`) | `/` to `%` | No limit: `(hi - lo) % 2` is 0 for even widths, so `mid == lo` and the interval does not shrink. |
| `src/float.rs:123:33` (`f64_to_f32`) | `&` to `\|` | `f64_to_f32` has no loop; every `f32` conversion becomes NaN or infinity, and the time is spent in a caller loop that the conversion feeds. |
| `src/float.rs:125:33` (`f64_to_f32`) | `==` to `!=` | `f64_to_f32` has no loop; finite values become NaN, and the time is spent in a caller loop. |
| `src/float.rs:128:24` (`f64_to_f32`) | `>` to `<` | `f64_to_f32` has no loop; most finite values become infinity, and the time is spent in a caller loop. |
| `src/poisson.rs:241:16` (`upper`) | `*` to `+` | Limited: the loop stops at `k == u32::MAX`, but that is about 4.3e9 passes, which is longer than 120 seconds. |
| `src/poisson.rs:242:15` (`upper`) | `+` to `-` | Limited in `upper`: `k` falls to 0 and a division by zero makes `t` infinite, which ends the loop; the time is spent in a caller loop. |

The caller loops for the three `src/float.rs` rows and `src/poisson.rs:242` were not found in this
row; it was not checked which caller loop has no limit.
