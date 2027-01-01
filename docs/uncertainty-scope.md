# Numbers with uncertainty: scope
**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

Plain numeric calls retain their signatures and result bits. This page maps where a future uncertainty value needs special care. Counts remain exact; only real inputs are candidates for propagation.

## Function inventory

All real inputs below must be finite unless stated otherwise. MIN_POSITIVE is the smallest positive normal value of the chosen type. Small fixed arrays of real results count as records. An integer input stays fixed while a real input varies.

| Function | Decision | Input limits | Seams and source |
|---|---|---|---|
| `normal_sf` | in scope | z may be infinite, never NaN | N; no internal formula switch; [source](../src/normal.rs) |
| `normal_cdf` | in scope | z may be infinite, never NaN | N; no internal formula switch; [source](../src/normal.rs) |
| `z_from_p` | in scope | MIN_POSITIVE <= p < 1 | R at p=0.5; Newton stopping/rounding E; [source](../src/normal.rs) |
| `poisson_pmf` | in scope | integer n in [0,10^6]; mean mu in [0,10^7] | P at mu=0; B at mu=9n/11 and 11n/9; n=0 and n<=15 are fixed integer branches; E; [source](../src/poisson.rs) |
| `poisson_cdf` | in scope | integer n in [0,10^6]; mean mu in [0,10^7] | P at mu=0; C at mu=n; inherited B in starting PMF; E; [source](../src/poisson.rs) |
| `poisson_sf` | in scope | integer n in [0,10^6]; mean mu in [0,10^7] | P at mu=0; C at mu=n; inherited B at the starting count n or n-1; E; n=0 is constant; [source](../src/poisson.rs) |
| `upper_limit` | in scope | integer n in [0,10^6]; 0 < cl < 1 | L implicit Poisson root; inherited P/B/C; solver E; [source](../src/limits.rs) |
| `lower_limit` | in scope | integer n in [0,10^6]; 0 < cl < 1 | L implicit Poisson root; inherited P/B/C; solver E; n=0 is constant zero; [source](../src/limits.rs) |
| `central_interval` | in scope | integer n in [0,10^6]; 0 < cl < 1 | L in each component at level (1+cl)/2; inherited P/B/C; solver E; [source](../src/limits.rs) |
| `asimov_discovery_z` | in scope | finite s>=0, b>0; finite s/b and output | A at s/b=0.5; s=0 endpoint; E; [source](../src/asimov.rs) |
| `asimov_discovery_z_unc` | in scope | finite s>=0, b>0, sigma_b>=0; finite output | U at s=0.5b; G at a=0.5 or bb=0.5; sigma_b squared underflow fallback; q2=0 clamp; E; [source](../src/asimov.rs) |
| `asimov_exclusion_z` | in scope | finite s>=0, b>0; finite s/b and output | A at s/b=0.5; s=0 endpoint; E; [source](../src/asimov.rs) |
| `discovery_p_value` | in scope | integer 1<=n<=10^6; 0<b<=10^7; MIN_POSITIVE<=p<1 | C/B/R inherited through Poisson SF and inverse normal; error boundary E; [source](../src/counting.rs) |
| `lr_discovery_z` | in scope | integer n in [0,10^6]; 0<b<=10^7; finite excess ratio and output | D at b=n sign change; G at (n-b)/b=+/-0.5; h at -1 only approached as b grows; n=0 fixed; E; [source](../src/counting.rs) |
| `discovery_count` | out of scope: integer output; real b,z change a discrete count | not applicable | Q threshold SF(n,b)=Q(z); no real-valued propagation; [source](../src/counting.rs) |
| `cls_values` | in scope | integer n in [0,10^6]; s,b>=0; s+b<=10^7; CDF(n,b)>=MIN_POSITIVE | C/B/P in CDF(n,b) and CDF(n,s+b); E; [source](../src/cls.rs) |
| `cls_upper_limit` | in scope | integer n in [0,10^6]; 0<=b<=10^7; 0<cl<1; CDF(n,b)>=MIN_POSITIVE | L implicit CDF ratio root; C/B/P inherited; solver E; [source](../src/cls.rs) |
| `cls_expected_limits` | in scope | 0<b<=10^7; 0<cl<1; quantile counts <=10^6; valid component limits | Q at CDF(k,b)=Phi(j), j=-2,-1,0,1,2; each component also L/C/B/P/E; [source](../src/cls.rs) |
| `fc_acceptance` | out of scope: integer count range; ranked discrete acceptance set | not applicable | F rank ties, floor(mu+b), cumulative coverage=cl; [source](../src/fc_poisson.rs) |
| `fc_interval` | in scope | integer n in [0,10^6]; 0<=b<=10^7; 0<cl<1; step>0; mu_max>=0; mu_max/step<=10^6; each grid mu+b<=10^7 | F rank/coverage changes at each grid point; grid count changes at mu_max=k*step; interval touching last grid point or empty is an error; [source](../src/fc_poisson.rs) |
| `p_value_from_q` | in scope | finite q>=0 | T endpoint q=0 square root; normal tail N/E; [source](../src/asymptotic.rs) |
| `p_value_q_tilde` | in scope | finite q>=0, m=mu_over_sigma>0; finite z | T at q=m^2, endpoint q=0; N/E; [source](../src/asymptotic.rs) |
| `cls_from_q` | in scope | finite q,q_asimov>=0; Phi(sqrt(q_asimov)-sqrt(q))>=MIN_POSITIVE; finite ratio | T endpoints in both square roots; N/E; [source](../src/asymptotic.rs) |
| `expected_cls_limit` | in scope | finite sigma>0, 0<cl<1, finite n_sigma; MIN_POSITIVE<=(1-cl)*Phi(n_sigma)<1; finite output | R when derived p=0.5; N/E; [source](../src/asymptotic.rs) |
| `li_ma_z` | in scope | integer n_on,n_off in [0,10^6]; finite alpha>0; finite output | D at alpha=n_on/n_off; G at rel_on or rel_off=+/-0.5; h=-1 for zero counts; total count zero is constant; E; [source](../src/onoff.rs) |
| `onoff_profile_b` | in scope | integer n_on,n_off in [0,10^6]; finite tau>0, s>=0; finite output | O at (1+tau)*s=n_on+n_off; n_off=0 gives clamp max(N/(1+tau)-s,0); E; [source](../src/onoff.rs) |
| `onoff_q` | in scope | same limits as onoff_profile_b; positive expected counts for nonzero observed counts; finite output | O inherited; G at (n-e)/e=+/-0.5; fixed zero-count term; e=0 error if n>0; E; [source](../src/onoff.rs) |
| `gross_vitells_p_global` | in scope | finite q,n_ref,q_ref>=0; finite up-crossing term | V at Q(sqrt(q))+n_ref*exp(-(q-q_ref)/2)=1; T endpoint q=0; E; [source](../src/lee.rs) |
| `trials_factor` | in scope | same as gross_vitells_p_global; Q(sqrt(q))>=MIN_POSITIVE; finite ratio | V inherited with division by local tail; T endpoint q=0; E; [source](../src/lee.rs) |
| `sidak_p_global` | in scope | finite p_local in [0,1]; finite trials>=1 | S endpoints p_local=0,1; no interior formula switch; E; [source](../src/lee.rs) |
| `normal_sf_u` | in scope | z may be infinite, never NaN | N; uncertain form of normal_sf; [source](../src/normal.rs) |
| `normal_cdf_u` | in scope | z may be infinite, never NaN | N; uncertain form of normal_cdf; [source](../src/normal.rs) |
| `z_from_p_u` | in scope | MIN_POSITIVE <= p < 1 | R at p=0.5; near_limit at the range edge; uncertain form of z_from_p; [source](../src/normal.rs) |
| `normal_sf_propagate` | in scope | z may be infinite, never NaN | N; gradient form of normal_sf_u; [source](../src/normal.rs) |
| `normal_cdf_propagate` | in scope | z may be infinite, never NaN | N; gradient form of normal_cdf_u; [source](../src/normal.rs) |
| `z_from_p_propagate` | in scope | MIN_POSITIVE <= p < 1 | R at p=0.5; gradient form of z_from_p_u; [source](../src/normal.rs) |
| `poisson_pmf_u` | in scope | integer n in [0,10^6]; mean mu in [0,10^7] | smooth; near_limit at the range edge; exact slope; uncertain form of poisson_pmf; [source](../src/poisson.rs) |
| `poisson_pmf_propagate` | in scope | integer n in [0,10^6]; mean mu in [0,10^7] | smooth; near_limit at the range edge; exact slope; gradient form of poisson_pmf_u; [source](../src/poisson.rs) |
| `poisson_cdf_u` | in scope | integer n in [0,10^6]; mean mu in [0,10^7] | smooth; near_limit at the range edge; exact slope; uncertain form of poisson_cdf; [source](../src/poisson.rs) |
| `poisson_cdf_propagate` | in scope | integer n in [0,10^6]; mean mu in [0,10^7] | smooth; near_limit at the range edge; exact slope; gradient form of poisson_cdf_u; [source](../src/poisson.rs) |
| `poisson_sf_u` | in scope | integer n in [0,10^6]; mean mu in [0,10^7] | smooth; near_limit at the range edge; exact slope; uncertain form of poisson_sf; [source](../src/poisson.rs) |
| `poisson_sf_propagate` | in scope | integer n in [0,10^6]; mean mu in [0,10^7] | smooth; near_limit at the range edge; exact slope; gradient form of poisson_sf_u; [source](../src/poisson.rs) |
| `upper_limit_u` | in scope | integer n in [0,10^6]; 0 < cl < 1 | smooth; near_limit at the range edge; exact slope; implicit derivative of the root; uncertain form of upper_limit; [source](../src/limits.rs) |
| `upper_limit_propagate` | in scope | integer n in [0,10^6]; 0 < cl < 1 | smooth; near_limit at the range edge; exact slope; implicit derivative of the root; gradient form of upper_limit_u; [source](../src/limits.rs) |
| `lower_limit_u` | in scope | integer n in [0,10^6]; 0 < cl < 1 | smooth; near_limit at the range edge; exact slope; implicit derivative of the root; uncertain form of lower_limit; [source](../src/limits.rs) |
| `lower_limit_propagate` | in scope | integer n in [0,10^6]; 0 < cl < 1 | smooth; near_limit at the range edge; exact slope; implicit derivative of the root; gradient form of lower_limit_u; [source](../src/limits.rs) |
| `central_interval_u` | in scope | integer n in [0,10^6]; 0 < cl < 1 | smooth; near_limit at the range edge; exact slope; implicit derivative of the root; uncertain form of central_interval; [source](../src/limits.rs) |
| `central_interval_propagate` | in scope | integer n in [0,10^6]; 0 < cl < 1 | smooth; near_limit at the range edge; exact slope; implicit derivative of the root; gradient form of central_interval_u; [source](../src/limits.rs) |
| `new` | out of scope: constructor of Measured | not applicable | checks std_dev only; [source](../src/uncertain.rs) |
| `exact` | out of scope: constructor of Measured | not applicable | std_dev 0; [source](../src/uncertain.rs) |
| `value` | out of scope: reader of Measured | not applicable | no formula; [source](../src/uncertain.rs) |
| `std_dev` | out of scope: reader of Measured | not applicable | no formula; [source](../src/uncertain.rs) |
| `batch_kernel` | out of scope: helper returning a kernel name | not applicable | feature and hardware dispatch; [source](../src/batch.rs) |
| `onoff_profile_b_batch` | out of scope: batch function taking slices | not applicable | scalar or SIMD dispatch; scalar lane behavior is O; [source](../src/batch.rs) |
| `force_scalar_kernel` | out of scope: SIMD testing helper with boolean input | not applicable | global kernel override; [source](../src/batch.rs) |
| `from_f64` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `from_u32` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `to_f64` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `abs` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `min` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `max` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `floor` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `sqrt` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `exp` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `exp_m1` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `ln` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `ln_1p` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `erfc` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `ln_gamma` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `is_nan` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `is_finite` | out of scope: sealed Float implementation helper | trait contract | [source](../src/float.rs) |
| `asimov_discovery_z_u` | in scope | same range as `asimov_discovery_z`; near_limit at the range edge; exact slope | seams as `asimov_discovery_z`; uncertain form of asimov_discovery_z; [source](../src/asimov_u.rs) |
| `asimov_discovery_z_propagate` | in scope | same range as `asimov_discovery_z`; near_limit at the range edge; exact slope | gradient form of asimov_discovery_z_u; [source](../src/asimov_u.rs) |
| `asimov_discovery_z_unc_u` | in scope | same range as `asimov_discovery_z_unc`; near_limit at the range edge; exact slope | seams as `asimov_discovery_z_unc`; uncertain form of asimov_discovery_z_unc; [source](../src/asimov_u.rs) |
| `asimov_discovery_z_unc_propagate` | in scope | same range as `asimov_discovery_z_unc`; near_limit at the range edge; exact slope | gradient form of asimov_discovery_z_unc_u; [source](../src/asimov_u.rs) |
| `asimov_exclusion_z_u` | in scope | same range as `asimov_exclusion_z`; near_limit at the range edge; exact slope | seams as `asimov_exclusion_z`; uncertain form of asimov_exclusion_z; [source](../src/asimov_u.rs) |
| `asimov_exclusion_z_propagate` | in scope | same range as `asimov_exclusion_z`; near_limit at the range edge; exact slope | gradient form of asimov_exclusion_z_u; [source](../src/asimov_u.rs) |
| `p_value_from_q_u` | in scope | same range as `p_value_from_q`; near_limit at the range edge; exact slope | seams as `p_value_from_q`; uncertain form of p_value_from_q; [source](../src/asymptotic_u.rs) |
| `p_value_from_q_propagate` | in scope | same range as `p_value_from_q`; near_limit at the range edge; exact slope | gradient form of p_value_from_q_u; [source](../src/asymptotic_u.rs) |
| `p_value_q_tilde_u` | in scope | same range as `p_value_q_tilde`; near_limit at the range edge; exact slope | seams as `p_value_q_tilde`; uncertain form of p_value_q_tilde; [source](../src/asymptotic_u.rs) |
| `p_value_q_tilde_propagate` | in scope | same range as `p_value_q_tilde`; near_limit at the range edge; exact slope | gradient form of p_value_q_tilde_u; [source](../src/asymptotic_u.rs) |
| `cls_from_q_u` | in scope | same range as `cls_from_q`; near_limit at the range edge; exact slope | seams as `cls_from_q`; uncertain form of cls_from_q; [source](../src/asymptotic_u.rs) |
| `cls_from_q_propagate` | in scope | same range as `cls_from_q`; near_limit at the range edge; exact slope | gradient form of cls_from_q_u; [source](../src/asymptotic_u.rs) |
| `expected_cls_limit_u` | in scope | same range as `expected_cls_limit`; near_limit at the range edge; exact slope | seams as `expected_cls_limit`; uncertain form of expected_cls_limit; [source](../src/asymptotic_u.rs) |
| `expected_cls_limit_propagate` | in scope | same range as `expected_cls_limit`; near_limit at the range edge; exact slope | gradient form of expected_cls_limit_u; [source](../src/asymptotic_u.rs) |
| `gross_vitells_p_global_u` | in scope | same range as `gross_vitells_p_global`; near_limit at the range edge; exact slope | seams as `gross_vitells_p_global`; uncertain form of gross_vitells_p_global; [source](../src/lee_u.rs) |
| `gross_vitells_p_global_propagate` | in scope | same range as `gross_vitells_p_global`; near_limit at the range edge; exact slope | gradient form of gross_vitells_p_global_u; [source](../src/lee_u.rs) |
| `trials_factor_u` | in scope | same range as `trials_factor`; near_limit at the range edge; exact slope | seams as `trials_factor`; uncertain form of trials_factor; [source](../src/lee_u.rs) |
| `trials_factor_propagate` | in scope | same range as `trials_factor`; near_limit at the range edge; exact slope | gradient form of trials_factor_u; [source](../src/lee_u.rs) |
| `sidak_p_global_u` | in scope | same range as `sidak_p_global`; near_limit at the range edge; exact slope | seams as `sidak_p_global`; uncertain form of sidak_p_global; [source](../src/lee_u.rs) |
| `sidak_p_global_propagate` | in scope | same range as `sidak_p_global`; near_limit at the range edge; exact slope | gradient form of sidak_p_global_u; [source](../src/lee_u.rs) |
| `li_ma_z_u` | in scope | same range as `li_ma_z`; near_limit at the range edge; exact slope | seams as `li_ma_z`; uncertain form of li_ma_z; [source](../src/onoff_u.rs) |
| `li_ma_z_propagate` | in scope | same range as `li_ma_z`; near_limit at the range edge; exact slope | gradient form of li_ma_z_u; [source](../src/onoff_u.rs) |
| `cls_values_u` | in scope | same range as `cls_values`; near_limit at the range edge; exact slope | seams as `cls_values`; uncertain form of cls_values; [source](../src/cls_u.rs) |
| `cls_values_propagate` | in scope | same range as `cls_values`; near_limit at the range edge; exact slope | gradient form of cls_values_u; [source](../src/cls_u.rs) |
| `cls_upper_limit_u` | in scope | same range as `cls_upper_limit`; near_limit at the range edge; exact slope | seams as `cls_upper_limit`; uncertain form of cls_upper_limit; [source](../src/cls_u.rs) |
| `cls_upper_limit_propagate` | in scope | same range as `cls_upper_limit`; near_limit at the range edge; exact slope | gradient form of cls_upper_limit_u; [source](../src/cls_u.rs) |
| `cls_expected_limits_u` | in scope | same range as `cls_expected_limits`; near_limit at the range edge; exact slope | seams as `cls_expected_limits`; uncertain form of cls_expected_limits; [source](../src/cls_u.rs) |
| `cls_expected_limits_propagate` | in scope | same range as `cls_expected_limits`; near_limit at the range edge; exact slope | gradient form of cls_expected_limits_u; [source](../src/cls_u.rs) |
| `discovery_p_value_u` | in scope | same range as `discovery_p_value`; near_limit at the range edge; exact slope | seams as `discovery_p_value`; uncertain form of discovery_p_value; [source](../src/counting_u.rs) |
| `discovery_p_value_propagate` | in scope | same range as `discovery_p_value`; near_limit at the range edge; exact slope | gradient form of discovery_p_value_u; [source](../src/counting_u.rs) |
| `lr_discovery_z_u` | in scope | same range as `lr_discovery_z`; near_limit at the range edge; exact slope | seams as `lr_discovery_z`; uncertain form of lr_discovery_z; [source](../src/counting_u.rs) |
| `lr_discovery_z_propagate` | in scope | same range as `lr_discovery_z`; near_limit at the range edge; exact slope | gradient form of lr_discovery_z_u; [source](../src/counting_u.rs) |
| `fc_interval_u` | in scope | same range as `fc_interval`; near_limit at the range edge; exact slope | seams as `fc_interval`; uncertain form of fc_interval; [source](../src/fc_poisson_u.rs) |
| `fc_interval_propagate` | in scope | same range as `fc_interval`; near_limit at the range edge; exact slope | gradient form of fc_interval_u; [source](../src/fc_poisson_u.rs) |
| `onoff_profile_b_u` | in scope | same range as `onoff_profile_b`; near_limit at the range edge; exact slope | seams as `onoff_profile_b`; uncertain form of onoff_profile_b; [source](../src/onoff_u.rs) |
| `onoff_profile_b_propagate` | in scope | same range as `onoff_profile_b`; near_limit at the range edge; exact slope | gradient form of onoff_profile_b_u; [source](../src/onoff_u.rs) |
| `onoff_q_u` | in scope | same range as `onoff_q`; near_limit at the range edge; exact slope | seams as `onoff_q`; uncertain form of onoff_q; [source](../src/onoff_u.rs) |
| `onoff_q_propagate` | in scope | same range as `onoff_q`; near_limit at the range edge; exact slope | gradient form of onoff_q_u; [source](../src/onoff_u.rs) |
| `beta_cdf` | out of scope: no first-order rule is written in this task; see docs/expansion/fraction-intervals-and-cash-rs.md | not applicable | plain function only; [source](../src/beta.rs) |
| `beta_quantile` | out of scope: no first-order rule is written in this task; see docs/expansion/fraction-intervals-and-cash-rs.md | not applicable | plain function only; [source](../src/beta.rs) |
| `fraction_interval_bayes` | out of scope: no first-order rule is written in this task; see docs/expansion/fraction-intervals-and-cash-rs.md | not applicable | plain function only; [source](../src/fraction.rs) |
| `fraction_median_bayes` | out of scope: no first-order rule is written in this task; see docs/expansion/fraction-intervals-and-cash-rs.md | not applicable | plain function only; [source](../src/fraction.rs) |
| `fraction_interval_exact` | out of scope: no first-order rule is written in this task; see docs/expansion/fraction-intervals-and-cash-rs.md | not applicable | plain function only; [source](../src/fraction.rs) |
| `fraction_interval_wilson` | out of scope: no first-order rule is written in this task; see docs/expansion/fraction-intervals-and-cash-rs.md | not applicable | plain function only; [source](../src/fraction.rs) |
| `count_ratio_interval` | out of scope: no first-order rule is written in this task; see docs/expansion/count-ratio.md | not applicable | plain function only; [source](../src/count_ratio.rs) |
| `hardness_ratio_interval` | out of scope: no first-order rule is written in this task; see docs/expansion/count-ratio.md | not applicable | plain function only; [source](../src/count_ratio.rs) |
| `cash` | out of scope: no first-order rule is written in this task; see docs/expansion/fraction-intervals-and-cash-rs.md | not applicable | plain function only; [source](../src/cash.rs) |
| `cstat` | out of scope: no first-order rule is written in this task; see docs/expansion/fraction-intervals-and-cash-rs.md | not applicable | plain function only; [source](../src/cash.rs) |
| `cstat_expected` | out of scope: no first-order rule is written in this task; see docs/expansion/fraction-intervals-and-cash-rs.md | not applicable | plain function only; [source](../src/cash.rs) |
| `wstat` | out of scope: no first-order rule is written in this task; see docs/expansion/fraction-intervals-and-cash-rs.md | not applicable | plain function only; [source](../src/cash.rs) |
| `fc_gauss_acceptance` | out of scope: no first-order rule is written in this task; see docs/expansion/z-bi-and-gaussian-feldman-cousins.md | not applicable | plain function only; [source](../src/fc_gauss.rs) |
| `fc_gauss_interval` | out of scope: no first-order rule is written in this task; see docs/expansion/z-bi-and-gaussian-feldman-cousins.md | not applicable | plain function only; [source](../src/fc_gauss.rs) |
| `fc_gauss_interval_sigma` | out of scope: no first-order rule is written in this task; see docs/expansion/z-bi-and-gaussian-feldman-cousins.md | not applicable | plain function only; [source](../src/fc_gauss.rs) |
| `onoff_p_bi` | out of scope: no first-order rule is written in this task; see docs/expansion/z-bi-and-gaussian-feldman-cousins.md | not applicable | plain function only; [source](../src/onoff.rs) |
| `onoff_z_bi` | out of scope: no first-order rule is written in this task; see docs/expansion/z-bi-and-gaussian-feldman-cousins.md | not applicable | plain function only; [source](../src/onoff.rs) |

