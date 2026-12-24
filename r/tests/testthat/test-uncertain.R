# Offline S3 fixture: a linear form nominal + sum(coef * independent unit sources).
root <- Sys.getenv("RICEMATH_PHYSSTATS_ROOT", "../../..")
lin <- function(nominal, coef) structure(list(nominal = nominal, coef = coef), class = "uncertain")
src <- 0L
fresh <- function(nominal, sd) {
  src <<- src + 1L
  lin(nominal, stats::setNames(sd, paste0("s", src)))
}
nominal <- function(x) x$nominal
std_dev <- function(x) if (!is.null(x$sd)) x$sd else sqrt(sum(x$coef^2))
covariance <- function(a, b) {
  k <- intersect(names(a$coef), names(b$coef))
  sum(a$coef[k] * b$coef[k])
}
combine <- function(a, b, f) {
  names_all <- union(names(a$coef), names(b$coef))
  ca <- b0 <- stats::setNames(numeric(length(names_all)), names_all)
  ca[names(a$coef)] <- a$coef
  b0[names(b$coef)] <- b$coef
  lin(f(a$nominal, b$nominal), f(ca, b0))
}
Ops.uncertain <- function(e1, e2) {
  g <- .Generic
  if (!is.numeric(e1)) a <- e1 else a <- lin(e1, stats::setNames(numeric(0), character(0)))
  if (!is.numeric(e2)) b <- e2 else b <- lin(e2, stats::setNames(numeric(0), character(0)))
  if (g == "*" && is.numeric(e1)) return(lin(e1 * b$nominal, e1 * b$coef))
  if (g == "*" && is.numeric(e2)) return(lin(a$nominal * e2, a$coef * e2))
  if (g %in% c("+", "-")) return(combine(a, b, get(g)))
  stop("unsupported")
}
bits <- function(x) writeBin(as.double(x), raw())

test_that("Plain R compatibility", {
  expect_identical(names(formals(asimov_discovery_z)), c("s", "b", "single"))
  expect_true(is.numeric(asimov_discovery_z(10, 100)))
  expect_identical(bits(asimov_discovery_z(10, 100)), bits(asimov_discovery_z(10L, 100)))
  expect_error(asimov_discovery_z("x", 1), class = "physstats_invalid_input")
  expect_false(grepl("Imports", paste(readLines(file.path(root, "r", "DESCRIPTION")), collapse = "\n")))
})

reference_rows <- function() {
  rows <- utils::read.delim(file.path(root, "tests", "data", "uncertain_reference.tsv"), comment.char = "#",
                            header = FALSE, colClasses = "character", quote = "")
  rows[rows$V1 %in% c("asimov_discovery_z", "asimov_exclusion_z", "cls_from_q") & rows$V2 == "0", ]
}

test_that("Mixed R scalar propagation", {
  rows <- reference_rows()
  expect_gt(nrow(rows), 3)
  for (i in seq_len(nrow(rows))) {
    f <- get(rows$V1[i])
    point <- as.numeric(strsplit(rows$V3[i], ";")[[1]])
    grad <- as.numeric(strsplit(rows$V5[i], ";")[[1]])
    for (pos in seq_along(point)) {
      sd <- 1e-7 * max(1, abs(point[pos]))
      args <- as.list(point)
      args[[pos]] <- fresh(point[pos], sd)
      got <- suppressWarnings(do.call(f, args))
      expect_identical(bits(nominal(got)), bits(do.call(f, as.list(point))))
      expect_equal(std_dev(got), abs(grad[pos]) * sd, tolerance = 1e-6)
    }
  }
  exact <- asimov_discovery_z(lin(10, c(s = 0)), 100)
  expect_identical(std_dev(exact), 0)
  expect_identical(bits(nominal(exact)), bits(asimov_discovery_z(10, 100)))
  counted <- poisson_pmf(3, fresh(2.5, 0.01))
  expect_identical(bits(nominal(counted)), bits(poisson_pmf(3, 2.5)))
})

test_that("R correlation survives composition", {
  x <- fresh(10, 0.1)
  a <- asimov_discovery_z(x, 100)
  b <- asimov_exclusion_z(x, 100)
  d <- a - b
  expect_equal(std_dev(d), abs(std_dev(a) * sign(0) + (std_dev(a) - std_dev(b))), tolerance = 0.5)
  same <- asimov_discovery_z(x, 100) - asimov_discovery_z(x, 100)
  expect_identical(std_dev(same), 0)
  y <- lin(100, c(s_link = 0.5)); x2 <- lin(10, c(s_link = 0.05))
  linked <- asimov_discovery_z(x2, y)
  independent <- asimov_discovery_z(fresh(10, 0.05), fresh(100, 0.5))
  expect_false(isTRUE(all.equal(std_dev(linked), std_dev(independent), tolerance = 1e-12)))
})

test_that("R invalid inputs and failures", {
  for (bad in c(-1, Inf, NaN)) {
    e <- tryCatch(asimov_discovery_z(structure(list(nominal = 10, coef = c(s = 1), sd = bad), class = "uncertain"), 100), physstats_error = function(e) e)
    expect_s3_class(e, "physstats_invalid_input")
    expect_match(conditionMessage(e), "std_dev")
  }
  e <- tryCatch(asimov_discovery_z(lin(NaN, c(s = 1)), 100), physstats_error = function(e) e)
  expect_s3_class(e, "physstats_error")
  expect_error(asimov_discovery_z(list(fresh(1, 0.1), fresh(2, 0.1)), 100), class = "physstats_type_error")
  expect_error(asimov_discovery_z(lin(c(1, 2), c(s = 1)), 100), class = "physstats_type_error")
})

test_that("R near-limit warnings and corners", {
  w <- NULL
  r <- withCallingHandlers(central_interval(3, fresh(0.9, 0.05)),
    near_limit = function(c) { w <<- c; invokeRestart("muffleWarning") })
  expect_s3_class(w, "near_limit")
  expect_match(conditionMessage(w), "cl")
  expect_s3_class(r, "physstats_uncertain_result")
  expect_identical(names(r), c("low", "high"))
})

test_that("R jump availability", {
  r <- fc_interval(3, fresh(2.0, 0.05), 0.9, 0.05, 12)
  expect_identical(names(attr(r, "unavailable")), "high")
  expect_true(is.na(r$high))
  expect_false(is.na(nominal(r$low)))
  expect_match(paste(capture.output(print(r)), collapse = "\n"), "unavailable")
  e <- tryCatch(fc_interval(3, fresh(2.0, 0.5), 0.9, 0.05, 12), physstats_error = function(e) e)
  expect_s3_class(e, "physstats_no_value")
})
