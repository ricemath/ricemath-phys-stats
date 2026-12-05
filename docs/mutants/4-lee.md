Previously uncaught: 1; killed by this row: 0; equivalent: 1.

## Equivalent mutant

| Location | Mutation | Code fact establishing equivalence |
| --- | --- | --- |
| `src/lee.rs:115`, `trials_factor` | `p_local < T::MIN_POSITIVE` to `p_local <= T::MIN_POSITIVE` | `Float` is sealed to `f32` and `f64`, and in both types the decreasing local tail `sf(sqrt(q))` skips `MIN_POSITIVE` between adjacent representable nonnegative `q` values, so the equality case that distinguishes the comparisons is unreachable. |

## Boundary evidence

Given the two adjacent representable statistics at the local-tail underflow
boundary, when the trials factor is evaluated with no up-crossings, then the
normal-tail statistic returns exactly one and the subnormal-tail statistic
returns `Error::NoValue` with reason `local p-value underflows`.
This is checked in `tests/mutants_4_lee.rs` by
`trials_factor_skips_exact_min_positive_f32` and
`trials_factor_skips_exact_min_positive_f64`.

Each test bisects the ordered nonnegative finite floating-point bit patterns
until the two statistics are adjacent, then asserts strict inequalities on
both sides of `MIN_POSITIVE` using the public normal-tail function and the
crate's `Float::sqrt` operation. Monotonicity of the local tail excludes all
statistics outside that adjacent pair; neither endpoint gives equality.
The other arguments do not affect the local tail, and invalid inputs fail
before the comparison. No custom float implementation can supply equality
because the trait is sealed.

These tests record why the mutant remains uncaught; they are boundary
properties rather than a claim to kill an equivalent mutant. The expected
factor one follows from the exact ratio of a positive local p-value to itself;
no fixture value was added or changed. Production code is unchanged.

## Mutation sweep

The repeated cargo-mutants 27.1.0 sweep of `src/lee.rs` tested 36 mutants:
30 caught, 1 missed, 5 unviable, and no timeouts. The sole MISSED entry was
`src/lee.rs:115:16`, replacing `<` with `<=` in `trials_factor`, as documented
above. The mutation command exits 2 because that equivalent mutant survives.

## Validation

Both new tests pass in 0.00 seconds, including in the gate's workspace and
no_std runs. Formatting, clippy, lint standard v1, fixture integrity, and the
microcontroller build pass. No `src/` lines changed.

The full gate was run twice and reached the XLL Wine harness both times,
where the environment rejected Wine's attempt to create its server directory
under read-only `/run/user/1000`. Setting `XDG_RUNTIME_DIR` to a writable
`target/` directory and a direct harness attempt with the variable removed
did not resolve it. Consequently the gate could not reach `GATE GREEN`;
the remaining validation is the XLL Wine harness and the subsequent gate steps
in an environment with a writable Wine runtime directory.