## Seams
Generated with mpmath 1.3.0; precision 50 decimal digits (extra guard precision for numerical differentiation).

A seam is a change of formula, sign, clamp, integer row or numerical regime. The labels in the inventory refer to the families below. Smooth formula switches still use the requested label corner. A jump means the absolute step exceeds 1% of the stated typical output std_dev. The illustrative std_dev is 0.01 for dimensionless results, 0.1 for means; callers must compare against their own output uncertainty. These choices do not promise an experimental uncertainty.

The table gives right minus left value and partial slopes with respect to the named varying input; other inputs stay fixed. Values use mpmath at 50 decimal digits. Display uses 15 significant digits. Zero steps at algebraically identical formula switches are mathematical limits, not a claim that adjacent floating point outputs have equal bits. There is no source text beyond the local formulas. Regenerate with `python3 -I tools/oracle/gen_uncertainty_scope.py`.

| Seam and slice | Coordinate | Value step | Left slope | Right slope | Typical std_dev | Result |
|---|---|---|---|---|---|---|
| R: inverse normal, vary p | 0.5 | 0.0 | -2.506628274631 | -2.506628274631 | 0.01 | corner |
| A discovery: b=10, vary s | 5.0 | 0.0 | 0.275631945838767 | 0.275631945838767 | 0.01 | corner |
| A exclusion: b=10, vary s | 5.0 | 0.0 | 0.24241957276548 | 0.24241957276548 | 0.01 | corner |
| G: helper h, vary x | 0.5 | 0.0 | 0.405465108108164 | 0.405465108108164 | 0.01 | corner |
| G: helper h, vary x | -0.5 | 0.0 | -0.693147180559945 | -0.693147180559945 | 0.01 | corner |
| B: PMF n=10, vary mu | 8.18181818181818 | 0.0 | 0.0230252422355505 | 0.0230252422355505 | 0.01 | corner |
| B: PMF n=10, vary mu | 12.2222222222222 | 0.0 | -0.0183371723583581 | -0.0183371723583581 | 0.01 | corner |
| C: CDF n=10, vary mu | 10.0 | 0.0 | -0.125110035721133 | -0.125110035721133 | 0.01 | corner |
| C: SF n=10, vary mu | 10.0 | 0.0 | 0.125110035721133 | 0.125110035721133 | 0.01 | corner |
| T: m=2, vary q (z component) | 4.0 | 0.0 | 0.25 | 0.25 | 0.01 | corner |
| T: m=2, vary q (p component) | 4.0 | 0.0 | -0.013497741628297 | -0.013497741628297 | 0.01 | corner |
| O: profile, vary s | 10.0 | 0.0 | -0.091751709536137 | -0.091751709536137 | 0.1 | corner |
| O: n_off=0,N=10,tau=1, vary s | 5.0 | 0.0 | -1.0 | 0.0 | 0.1 | corner |
| S: p=1,trials=2, endpoint extension | 1.0 | 0.0 | 0.0 | 0.0 | 0.01 | corner |
| V: q=4,q_ref=2, vary n_ref | 2.65644055818926 | 0.0 | 0.367879441171442 | 0.0 | 0.01 | corner |
| Q: median CLs,cl=0.9, vary b | 0.693147180559945 | 1.10225720870068 | 0.0 | -0.490717392322013 | 0.1 | jump |
| F: n=0,b=0,step=1, vary cl at coverage before n=0 | 0.551819161757163 | 1.0 | 0.0 | 0.0 | 0.1 | jump |
| N: SF, vary z at zero | 0.0 | 0.0 | -0.398942280401433 | -0.398942280401433 | 0.01 | corner |
| N: CDF, vary z at zero | 0.0 | 0.0 | 0.398942280401433 | 0.398942280401433 | 0.01 | corner |
| U: b=10,sigma_b=2, vary s | 5.0 | 2.6727647100922e-51 | 0.223419334828637 | 0.223419334828637 | 0.01 | corner |
| D: LR n=10, vary b | 10.0 | 0.0 | -0.316227766016838 | -0.316227766016838 | 0.01 | corner |
| D: Li-Ma n_on=10,n_off=20, vary alpha | 0.5 | 0.0 | -5.16397779494322 | -5.16397779494322 | 0.01 | corner |
| L: upper n=3, vary cl at mu=3 | 0.352768111217769 | 0.0 | 4.46345264959726 | 4.46345264959726 | 0.1 | corner |
| L: lower n=3, vary cl at mu=3 | 0.423190081126844 | 0.0 | -4.46345264959726 | -4.46345264959726 | 0.1 | corner |
| L: central n=3 lower component, vary cl at B | 0.111049543010549 | 0.0 | -1.93220583145074 | -1.93220583145074 | 0.1 | corner |
| L: CLs n=3,b=1, vary cl at s+b=3 | 0.340240494221513 | 0.0 | 4.37869991047742 | 4.37869991047742 | 0.1 | corner |

