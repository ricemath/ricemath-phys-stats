Previously uncaught: 5; killed by this row: 3; equivalent: 2.

## Regression tests

Locations use the current source; the packet used earlier line numbers.
Expected outcomes follow from exact mathematics and the solver contract.
No fixture values were added or changed.

| Location | Mutation | Observable regression test |
| --- | --- | --- |
| `src/asimov.rs:142`, `asimov_discovery_z_unc` | `T::HALF * b` to `T::HALF + b` | Given a positive signal and a background whose square underflows, when significance is computed, then it stays finite and positive in both precisions: `tests/mutants_2_onoff_solve.rs::positive_signal_survives_underflowing_background_square`. |
| `src/solve.rs:52`, `root_decreasing` | `mid <= lo || mid >= hi` to `&&` | Given adjacent endpoints in both midpoint rounding directions, when the solver runs, then it evaluates only the two endpoints and returns the upper endpoint bits: `src/solve.rs::tests::adjacent_bracket_has_no_extra_evaluations`. |
| `src/solve.rs:55`, `root_decreasing` | `value(mid)? > 0` to `>= 0` | Given an exactly representable interior zero, when bisection runs, then it returns that zero bit for bit after 56 evaluations: `src/solve.rs::tests::exact_zero_is_the_smallest_nonpositive_probe`. |

The Asimov input uses `s = 1/4`, `sigma_b = 1`, and `b = 1e-200`
(`f64`) or `1e-30` (`f32`). A positive signal has positive significance.
The intended large-signal branch retains a positive term, while the mutated
branch loses the squared products to underflow and returns zero.

## Equivalent mutants

Equivalence concerns reachable behavior through the crate API; directly testing
an unreachable helper branch would not establish a user-visible regression.

| Location | Mutation | Code fact establishing equivalence |
| --- | --- | --- |
| `src/onoff.rs:223`, `g` (packet line 179) | `x.ln_1p() - x` to `x.ln_1p() + x` | The sole caller `h` calls `g` only when `x.abs() <= T::HALF`, so `g` always takes its series branch and never executes this expression. |
| `src/onoff.rs:223`, `g` (packet line 179) | `x.ln_1p() - x` to `x.ln_1p() / x` | The sole caller `h` calls `g` only when `x.abs() <= T::HALF`, so `g` always takes its series branch and never executes this expression. |

## Timeout review

| Location | Mutation | Iteration limit and termination |
| --- | --- | --- |
| `src/solve.rs:45`, `root_decreasing` | `hi * T::TWO` to `hi + T::TWO` | The bracketing `while` has no iteration limit; addition can stagnate at a finite floating-point value while the callback stays positive, so the nonfinite check need never stop it. |
| `src/solve.rs:45`, `root_decreasing` | `hi * T::TWO` to `hi / T::TWO` | The bracketing `while` has no iteration limit; division can reach zero and remain there while the callback stays positive, so the nonfinite check need never stop it. |

The subsequent bisection loop has a separate limit of 4096 iterations; that
limit does not protect the preceding bracketing loop. No production code was
changed. Neither timeout establishes a defect in the original doubling step:
for a positive finite upper probe, repeated doubling eventually reaches a
nonfinite value if the callback never crosses zero.

`src/solve.rs::tests::no_upper_end_has_bounded_evaluations` checks that the
unchanged doubling step returns `Error::NoValue` after exactly 1025 callback
evaluations for `f64` and 129 for `f32`, starting at zero with an upper probe
of one and a callback that stays positive. These counts follow from the finite
binary exponent ranges, including the initial lower probe. The callback asserts
the bound on every call, so either timeout mutation fails promptly when this
test runs alone. Other existing tests can still enter the mutated loop, so a
whole-suite mutation run can still report TIMEOUT. These two checks are separate
from the five original MISSED mutants counted above.

An isolated cargo-mutants 27.1.0 run selecting `src/solve.rs:45:17` and
`--lib solve::tests::no_upper_end_has_bounded_evaluations` tested both timeout
mutations: **2 caught**, with a passing unmutated baseline.

## Full sweep verification

The repeated full cargo-mutants 27.1.0 sweep tested 255 mutants: 220 caught, 2 missed, 2 timed out, and 31 unviable. The MISSED entries are the two unreachable on/off fallback expressions listed above; the TIMEOUT entries are the two bracketing mutations reviewed above.

The final `tools/gate.sh` run exited successfully with `GATE GREEN`, including
workspace tests, no_std tests, lint checks and the microcontroller build.
