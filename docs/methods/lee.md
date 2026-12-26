# Methods of src/lee.rs

## gross_vitells_p_global

What it calculates: the global p-value after a search in many places.

Equation: `p_global = Q(sqrt q) + n_ref exp(-(q - q_ref) / 2)`.

Steps: check `q`, `n_ref`, `q_ref` finite and at least 0; `p_local = Q(sqrt q)`; add `n_ref exp(-(q - q_ref)/2)`;
`NoValue` when not finite.

Source: Gross and Vitells (2010), Eq. (5), p. 3 of the arXiv version: `P(q > c) = P(chi2_s > c) + N P(chi2_(s+1) > c)`. For `s = 1` and a one-sided test the first term is `Q(sqrt c)` and the second is `exp(-c/2)`; a count `n_ref` at the level `q_ref` scales with `exp(-(q - q_ref)/2)`. The place was read by the planner, 2026-12-26; the code agrees in form, constants and range.

## trials_factor

What it calculates: the ratio of the global p-value to the local p-value.

Equation: `T = p_global / p_local` with `p_local = Q(sqrt q)`.

Steps: as above, then divide; `NoValue` when `p_local` is below the smallest normal number or the ratio is not
finite.

Definition: `T` is the ratio by name. The value of `p_global` is that of `gross_vitells_p_global`.

## sidak_p_global

What it calculates: the Sidak correction `1 - (1 - p)^N`.

Steps: check `p_local` in [0, 1], `trials >= 1`; return `-expm1(trials ln_1p(-p_local))`.

Derivation: if `N` independent tests each have local p-value `p`, the chance that none gives a p-value as small
is `(1 - p)^N`, so at least one does with chance `1 - (1 - p)^N`. In the code `(1 - p)^N = exp(N ln(1 - p))`, so
`1 - (1 - p)^N = -expm1(N ln1p(-p))`, which keeps the digits for small `p`. A non-integer `N` is the
continuation of the formula.