### Surface families and endpoint limits

- N: erfc has no internal library formula seam. normal_sf slope is -exp(-z²/2)/sqrt(2π), normal_cdf has the opposite slope. Both approach slope zero at infinite endpoints. Internal libm approximation regions belong to the math implementation, rather than a public-function regime.
- R: reflection at p=1/2 has zero step and slope -sqrt(2π) on both sides. The derived-p seam of expected_cls_limit inherits this smooth join by the chain rule.
- A/G/U: g=log(1+x)-x switches from its series at abs(x)=1/2; h=(1+x)log(1+x)-x has slope log(1+x) on both sides. At h's x=-1 endpoint value is 1 and the right slope is -infinity; x<-1 is an unreachable extension for positive observed counts. For b fixed, discovery and exclusion have value zero at s=0 and right slope 1/sqrt(b). The uncertainty form has right slope 1/sqrt(b+sigma_b²). U switches its cancelled and direct expressions at s=b/2; both represent the same function and have zero mathematical step. Its g calls switch when a=s*b/(b²+(s+b)*sigma_b²) or bb=sigma_b²*s/(b*(b+sigma_b²)) reaches 1/2. The q2 clamp touches zero at s=0; sigma_b=0 fallback joins with zero step and sigma_b slope zero. Squaring underflow activates the same fallback in a tiny type-dependent interval (E).
- B: the bd0 series is used when abs(n-mu)<(n+mu)/10, hence boundaries mu=9n/11 and 11n/9. The exact deviance and its series have identical limits and derivative 1-n/mu. Multiplication and the chain rule give the PMF slopes measured above. The stirlerr change at integer n=15/16 and integer zero-count cases do not define a seam in a real input; n is fixed.
- P/C: at mu=0, PMF right slopes are -1 for n=0, +1 for n=1 and 0 otherwise; CDF is 1 with right slope -1 only for n=0; SF is 1 for n=0, else 0 with right slope +1 only for n=1. The domain has no left value. Complementary-tail switches at mu=n have zero step, CDF slope -PMF(n,mu), SF slope PMF(n-1,mu). B is inherited at the starting count of each tail. The domain endpoints at 10^7 have only the interior derivative.
- L: implicit roots have no new mathematical jump: for CDF(n,u)=1-cl, du/dcl=1/PMF(n,u). Lower limits use SF(n,l)=1-cl, dl/dcl=-1/PMF(n-1,l), or zero when n=0. For CLs, CDF(n,s+b)/CDF(n,b)=1-cl, ds/dcl=CDF(n,b)/PMF(n,s+b). Input derivatives follow implicit differentiation. Internal doubling and bisection only select probes (E).
- D: signed deviance crosses zero at b=n with slope -1/sqrt(n) for n>0. Li-Ma crosses at alpha=n_on/n_off with slope -n_off/sqrt(alpha*(n_on+n_off)); these are zero-step joins. The h series switches inherit G through each relative residual. The zero-total-count branch is constant in alpha.
- T: q=m² has zero step, dz/dq=1/(2m) on both sides, dp/dq=-exp(-m²/2)/(2m*sqrt(2π)); varying m instead gives dz/dm=0 on both sides at the join. At q=0, z's right slope is +infinity and p's is -infinity. cls_from_q inherits singular endpoint slopes in either square root; these are domain boundaries, not two-sided jumps.
- O: both quadratic-root forms agree at (1+tau)*s=N. For n_off>0 their derivatives agree; at fixed tau, db/ds=(n_off-(1+tau)*b)/(2*(1+tau)*b+(1+tau)*s-N). For n_off=0 the root clamps at max(N/(1+tau)-s,0), with slopes -1 and 0. onoff_q inherits the root and deviance seams. At expected count zero, a nonzero observed count gives an error, not a finite jump. A zero observed count uses the continuous term e with slope 1.
- V: at raw global probability=1 the output is continuous. For any varying input x the left/raw slope is d[Q(sqrt(q))+n_ref*exp(-(q-q_ref)/2)]/dx, and the clamped side has slope zero. trials_factor divides each branch by Q(sqrt(q)); apply the quotient rule. At q=0 the local-tail derivative is singular.
- S: Sidak has slope trials*(1-p)^(trials-1), including the endpoint limit 1 for trials=1 and 0 for trials>1 at p=1. At p=0 the right slope is trials. These are one-sided domain limits.
- Q: each expected-band quantile changes from k to k+1 when CDF(k,b)=Phi(j), for j=-2,-1,0,1,2. At a threshold the step is L(k+1,b,cl)-L(k,b,cl); slopes on either side are the corresponding fixed-count implicit derivatives. The measured median example is a jump. The integer-output discovery_count has analogous threshold surfaces but is excluded from propagation.
- F: every FC grid point changes membership at a likelihood-rank tie or when accumulated accepted probability crosses cl. Grid endpoint results are k*step: between membership changes, slopes in b and cl are zero and the slope in step is the selected integer k. A selected-index change has step (k_right-k_left)*step, a jump for the typical std_dev above when step=1. mu_max=k*step changes the scanned grid; reaching the last selected grid point returns an error rather than a finite two-sided result. The coverage example above uses mu=1, where count 1 ranks first and count 2 ranks second and count 0 ranks third; the zero observation enters above cl=1.5*exp(-1). These families describe all grid points, rather than a finite list of data-dependent thresholds.
- E: finite precision adds roundoff staircases, series termination when term<=sum*epsilon, tail underflow, square underflow, and root termination at adjacent representable numbers. These have no universal 50-digit two-sided derivative. Their locations depend on type and intermediate rounding; the 50-digit table describes the underlying mathematical branches. A MIN_POSITIVE check, invalid-input limit, nonfinite intermediate or solver cap has an error on one side: no numeric step or slope exists there. Do not propagate across an error boundary. A tiny caller std_dev can make even a rounding step exceed its 1% threshold; the table's classification must then be reevaluated.

