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

Derivation: let `n ~ Pois(s + b)` in the signal region and `m ~ Pois(t b)` in an auxiliary region with
`t = b / sigma_b^2`, so that the relative error of `b` is `sigma_b / b`. Without constant terms
`ln L(s, b) = n ln(s + b) - (s + b) + m ln(t b) - t b`. 1. The free fit gives `b^ = m / t`, `s^ = n - m / t`.
For the Asimov data `n = s + b`, `m = t b` these are `s` and `b`. 2. For `s = 0` set the derivative with
respect to `b` to 0: `n / b1 - 1 + m / b1 - t = 0`, thus `b1 = (n + m) / (1 + t)`. The test
`asimov_discovery_z_unc_starting_equation` checks this by central differences. 3. `q0 = -2 ln(L(0, b1) / L(s, b))`
(Cowan et al. (2011), Sections 3.2 and 4.1, with `med Z = sqrt(q0_A)`, Eq. (79)). The linear terms are
`-(1 + t) b1 + (s + b) + t b = 0` because `(1 + t) b1 = n + m = s + b + t b`. What is left is
`q0 = 2 ((s + b) ln((s + b)/b1) + t b ln(b / b1))`. 4. With `D = b^2 + (s + b) sigma_b^2`:
`b1 = D / (b + sigma_b^2)`, so `(s + b)/b1 = (s + b)(b + sigma_b^2) / D = 1 + s b / D = 1 + A` (the product
`(s + b)(b + sigma_b^2)` is `s b + D`), and `b1 / b = 1 + sigma_b^2 s / (b (b + sigma_b^2)) = 1 + B`, thus
`ln(b / b1) = -ln(1 + B)`. With `C = t b = b^2 / sigma_b^2` this is `q0 = 2 ((s + b) ln(1 + A) - C ln(1 + B))`
and `Z0 = sqrt(q0)`, the equation of this section. 5. For `sigma_b -> 0`: `A -> s / b`, `C B -> s`, so `q0` tends to
`2 ((s + b) ln(1 + s/b) - s)`, the value of `asimov_discovery_z` (Cowan et al. (2011), Eq. (97), p. 26).
Cowan et al. (2011) and Cowan (2012) are listed as see-also; no place of them was read.

## asimov_exclusion_z

What it calculates: the median significance with which the background-only data exclude the signal `s`.

Equation: `Z1 = sqrt(-2 b g(s / b))`.

Steps: check `s >= 0`, `b > 0`; `x = s / b`; return `sqrt(-(2 * (b * g(x))))`; `NoValue` when not finite.

Derivation: the Asimov data of the background-only case is `n = b`. The statistic for the hypothesis
`mu = s` is `q = -2 ln( L(s) / L(0) )` with `L(mu) = (mu + b)^n e^-(mu + b) / n!` at `n = b`. Then
`q = -2 [ b ln(s + b) - (s + b) - b ln b + b ] = 2 [ s - b ln(1 + s/b) ] = -2 b g(s / b)`, because
`b g(s/b) = b ln(1 + s/b) - s`. The reported value is `sqrt(q)`.
