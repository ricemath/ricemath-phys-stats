Not caught before this row: 24; killed by this row (by hand analysis, cargo-mutants was not run): 15; listed as equivalent or not killed: 9.

Line numbers are those of the current source; the mutant list named older lines.

## Equivalent or not killed

| Location | Mutation | Reason |
| --- | --- | --- |
| src/counting.rs `discovery_count`, `hi > MAX_COUNT` | `>` to `>=` | `hi` is a power of two and `MAX_COUNT` is 1e6, so `hi == MAX_COUNT` never happens. |
| src/poisson.rs `lower`, `while k > 0` | `>` to `>=` | At `k = 0` the term `t * 0 / mu` is 0, so `t <= s * EPSILON` breaks the loop before `k -= 1`. |
| src/poisson.rs `upper`, `while k < u32::MAX` | `<` to `<=` | The term `t` falls below `s * EPSILON` long before `k` reaches `u32::MAX`. |
| src/lee.rs `trials_factor`, `p_local < MIN_POSITIVE` | `<` to `<=` | It needs `Q(sqrt q)` to equal `MIN_POSITIVE` to the last bit; no input is known that does so. |
| src/cls.rs `background_cdf`, `clb < MIN_POSITIVE` | `<` to `<=` | It needs `cdf(n, b)` to equal `MIN_POSITIVE` to the last bit; no input is known that does so. |
| src/cls.rs `cls_expected_limits`, `cdf(n, b) < q` | `<` to `<=` | Tested only when `exp(-ln 2)` is exactly 0.5 (test `cls_expected_limits_median_count_at_an_exact_quantile`); otherwise it needs two values equal to the last bit. |
| src/poisson.rs `bd0`, `d.abs() < sum / 10` | `<` to `<=` | Not killed: at the boundary (x = 11, mu = 9) both branches agree to about one ulp, and no reference without a typed value pins the bits. |
| src/counting.rs `discovery_count`, `hi *= 2` | `*=` to `+=` | The result is the same; only the number of steps before the bracket changes. |
| src/counting.rs `discovery_count`, `hi > MAX_COUNT` | `>` to `>=` with `+=` | `hi` stays odd, so it never equals 1e6. |

## Killed here

`poisson_cdf` and `poisson_sf` at `n == mu` (poisson.rs `<=`, `>=`), `n` limits of `discovery_p_value`, `discovery_count` past 1e6 (`>` to `==`), `g` series (`-` to `+`, `/`), `fc_acceptance` start rank (`+` to `*`), sum equal to `cl` (`<` to `<=`), `mu + b` check, `fc_interval` ratio and grid value at `mu_max` (`>` to `>=`), `z_from_p` at 0.5 and at `MIN_POSITIVE`, `trials_factor` with a subnormal local tail (`<` to `==`).

## Loops that can run without a limit (TIMEOUT list)

- src/fc_poisson.rs `fc_interval`, `k += 1` to `*= 1` style change (`+=` to `*=`): `k` stays 0, and the `loop` has no iteration limit. No code change in this row.
- src/counting.rs `discovery_count`, `while hi - lo > 1` with a wrong `mid` (`/` to `%`, `-` to `+`): `lo` or `hi` may not move, and this loop has no iteration limit. No code change in this row.
- src/fc_poisson.rs `count_floor`, `while hi - lo > 1` with a wrong `mid`: the same, no iteration limit.
- src/fc_poisson.rs `accept`, `while sum < cl`: it stops at `right == u32::MAX`, so it is bounded but takes about 4e9 steps.
- src/poisson.rs `upper`: bounded by `k < u32::MAX`; `lower`: bounded by `k > 0`.
- src/counting.rs `g` and src/poisson.rs `bd0`: the `for` loops have fixed limits (200 and 1000).
- src/cls.rs `cls_expected_limits`: stopped by `n >= MAX_COUNT`; `upper_at` uses `root_decreasing`, which this row did not check for an iteration limit.
