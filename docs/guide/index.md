# Choose a statistics function for a counting experiment

Find Rust functions for Poisson counting experiments: probabilities, Gaussian significance in sigma, signal confidence limits in expected events, on/off analysis and global p-values.

## What you can compute

The groups follow the [README](../../README.md#what-you-can-compute). Each page includes a runnable example, input domains and units, errors, validation results and pitfalls.

- [Convert Gaussian p-values and one-sided significances](gaussian-p-values-and-significances.md): Convert between a one-sided p-value and Z, or evaluate normal upper and lower tails.
- [Compute Poisson probabilities and Garwood confidence limits](poisson-probabilities-and-confidence-limits.md): Evaluate event probabilities and classical limits on a Poisson mean without background subtraction.
- [Compute Asimov discovery and exclusion significance](asimov-discovery-and-exclusion-significance.md): Forecast median sensitivity from expected signal and background, including discovery with background uncertainty.
- [Test an observed count against a known background](observed-count-significance.md): Compute an exact discovery p-value, signed likelihood-ratio significance or discovery count threshold.
- [Compute CLs signal limits and expected bands](cls-signal-limits-and-expected-bands.md): Set a signal upper limit with known background or obtain background-only median and sigma bands.
- [Compute Feldman-Cousins Poisson intervals](feldman-cousins-poisson-intervals.md): Construct accepted counts or invert them to a unified signal interval on a supplied grid.
- [Convert asymptotic profile-likelihood statistics to p-values](asymptotic-profile-likelihood-p-values.md): Convert q0, q_mu or q-tilde to p and Z, and compute asymptotic CLs or expected limits.
- [Compute Li-Ma significance and on/off profile likelihood](li-ma-on-off-profile-likelihood.md): Analyse source and background region counts with exposure scaling and a profiled background.
- [Correct for the look-elsewhere effect](look-elsewhere-global-p-values.md): Calculate a Gross-Vitells up-crossing bound and trials factor, or combine independent trials with Sidak.

## Which function do I need?

All functions are available at the crate root. Counts, probabilities and exposure ratios are dimensionless; event means are expressed as expected event counts. Z is a one-sided Gaussian significance in standard deviations, also called sigma.

| Question or search terms | Functions | Guide |
|---|---|---|
| How do I convert p to sigma, Z to p, or evaluate Q(z) and Phi(z)? | `z_from_p`, `normal_sf`, `normal_cdf` | [Gaussian tails and significance](gaussian-p-values-and-significances.md) |
| What is the probability of exactly n events, at most n, or at least n? PMF, CDF, survival function | `poisson_pmf`, `poisson_cdf`, `poisson_sf` | [Poisson probabilities](poisson-probabilities-and-confidence-limits.md) |
| What is a classical Poisson upper bound, lower bound or central Garwood interval? | `upper_limit`, `lower_limit`, `central_interval` | [Poisson confidence limits](poisson-probabilities-and-confidence-limits.md) |
| What median discovery or exclusion sensitivity should I expect? Asimov data, background uncertainty | `asimov_discovery_z`, `asimov_discovery_z_unc`, `asimov_exclusion_z` | [Asimov significance](asimov-discovery-and-exclusion-significance.md) |
| Is my observed count an excess? Exact Poisson p-value, signed likelihood-ratio Z, discovery threshold | `discovery_p_value`, `lr_discovery_z`, `discovery_count` | [Observed-count significance](observed-count-significance.md) |
| What signal can I exclude with known background? Read CLs, CLs+b, CLb, expected bands | `cls_values`, `cls_upper_limit`, `cls_expected_limits` | [Poisson CLs limits](cls-signal-limits-and-expected-bands.md) |
| How do I get a unified confidence interval or an acceptance belt? Feldman-Cousins with background | `fc_interval`, `fc_acceptance` | [Feldman-Cousins intervals](feldman-cousins-poisson-intervals.md) |
| I already have q0, q_mu or q-tilde: what are p and Z? Wilks, Wald, half chi-square | `p_value_from_q`, `p_value_q_tilde` | [Asymptotic profile likelihood](asymptotic-profile-likelihood-p-values.md) |
| I have an Asimov statistic or estimator uncertainty: what are asymptotic CLs and limit bands? Cowan, Cranmer, Gross and Vitells | `cls_from_q`, `expected_cls_limit` | [Asymptotic CLs](asymptotic-profile-likelihood-p-values.md) |
| Background comes from an off region: how significant is the source? Li and Ma, alpha, tau, profile background, q(s) | `li_ma_z`, `onoff_profile_b`, `onoff_q` | [On/off likelihood](li-ma-on-off-profile-likelihood.md) |
| How do I correct a local p-value for a scan or multiple testing? Look-elsewhere, Gross and Vitells, up-crossings, trials factor, Sidak | `gross_vitells_p_global`, `trials_factor`, `sidak_p_global` | [Global p-values](look-elsewhere-global-p-values.md) |

Use the [README function table](../../README.md#find-a-function) for a compact domain and validation comparison. The [plan](../../PLAN.md) records method scope and the [validation report](../validation-report.json) records measured numerical errors. These errors do not validate a model's statistical assumptions.
