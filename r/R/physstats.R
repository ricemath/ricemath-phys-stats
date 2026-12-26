.raise <- function(kind, field, reason, code = NA_integer_) {
  class <- switch(kind, invalid_input = "physstats_invalid_input",
                  no_value = "physstats_no_value", "physstats_internal_error")
  text <- paste0("physstats: ", kind, if (nzchar(field)) paste0(" (", field, ")"),
                 if (nzchar(reason)) paste0(": ", reason))
  stop(structure(class = c(class, "physstats_error", "error", "condition"),
                 list(message = text, call = NULL, field = field, code = code)))
}

# Check one input. The arguments named n, n_on and n_off are whole counts.
.input <- function(x, name) {
  bad <- function(reason) {
    if (is.list(x) && any(vapply(x, .is_uncertain, TRUE))) {
      .type_error(paste0(name, ": uncertain batch elements are not supported; pass scalars"))
    }
    .raise("invalid_input", name, reason)
  }
  if (length(x) != 1L || !(is.numeric(x) || identical(x, NA))) bad("must be one number")
  x <- as.double(x)
  if (name %in% c("n", "k", "n_on", "n_off") &&
      (!is.finite(x) || x < 0 || x > 4294967295 || x != floor(x))) {
    bad("must be a whole number, 0 or more")
  }
  x
}

# ---- Uncertain scalar inputs: taken only when an argument has the S3 class "uncertain". ----
.is_uncertain <- function(x) inherits(x, "uncertain")

.type_error <- function(text) {
  stop(structure(class = c("physstats_type_error", "physstats_error", "error", "condition"),
                 list(message = paste0("physstats: ", text), call = NULL, field = "", code = NA_integer_)))
}

# Look up an accessor or operator helper in the caller's environment; no package is imported.
.helper <- function(name, env) get0(name, envir = env, mode = "function", inherits = TRUE)

# Run an operator in the caller's environment, so that the caller's S3 methods apply.
.op <- function(op, a, b, env) eval(as.call(list(as.name(op), a, b)), env)

.count_names <- c("n", "n_on", "n_off")

.propagate <- function(fn, vars, raw, out, single, env) {
  if (single) .raise("invalid_input", "single", "uncertain inputs need single = FALSE")
  nominal <- .helper("nominal", env)
  std_dev <- .helper("std_dev", env)
  if (is.null(nominal) || is.null(std_dev)) .type_error("the nominal and std_dev accessors are not found")
  reals <- character(); counts <- numeric(); objs <- list(); nom <- numeric(); dev <- numeric()
  for (i in seq_along(vars)) {
    a <- vars[i]; x <- raw[[i]]
    if (a %in% .count_names) {
      if (.is_uncertain(x)) .raise("invalid_input", a, "a count cannot be uncertain")
      counts <- c(counts, .input(x, a))
      next
    }
    reals <- c(reals, a)
    if (.is_uncertain(x)) {
      m <- nominal(x); s <- std_dev(x)
      if (length(m) != 1L || length(s) != 1L) .type_error(paste0(a, ": uncertain batch elements are not supported; pass scalars"))
      nom <- c(nom, .input(m, paste0(a, ".nominal")))
      dev <- c(dev, .input(s, "std_dev"))
      objs <- c(objs, list(x))
    } else {
      if (is.list(x) && any(vapply(x, .is_uncertain, TRUE))) {
        .type_error(paste0(a, ": uncertain batch elements are not supported; pass scalars"))
      }
      nom <- c(nom, .input(x, a)); dev <- c(dev, 0)
      objs <- c(objs, list(NULL))
    }
  }
  live <- which(!vapply(objs, is.null, TRUE) & dev > 0)
  corr <- NULL
  covariance <- if (length(live) > 1L) .helper("covariance", env)
  if (!is.null(covariance)) {
    k <- length(reals)
    m <- diag(k)
    for (a in live) for (b in live) if (a != b) {
      m[a, b] <- as.double(covariance(objs[[a]], objs[[b]])) / (dev[a] * dev[b])
    }
    corr <- as.double(t(m))
  }
  r <- .Call("w_propagate", fn, counts, nom, dev, corr, PACKAGE = "physstats")
  outs <- if (is.null(out)) fn else strsplit(out, " ")[[1]]
  if (r$code != 0L) {
    kind <- r$code %% 256L
    pos <- r$code %/% 256L
    field <- r$field
    reason <- r$reason
    if (kind %in% c(6L, 7L)) {
      if (pos >= 1L && pos <= length(reals)) reason <- paste0(reason, " (input ", reals[pos], ")")
      .raise("invalid_input", field, reason, r$code)
    }
    if (kind == 8L) .raise("no_value", outs[1], reason, r$code)
    .raise(r$kind, field, reason, r$code)
  }
  nout <- length(outs)
  fields <- vector("list", nout)
  lost <- character()
  warned <- integer()
  for (row in seq_len(nout)) {
    note <- r$note[row]
    if (note %% 256L == 2L) {
      fields[[row]] <- NA_real_
      lost[outs[row]] <- r$text[row]
      next
    }
    pos <- note %/% 256L
    if (note %% 256L == 1L && pos >= 1L && pos <= length(reals) && !(pos %in% warned)) {
      warned <- c(warned, pos)
      warning(structure(class = c("physstats_near_limit", "near_limit", "warning", "condition"),
        list(message = paste0("physstats: ", reals[pos], ": the two-standard-deviation interval leaves its range or reaches a corner; the result is complete"),
             call = NULL, field = reals[pos])))
    }
    total <- r$value[row]
    first <- NULL; added <- FALSE
    for (j in seq_along(reals)) {
      if (is.null(objs[[j]])) next
      if (is.null(first)) first <- objs[[j]]
      g <- r$grad[(row - 1L) * length(reals) + j]
      if (dev[j] == 0 || !is.finite(g)) next
      total <- .op("+", total, .op("*", g, .op("-", objs[[j]], nominal(objs[[j]]), env), env), env)
      added <- TRUE
    }
    if (!added && !is.null(first)) total <- .op("+", total, .op("*", 0, .op("-", first, nominal(first), env), env), env)
    fields[[row]] <- total
  }
  if (nout == 1L) {
    if (length(lost)) .raise("no_value", outs[1], lost[[1]], r$code)
    return(fields[[1]])
  }
  if (length(lost) == nout) .raise("no_value", outs[1], lost[[1]], r$code)
  structure(stats::setNames(fields, outs), unavailable = lost, class = "physstats_uncertain_result")
}