## Functions

### asimov_discovery_z

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

### asimov_discovery_z_unc

**In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

### asimov_exclusion_z

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

### cls_from_q

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

### expected_cls_limit

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

### p_value_from_q

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

### p_value_q_tilde

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

### cls_expected_limits

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

### cls_upper_limit

**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

### cls_values

**In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

### discovery_count

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

### discovery_p_value

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

### lr_discovery_z

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

### fc_acceptance

**In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

### fc_interval

**In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

### gross_vitells_p_global

**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

### sidak_p_global

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

### trials_factor

**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

### central_interval

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

### lower_limit

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

### upper_limit

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

### normal_cdf

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

### normal_sf

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

### z_from_p

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

### li_ma_z

**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

### onoff_profile_b

**In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

### onoff_q

**In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

### poisson_cdf

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

### poisson_pmf

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

### poisson_sf

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

### batch_kernel

**In plain words:** Names the kernel used by the Rust batch functions.

### onoff_profile_b_batch

**In plain words:** Profiles the background for each set of on/off inputs. Each result has the same bits or error as the scalar function.

### beta_cdf

**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

### beta_quantile

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

### fraction_interval_bayes

**In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

### fraction_median_bayes

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

### fraction_interval_exact

**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

### fraction_interval_wilson

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

### count_ratio_interval

**In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

### hardness_ratio_interval

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

### cash

**In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

### cstat

**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

### cstat_expected

**In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

### wstat

**In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

### fc_gauss_acceptance

**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

### fc_gauss_interval

**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

### fc_gauss_interval_sigma

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

### onoff_p_bi

**In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

### onoff_z_bi

**In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

Added the plain-call compatibility baseline and the uncertainty scope inventory. No scalar library code changes.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

| `count_ratio_interval_u` | in scope | independent measured inputs; tested in tests/uncertain_rest.rs |

| `hardness_ratio_interval_u` | in scope | independent measured inputs; tested in tests/uncertain_rest.rs |

| `wstat_u` | in scope | independent measured inputs; tested in tests/uncertain_rest.rs |
