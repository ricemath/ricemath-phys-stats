Previously uncaught: 5; killed by this row: 3; equivalent: 2.

## Regression tests

Locations below use the current source; the packet used earlier line numbers.
All expected outcomes follow from exact mathematics or the solver contract; no
fixture values were added or changed.

| Location | Mutation | Observable regression test |
| --- | --- | --- |
| ,  |  to  | Given a positive signal and a positive background whose square underflows, when discovery significance is computed, then it remains finite and positive in both precisions: . |
| ,  |  to  | Given adjacent endpoints in each midpoint rounding direction, when the solver runs, then it evaluates only the two endpoints and returns the upper endpoint bits: . |
| ,  |  to  | Given an exactly representable interior zero, when bisection runs, then it returns that zero bit for bit after 56 evaluations: . |

The Asimov input uses , , and 
() or  (). A positive signal has positive significance.
The intended large-signal branch retains a positive term, while the mutated
branch loses the squared products to underflow and returns zero.
The solver tests exercise observable callback counts as well as return values.

## Equivalent mutants

Equivalence here concerns reachable behavior through the crate API, including
its private helpers called by that API; calling an unreachable helper branch
directly would not establish a user-visible regression.

| Location | Mutation | Code fact establishing equivalence |
| --- | --- | --- |
| ,  (packet line 179) |  to  | The sole caller  calls  only when , so  always takes its series branch and never executes this expression. |
| ,  (packet line 179) |  to  | The sole caller  calls  only when , so  always takes its series branch and never executes this expression. |

## Timeout review

| Location | Mutation | Iteration limit and termination |
| --- | --- | --- |
| ,  |  to  | The bracketing  has no iteration limit; addition can stagnate at a finite floating-point value while the callback stays positive, so the nonfinite check need never stop it. |
| ,  |  to  | The bracketing  has no iteration limit; division can reach zero and remain there while the callback stays positive, so the nonfinite check need never stop it. |

The subsequent bisection loop has a separate limit of 4096 iterations; that
limit does not protect the preceding bracketing loop. No production code was
changed. Neither timeout establishes a defect in the original doubling step:
for a positive finite upper probe, repeated doubling eventually reaches a
nonfinite value if the callback never crosses zero.