.print_uncertain <- function(x, ...) {
  lost <- attr(x, "unavailable")
  for (name in names(x)) {
    cat(name, ": ", sep = "")
    if (name %in% names(lost)) cat("NA (unavailable: ", lost[[name]], ")\n", sep = "") else print(unclass(x)[[name]], ...)
  }
  invisible(x)
}

# Make the R function that calls the C function fn with the inputs of args.
.def <- function(fn, args, out = NULL) {
  vars <- strsplit(args, " ")[[1]]
  f <- function() {
    env <- environment()
    raw <- lapply(vars, function(a) get(a, env))
    if (any(vapply(raw, .is_uncertain, TRUE))) {
      return(.propagate(fn, vars, raw, out, isTRUE(single), parent.frame()))
    }
    values <- lapply(seq_along(vars), function(i) .input(raw[[i]], vars[i]))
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
onoff_p_bi <- .def("onoff_p_bi", "n_on n_off tau")
onoff_z_bi <- .def("onoff_z_bi", "n_on n_off tau")
fc_gauss_acceptance <- .def("fc_gauss_acceptance", "m cl", "low high")
fc_gauss_interval <- .def("fc_gauss_interval", "x cl", "low high")
fc_gauss_interval_sigma <- .def("fc_gauss_interval_sigma", "x sigma cl", "low high")
gross_vitells_p_global <- .def("gross_vitells_p_global", "q n_ref q_ref")
trials_factor <- .def("trials_factor", "q n_ref q_ref")
sidak_p_global <- .def("sidak_p_global", "p_local trials")

# ---- Fractions, beta function, Cash and W statistics ----
beta_cdf <- .def("beta_cdf", "x a b")
beta_quantile <- .def("beta_quantile", "p a b")
fraction_interval_bayes <- .def("fraction_interval_bayes", "k n cl prior_a prior_b", "low high")
fraction_median_bayes <- .def("fraction_median_bayes", "k n prior_a prior_b")
fraction_interval_exact <- .def("fraction_interval_exact", "k n cl", "low high")
fraction_interval_wilson <- .def("fraction_interval_wilson", "k n cl", "low high")

# ---- Ratio of two counts and hardness ratio ----
# Result: c(low, high) with the attribute "kind" ("ok" or "absent_limit"). An absent upper limit is NA_real_.
.ratio_method <- function(method) {
  codes <- c(exact = 0, wilson = 1, bayes = 2)
  if (is.character(method) && length(method) == 1L && method %in% names(codes)) return(codes[[method]])
  if (is.numeric(method) && length(method) == 1L && method %in% 0:2) return(as.double(method))
  .raise("invalid_input", "method", "must be 0 (exact), 1 (wilson), 2 (bayes) or its name")
}
.ratio <- function(fn, first, second, exposure_first, exposure_second, cl, method, prior_a, prior_b, single) {
  one <- function(x, name) {
    if (!is.numeric(x) || length(x) != 1L || is.na(x)) .raise("invalid_input", name, "must be one number")
    as.double(x)
  }
  counts <- c(one(first, "first"), one(second, "second"))
  if (any(counts < 0 | counts > 4294967295 | counts != floor(counts))) {
    .raise("invalid_input", "counts", "must be whole numbers, 0 or more")
  }
  symbol <- paste0("w_", fn, if (isTRUE(single)) "_f32")
  r <- .Call(symbol, counts[1], counts[2], one(exposure_first, "exposure_first"),
             one(exposure_second, "exposure_second"), one(cl, "cl"), .ratio_method(method),
             one(prior_a, "prior_a"), one(prior_b, "prior_b"), PACKAGE = "physstats")
  if (r$code != 0L && r$code %% 256L != 6L) .raise(r$kind, r$field, r$reason, r$code)
  absent <- r$code != 0L
  values <- stats::setNames(r$values, c("low", "high"))
  if (absent) values[["high"]] <- NA_real_
  structure(values, kind = if (absent) "absent_limit" else "ok")
}
count_ratio_interval <- function(a, b, exposure_a, exposure_b, cl, method = "exact",
                                 prior_a = 0.5, prior_b = 0.5, single = FALSE) {
  .ratio("count_ratio_interval", a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b, single)
}
hardness_ratio_interval <- function(hard, soft, exposure_hard, exposure_soft, cl, method = "exact",
                                    prior_a = 0.5, prior_b = 0.5, single = FALSE) {
  .ratio("hardness_ratio_interval", hard, soft, exposure_hard, exposure_soft, cl, method, prior_a, prior_b, single)
}

# Check a vector of counts or of model values; every entry must be one number.
.vector <- function(x, name, counts = FALSE) {
  if (!is.numeric(x)) .raise("invalid_input", name, "must be a numeric vector")
  x <- as.double(x)
  if (anyNA(x) || any(is.infinite(x))) .raise("invalid_input", name, "must hold finite numbers")
  if (counts && (any(x < 0) || any(x > 4294967295) || any(x != floor(x)))) {
    .raise("invalid_input", name, "must hold whole numbers, 0 or more")
  }
  x
}

.call_array <- function(fn, single, ..., out = NULL) {
  symbol <- paste0("w_", fn, if (isTRUE(single)) "_f32")
  r <- .Call(symbol, ..., PACKAGE = "physstats")
  if (r$code != 0L) .raise(r$kind, r$field, r$reason, r$code)
  if (is.null(out)) r$values else stats::setNames(r$values, out)
}

.pair <- function(fn, counts, model, single) {
  n <- .vector(counts, "counts", TRUE)
  m <- .vector(model, "model")
  if (length(n) != length(m)) .raise("invalid_input", "len", "counts and model need the same length")
  .call_array(fn, single, n, m)
}
cash <- function(counts, model, single = FALSE) .pair("cash", counts, model, single)
cstat <- function(counts, model, single = FALSE) .pair("cstat", counts, model, single)
cstat_expected <- function(model, single = FALSE) {
  .call_array("cstat_expected", single, .vector(model, "model"), out = c("mean", "variance"))
}
wstat <- function(on_counts, off_counts, tau, model_signal, single = FALSE) {
  on <- .vector(on_counts, "on_counts", TRUE)
  off <- .vector(off_counts, "off_counts", TRUE)
  model <- .vector(model_signal, "model_signal")
  if (length(on) != length(off) || length(on) != length(model)) {
    .raise("invalid_input", "len", "on_counts, off_counts and model_signal need the same length")
  }
  .call_array("wstat", single, on, off, .input(tau, "tau"), model)
}
