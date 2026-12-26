\name{physstats-functions}
\alias{physstats_version} \alias{normal_sf} \alias{normal_cdf} \alias{z_from_p}
\alias{poisson_pmf} \alias{poisson_cdf} \alias{poisson_sf} \alias{upper_limit} \alias{lower_limit}
\alias{central_interval} \alias{asimov_discovery_z} \alias{asimov_discovery_z_unc}
\alias{asimov_exclusion_z} \alias{discovery_p_value} \alias{lr_discovery_z} \alias{discovery_count}
\alias{cls_values} \alias{cls_upper_limit} \alias{cls_expected_limits} \alias{fc_acceptance}
\alias{fc_interval} \alias{p_value_from_q} \alias{p_value_q_tilde} \alias{cls_from_q}
\alias{expected_cls_limit} \alias{li_ma_z} \alias{onoff_profile_b} \alias{onoff_q}
\alias{onoff_p_bi} \alias{onoff_z_bi} \alias{fc_gauss_acceptance} \alias{fc_gauss_interval}
\alias{fc_gauss_interval_sigma}
\alias{gross_vitells_p_global} \alias{trials_factor} \alias{sidak_p_global}
\alias{beta_cdf} \alias{beta_quantile} \alias{fraction_interval_bayes} \alias{fraction_median_bayes}
\alias{fraction_interval_exact} \alias{fraction_interval_wilson} \alias{cash} \alias{cstat}
\alias{cstat_expected} \alias{wstat}
\alias{count_ratio_interval} \alias{hardness_ratio_interval}
\title{Statistics for counting experiments}
\description{
Probabilities, significances, limits and intervals for experiments that count rare events.
The file README.md of the package gives the inputs, units and result of each function.
}
\value{
A number, or a named numeric vector. \code{physstats_version} gives a string.
Rejected input gives an error of class \code{physstats_error}.
}
\examples{
discovery_p_value(10, 3.2)
}
