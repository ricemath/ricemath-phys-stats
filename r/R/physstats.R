raise <- function(kind, field, reason, code = NA_integer_) {
  class <- switch(kind,
    INVALID_INPUT = "physstats_invalid_input",
    NO_VALUE = "physstats_no_value",
    "physstats_internal_error"
  )
  text <- paste0("physstats: ", kind, if (nzchar(field)) paste0(" (", field, ")"),
                 if (nzchar(reason)) paste0(": ", reason))
  stop(structure(
    class = c(class, "physstats_error", "error", "condition"),
    list(message = text, call = NULL, kind = kind, field = field, reason = reason, code = code)
  ))
}

num <- function(x, name) {
  if (length(x) != 1L || !(is.numeric(x) || identical(x, NA))) {
    raise("INVALID_INPUT", name, "must be one number")
  }
  as.double(x)
}

count <- function(x, name) {
  x <- num(x, name)
  if (!is.finite(x) || x < 0 || x > 4294967295 || x != floor(x)) {
    raise("INVALID_INPUT", name, "must be a whole number, 0 or more")
  }
  x
}

run <- function(fn, single, ..., names = NULL) {
  symbol <- paste0("w_", fn, if (isTRUE(single)) "_f32")
  r <- .Call(symbol, ..., PACKAGE = "physstats")
  if (r$code != 0L) raise(r$kind, r$field, r$reason, r$code)
  values <- r$values
  if (!is.null(names)) names(values) <- names
  values
}

physstats_version <- function() .Call("w_version", PACKAGE = "physstats")

normal_sf <- function(z, single = FALSE) run("normal_sf", single, num(z, "z"))
normal_cdf <- function(z, single = FALSE) run("normal_cdf", single, num(z, "z"))
z_from_p <- function(p, single = FALSE) run("z_from_p", single, num(p, "p"))

poisson_pmf <- function(n, mu, single = FALSE) {
  run("poisson_pmf", single, count(n, "n"), num(mu, "mu"))
}
poisson_cdf <- function(n, mu, single = FALSE) {
  run("poisson_cdf", single, count(n, "n"), num(mu, "mu"))
}
poisson_sf <- function(n, mu, single = FALSE) {
  run("poisson_sf", single, count(n, "n"), num(mu, "mu"))
}

upper_limit <- function(n, cl, single = FALSE) {
  run("upper_limit", single, count(n, "n"), num(cl, "cl"))
}
lower_limit <- function(n, cl, single = FALSE) {
  run("lower_limit", single, count(n, "n"), num(cl, "cl"))
}
central_interval <- function(n, cl, single = FALSE) {
  run("central_interval", single, count(n, "n"), num(cl, "cl"), names = c("low", "high"))
}

asimov_discovery_z <- function(s, b, single = FALSE) {
  run("asimov_discovery_z", single, num(s, "s"), num(b, "b"))
}
asimov_discovery_z_unc <- function(s, b, sigma_b, single = FALSE) {
  run("asimov_discovery_z_unc", single, num(s, "s"), num(b, "b"), num(sigma_b, "sigma_b"))
}
asimov_exclusion_z <- function(s, b, single = FALSE) {
  run("asimov_exclusion_z", single, num(s, "s"), num(b, "b"))
}

discovery_p_value <- function(n, b, single = FALSE) {
  run("discovery_p_value", single, count(n, "n"), num(b, "b"), names = c("p", "z"))
}
lr_discovery_z <- function(n, b, single = FALSE) {
  run("lr_discovery_z", single, count(n, "n"), num(b, "b"))
}
discovery_count <- function(b, z, single = FALSE) {
  run("discovery_count", single, num(b, "b"), num(z, "z"))
}

cls_values <- function(n, s, b, single = FALSE) {
  run("cls_values", single, count(n, "n"), num(s, "s"), num(b, "b"),
      names = c("clsb", "clb", "cls"))
}
cls_upper_limit <- function(n, b, cl, single = FALSE) {
  run("cls_upper_limit", single, count(n, "n"), num(b, "b"), num(cl, "cl"))
}
cls_expected_limits <- function(b, cl, single = FALSE) {
  run("cls_expected_limits", single, num(b, "b"), num(cl, "cl"),
      names = c("minus2", "minus1", "median", "plus1", "plus2"))
}

fc_acceptance <- function(mu, b, cl, single = FALSE) {
  run("fc_acceptance", single, num(mu, "mu"), num(b, "b"), num(cl, "cl"),
      names = c("low", "high"))
}
fc_interval <- function(n, b, cl, step, mu_max, single = FALSE) {
  run("fc_interval", single, count(n, "n"), num(b, "b"), num(cl, "cl"),
      num(step, "step"), num(mu_max, "mu_max"), names = c("low", "high"))
}

p_value_from_q <- function(q, single = FALSE) {
  run("p_value_from_q", single, num(q, "q"), names = c("p", "z"))
}
p_value_q_tilde <- function(q, mu_over_sigma, single = FALSE) {
  run("p_value_q_tilde", single, num(q, "q"), num(mu_over_sigma, "mu_over_sigma"),
      names = c("p", "z"))
}
cls_from_q <- function(q, q_asimov, single = FALSE) {
  run("cls_from_q", single, num(q, "q"), num(q_asimov, "q_asimov"))
}
expected_cls_limit <- function(sigma, cl, n_sigma, single = FALSE) {
  run("expected_cls_limit", single, num(sigma, "sigma"), num(cl, "cl"), num(n_sigma, "n_sigma"))
}

li_ma_z <- function(n_on, n_off, alpha, single = FALSE) {
  run("li_ma_z", single, count(n_on, "n_on"), count(n_off, "n_off"), num(alpha, "alpha"))
}
onoff_profile_b <- function(n_on, n_off, tau, s, single = FALSE) {
  run("onoff_profile_b", single, count(n_on, "n_on"), count(n_off, "n_off"),
      num(tau, "tau"), num(s, "s"))
}
onoff_q <- function(n_on, n_off, tau, s, single = FALSE) {
  run("onoff_q", single, count(n_on, "n_on"), count(n_off, "n_off"),
      num(tau, "tau"), num(s, "s"))
}

gross_vitells_p_global <- function(q, n_ref, q_ref, single = FALSE) {
  run("gross_vitells_p_global", single, num(q, "q"), num(n_ref, "n_ref"), num(q_ref, "q_ref"))
}
trials_factor <- function(q, n_ref, q_ref, single = FALSE) {
  run("trials_factor", single, num(q, "q"), num(n_ref, "n_ref"), num(q_ref, "q_ref"))
}
sidak_p_global <- function(p_local, trials, single = FALSE) {
  run("sidak_p_global", single, num(p_local, "p_local"), num(trials, "trials"))
}
