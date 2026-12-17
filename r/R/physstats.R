.raise <- function(kind, field, reason, code = NA_integer_) {
  class <- switch(kind, INVALID_INPUT = "physstats_invalid_input",
                  NO_VALUE = "physstats_no_value", "physstats_internal_error")
  text <- paste0("physstats: ", kind, if (nzchar(field)) paste0(" (", field, ")"),
                 if (nzchar(reason)) paste0(": ", reason))
  stop(structure(class = c(class, "physstats_error", "error", "condition"),
                 list(message = text, call = NULL, field = field, code = code)))
}

# Check one input. The arguments named n, n_on and n_off are whole counts.
.input <- function(x, name) {
  bad <- function(reason) .raise("INVALID_INPUT", name, reason)
  if (length(x) != 1L || !(is.numeric(x) || identical(x, NA))) bad("must be one number")
  x <- as.double(x)
  if (name %in% c("n", "n_on", "n_off") &&
      (!is.finite(x) || x < 0 || x > 4294967295 || x != floor(x))) {
    bad("must be a whole number, 0 or more")
  }
  x
}

# Make the R function that calls the C function fn with the inputs of args.
.def <- function(fn, args, out = NULL) {
  vars <- strsplit(args, " ")[[1]]
  f <- function() {
    env <- environment()
    values <- lapply(vars, function(a) .input(get(a, env), a))
    symbol <- paste0("w_", fn, if (isTRUE(single)) "_f32")
    r <- do.call(.Call, c(list(symbol), values, list(PACKAGE = "physstats")))
    if (r$code != 0L) .raise(r$kind, r$field, r$reason, r$code)
    if (is.null(out)) r$values else stats::setNames(r$values, strsplit(out, " ")[[1]])
  }
  inputs <- rep(alist(x = ), length(vars))
  names(inputs) <- vars
  formals(f) <- c(inputs, alist(single = FALSE))
  f
}

physstats_version <- function() .Call("w_version", PACKAGE = "physstats")

normal_sf <- .def("normal_sf", "z")
normal_cdf <- .def("normal_cdf", "z")
z_from_p <- .def("z_from_p", "p")
poisson_pmf <- .def("poisson_pmf", "n mu")
poisson_cdf <- .def("poisson_cdf", "n mu")
poisson_sf <- .def("poisson_sf", "n mu")
upper_limit <- .def("upper_limit", "n cl")
lower_limit <- .def("lower_limit", "n cl")
central_interval <- .def("central_interval", "n cl", "low high")
asimov_discovery_z <- .def("asimov_discovery_z", "s b")
asimov_discovery_z_unc <- .def("asimov_discovery_z_unc", "s b sigma_b")
asimov_exclusion_z <- .def("asimov_exclusion_z", "s b")
discovery_p_value <- .def("discovery_p_value", "n b", "p z")
lr_discovery_z <- .def("lr_discovery_z", "n b")
discovery_count <- .def("discovery_count", "b z")
cls_values <- .def("cls_values", "n s b", "clsb clb cls")
cls_upper_limit <- .def("cls_upper_limit", "n b cl")
cls_expected_limits <- .def("cls_expected_limits", "b cl", "minus2 minus1 median plus1 plus2")
fc_acceptance <- .def("fc_acceptance", "mu b cl", "low high")
fc_interval <- .def("fc_interval", "n b cl step mu_max", "low high")
p_value_from_q <- .def("p_value_from_q", "q", "p z")
p_value_q_tilde <- .def("p_value_q_tilde", "q mu_over_sigma", "p z")
cls_from_q <- .def("cls_from_q", "q q_asimov")
expected_cls_limit <- .def("expected_cls_limit", "sigma cl n_sigma")
li_ma_z <- .def("li_ma_z", "n_on n_off alpha")
onoff_profile_b <- .def("onoff_profile_b", "n_on n_off tau s")
onoff_q <- .def("onoff_q", "n_on n_off tau s")
gross_vitells_p_global <- .def("gross_vitells_p_global", "q n_ref q_ref")
trials_factor <- .def("trials_factor", "q n_ref q_ref")
sidak_p_global <- .def("sidak_p_global", "p_local trials")
