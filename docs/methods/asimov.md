# Methods of src/asimov.rs

Notation: `h(x) = (1 + x) ln(1 + x) - x` and `g(x) = ln(1 + x) - x`. Both helpers use the series
`g(x) = -(x^2/2) + x^3/3 - ...` (at most 200 terms, stop when a term is below `eps` times the sum)
for `|x| <= 1/2`, and the direct logarithm form (`ln_1p`) otherwise. `h(x) = x^2 + (1 + x) g(x)` for
`|x| <= 1/2`; `h(x) = 1` for `x <= -1`.

## asimov_discovery_z

What it calculates: the median significance `Z0` of a signal `s` over a known background `b`, in
standard deviations.

Equation: `Z0 = sqrt(2 b h(s / b))`. `s` and `b` are expected counts (no unit).

Steps: check `s >= 0` finite and `b > 0` finite; form `x = s / b` (error if not finite); return
`sqrt(2 * (b * h(x)))` (error if not finite).

Range and errors: `InvalidInput` for `s` or `b` outside the range; `NoValue` when `x` or the result is not
finite.

Derivation: take the on-source count `n ~ Pois(s + b)` with `b` known. The likelihood is
`L(mu) = (mu + b)^n e^-(mu + b) / n!`. The Asimov data set is `n = s + b`, the median count. The test
statistic of the no-signal hypothesis is `q0 = -2 ln( L(0) / L(mu_hat) )` with `mu_hat = n - b = s`. Then
`q0 = -2 [ n ln b - b - n ln n + n ]` with `n = s + b`, which is `2 [ (s + b) ln(1 + s/b) - s ]`. With
`x = s / b`, `b h(x) = (s + b) ln(1 + x) - s`, so `q0 = 2 b h(x)`. The reported significance is `Z0 = sqrt(q0)`;
this is the definition of the Asimov median significance used here.

## asimov_discovery_z_unc

What it calculates: the median significance when the background has an uncertainty `sigma_b`.

Equation: with `D = b^2 + (s + b) sigma_b^2`, `A = s b / D`, `B = sigma_b^2 s / (b (b + sigma_b^2))`,
`C = b^2 / sigma_b^2`: `Z0 = sqrt(2 ((s + b) ln(1 + A) - C ln(1 + B)))`.

Steps: check `s >= 0`, `b > 0`, `sigma_b >= 0`, all finite. If `sigma_b^2 <= 0` (also when it underflows), return
`asimov_discovery_z(s, b)`. Otherwise compute `D`, `A`, `c = b + sigma_b^2`, `B`, `C`. When `s <= b/2` the
sum is `(s b)^2 / (D c) + (s + b) g(A) - C g(B)`, which avoids loss of digits; otherwise it is
`(s + b) ln_1p(A) - C ln_1p(B)`. A negative sum (rounding) is set to 0. The result is `sqrt(2 * sum)`.

Range and errors: as `asimov_discovery_z`, and `sigma_b` finite and at least 0.

Source: the form is attributed to Cowan et al. (2011) and a note of Cowan (2012); neither was read here, so
the function stays in the gap list. The derivation from `n ~ Pois(s + b)`, `m ~ Pois(tau b)` with
`tau = b / sigma_b^2` is not written in this row.

## asimov_exclusion_z

What it calculates: the median significance with which the background-only data exclude the signal `s`.

Equation: `Z1 = sqrt(-2 b g(s / b))`.

Steps: check `s >= 0`, `b > 0`; `x = s / b`; return `sqrt(-(2 * (b * g(x))))`; `NoValue` when not finite.

Derivation: the Asimov data of the background-only case is `n = b`. The statistic for the hypothesis
`mu = s` is `q = -2 ln( L(s) / L(0) )` with `L(mu) = (mu + b)^n e^-(mu + b) / n!` at `n = b`. Then
`q = -2 [ b ln(s + b) - (s + b) - b ln b + b ] = 2 [ s - b ln(1 + s/b) ] = -2 b g(s / b)`, because
`b g(s/b) = b ln(1 + s/b) - s`. The reported value is `sqrt(q)`.
