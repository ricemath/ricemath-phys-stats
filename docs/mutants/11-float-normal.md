Mutants not caught before this row: 10; killed by this row: 0; listed as equivalent: 10.

# Mutants of float, normal, asymptotic, counting and lee (row 11)

Source list: cargo-mutants 27.1.0 at commit 192f76d63e. Tests: `tests/mutants_11_float_normal.rs`.
Nine mutants are the equivalent ones of `docs/mutants/10-float-normal.md`; the tenth is new
(`cls_from_q`). Each was checked against the code of this row. The tests pin the code facts below; they cannot kill an
equivalent mutant.

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/asymptotic.rs:147 `cls_from_q` | `denominator < T::MIN_POSITIVE` to `<=` | The denominator is `Phi(sqrt(q_asimov) - sqrt(q))`, a computed tail value; it is not exactly `MIN_POSITIVE` for any input, so `<` and `<=` give the same status (the test pins both sides). |
| src/counting.rs:196 `discovery_count` | `hi > MAX_COUNT` to `>=` | `hi` starts at 1 and is only doubled, so it is a power of two and never equals `MAX_COUNT = 1_000_000`. |
| src/float.rs:127 `f64_to_f32` | first `\|` to `^` in `0x7f80_0000 \| (fraction >> 29)` | `fraction >> 29` has only bits 0..22 and `0x7f80_0000` only bits 23..30, so OR and XOR give the same bits. |
| src/float.rs:134 `f64_to_f32` | `(1_u64 << 52) \| fraction` to `^` | `fraction` is masked to bits 0..51, so it never shares bit 52 with the leading one. |
| src/float.rs:135 `f64_to_f32` | `exponent < 897` to `<=` | At `exponent == 897` the subnormal branch gives `round_significand(significand, 29)` and the normal branch adds `(897 - 897) << 23 = 0` to the same value. |
| src/float.rs:145 `f64_to_f32` | `sign \| magnitude` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff`, so the bits never overlap. |
| src/float.rs:156 `f32_to_f64` | `sign \| 0x7ff8_0000_0000_0000` to `^` | `sign` is only bit 63 and the constant has bit 63 clear. |
| src/lee.rs:115 `trials_factor` | `p_local < T::MIN_POSITIVE` to `<=` | `p_local` is `Q(sqrt q)` and no `q` gives exactly `MIN_POSITIVE` (the scan is in `tests/mutants_8_float_normal.rs`). |
| src/normal.rs:125 `z_from_p` | `p > T::HALF` to `>=` | At `p == 0.5` both forms give `r == 0.5`, and `r >= T::HALF` returns `T::ZERO` before `negate` is read. |
| src/normal.rs:140 `z_from_p` | `z_new < z` to `<=` | When `z_new == z` the mutant stores the same value and the loop ends at its 100-pass limit with the same `z`; only the run time changes. |

## Mutants with a test run over 120 seconds (11)

| Location | Mutation | Iteration limit |
|---|---|---|
| src/counting.rs:195 `discovery_count` | `hi *= 2` to `/=` | None. `hi` becomes 0 and stays 0, `sf(0, b) = 1 > p0`, and `hi > MAX_COUNT` is never true. |
| src/counting.rs:200 | `hi - lo` to `hi + lo`; `>` to `==`; `>` to `>=` | None. With `hi - lo == 1`, `mid == lo` and the bisection never moves. |
| src/counting.rs:201 | `+` to `*`; `-` to `+`; `-` to `/`; `/` to `%` | None. `mid` can stay on an end of the bracket, and the loop has no pass count. |
| src/float.rs:123 `f64_to_f32` | `& 0x7ff` to `\| 0x7ff` | No loop in the function; values become NaN and the slow loop is in a caller. |
| src/float.rs:125 `f64_to_f32` | `==` to `!=` | No loop in the function; finite values become NaN and the slow loop is in a caller. |
| src/float.rs:128 `f64_to_f32` | `>` to `<` | No loop in the function; most values become infinity and the slow loop is in a caller. |

The two `discovery_count` loops (src/counting.rs:193 doubling and :200 bisection) have no pass
count, so a changed line there can run with no limit. This row changes no code.
