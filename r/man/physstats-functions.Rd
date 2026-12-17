\name{physstats-functions}
\alias{physstats_version}
\alias{normal_sf}
\alias{normal_cdf}
\alias{z_from_p}
\alias{poisson_pmf}
\alias{poisson_cdf}
\alias{poisson_sf}
\alias{upper_limit}
\alias{lower_limit}
\alias{central_interval}
\alias{asimov_discovery_z}
\alias{asimov_discovery_z_unc}
\alias{asimov_exclusion_z}
\alias{discovery_p_value}
\alias{lr_discovery_z}
\alias{discovery_count}
\alias{cls_values}
\alias{cls_upper_limit}
\alias{cls_expected_limits}
\alias{fc_acceptance}
\alias{fc_interval}
\alias{p_value_from_q}
\alias{p_value_q_tilde}
\alias{cls_from_q}
\alias{expected_cls_limit}
\alias{li_ma_z}
\alias{onoff_profile_b}
\alias{onoff_q}
\alias{gross_vitells_p_global}
\alias{trials_factor}
\alias{sidak_p_global}
\title{Statistics for counting experiments}
\description{
Probabilities, significances, limits and intervals for experiments that count rare events.
}
\usage{
physstats_version()
normal_sf(z, single = FALSE)
normal_cdf(z, single = FALSE)
z_from_p(p, single = FALSE)
poisson_pmf(n, mu, single = FALSE)
poisson_cdf(n, mu, single = FALSE)
poisson_sf(n, mu, single = FALSE)
upper_limit(n, cl, single = FALSE)
lower_limit(n, cl, single = FALSE)
central_interval(n, cl, single = FALSE)
asimov_discovery_z(s, b, single = FALSE)
asimov_discovery_z_unc(s, b, sigma_b, single = FALSE)
asimov_exclusion_z(s, b, single = FALSE)
discovery_p_value(n, b, single = FALSE)
lr_discovery_z(n, b, single = FALSE)
discovery_count(b, z, single = FALSE)
cls_values(n, s, b, single = FALSE)
cls_upper_limit(n, b, cl, single = FALSE)
cls_expected_limits(b, cl, single = FALSE)
fc_acceptance(mu, b, cl, single = FALSE)
fc_interval(n, b, cl, step, mu_max, single = FALSE)
p_value_from_q(q, single = FALSE)
p_value_q_tilde(q, mu_over_sigma, single = FALSE)
cls_from_q(q, q_asimov, single = FALSE)
expected_cls_limit(sigma, cl, n_sigma, single = FALSE)
li_ma_z(n_on, n_off, alpha, single = FALSE)
onoff_profile_b(n_on, n_off, tau, s, single = FALSE)
onoff_q(n_on, n_off, tau, s, single = FALSE)
gross_vitells_p_global(q, n_ref, q_ref, single = FALSE)
trials_factor(q, n_ref, q_ref, single = FALSE)
sidak_p_global(p_local, trials, single = FALSE)
}
\arguments{
\item{z}{Significance in standard deviations.}
\item{p, p_local}{A p-value.}
\item{n, n_on, n_off}{Whole event counts.}
\item{mu}{Expected count or signal mean.}
\item{cl}{Confidence level as a fraction.}
\item{s}{Signal count.}
\item{b}{Background count.}
\item{sigma_b}{Uncertainty of the background count.}
\item{step, mu_max}{Grid spacing and largest signal value.}
\item{q, q_asimov, q_ref}{Test statistics.}
\item{mu_over_sigma}{Tested signal divided by its spread.}
\item{sigma}{Spread of the signal estimate.}
\item{n_sigma}{Band in standard deviations from the median.}
\item{alpha, tau}{Ratios of exposures.}
\item{n_ref}{Expected number of up-crossings.}
\item{trials}{Number of independent trials.}
\item{single}{If TRUE, calculate with 32-bit numbers.}
}
\value{
A number, or a named numeric vector. \code{physstats_version} gives a string.
Rejected input gives an error of class \code{physstats_error}.
}
\examples{
discovery_p_value(10, 3.2)
}
