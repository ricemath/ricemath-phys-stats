# Ada CLs limits

The native Ada 2022 packages are generic over `Real`, for example `Long_Float`.
See [the Ada guide](../docs/ada.md) for installation and the other functions.

| C header function | Ada call |
| --- | --- |
| `cls_upper_limit` | `Counting.Cls_Upper_Limit (N, B, Cl)` |
| `cls_expected_limits` | `Counting.Cls_Expected_Limits (B, Cl)` |
| `cls_upper_limit_u` | `Uncertain.Cls_Upper_Limit (N, B, Cl)` with `Measured` inputs |
| `cls_upper_limit_propagate` | The same measured overload, with optional `R` and `Gradient` in its result |
| `cls_expected_limits_u` | `Uncertain.Cls_Expected_Limits (B, Cl)` with `Measured` inputs |
| `cls_expected_limits_propagate` | The same measured overload, with optional `R` and per-band gradients |

`N` is an exact `Natural` count. `B` is the expected background count and `Cl`
is a fractional confidence level in `(0, 1)`. Plain results have `Success`,
then `Value` or `Fault`; the expected limits are ordered from minus-two through
plus-two sigma, with the median third. Upper limits allow zero background;
expected limits require positive background.

Measured inputs hold `Value` and `Std_Dev`. The upper-limit result holds its
`Value`, `Std_Dev`, `Note`, and gradient `[d/db, d/dcl]`. Expected-limit results
hold five `Items`; check each item's `Available` before reading these fields.
A quantile jump within two standard deviations of the background makes that
band unavailable. A step at most one percent of the uncertainty gives a
`Near_Limit` note and the larger side's uncertainty inflated by that step.
Correlation defaults to the identity matrix and can be supplied as `R`.
Invalid inputs, deviations and correlation return a failed result.
