root <- Sys.getenv("RICEMATH_PHYSSTATS_ROOT", "../../..")

# Relative tolerance of tests/fraction_cash.rs, by function.
tolerance <- c(beta_cdf = 1e-9, beta_quantile = 1e-12, bayes = 1e-11, median = 1e-11,
               exact = 1e-10, wilson = 1e-10, cstat_expected = 1e-9,
               cash = 1e-13, cstat = 1e-13, wstat = 1e-12)

numbers <- function(text) as.numeric(strsplit(text, " ", fixed = TRUE)[[1]])

call_row <- function(name, a) {
  p <- strsplit(a, "|", fixed = TRUE)[[1]]
  x <- lapply(p, numbers)
  s <- function(i) x[[i]]
  switch(name,
    beta_cdf = beta_cdf(s(1), s(2), s(3)),
    beta_quantile = beta_quantile(s(1), s(2), s(3)),
    bayes = fraction_interval_bayes(s(1), s(2), s(3), s(4), s(5)),
    median = fraction_median_bayes(s(1), s(2), s(3), s(4)),
    exact = fraction_interval_exact(s(1), s(2), s(3)),
    wilson = fraction_interval_wilson(s(1), s(2), s(3)),
    cstat_expected = cstat_expected(s(1)),
    cash = cash(s(1), s(2)),
    cstat = cstat(s(1), s(2)),
    wstat = wstat(s(1), s(2), s(3), s(4)))
}

test_that("each fraction and Cash function agrees with tests/data/fraction_cash.tsv", {
  lines <- readLines(file.path(root, "tests", "data", "fraction_cash.tsv"))
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  expect_gt(length(lines), 40)
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    got <- unname(call_row(f[1], f[2]))
    want <- numbers(f[3])
    expect_equal(got, want, tolerance = tolerance[[f[1]]], info = line)
  }
})

test_that("float results agree with double results to float accuracy", {
  expect_equal(fraction_interval_wilson(3, 10, 0.9, single = TRUE),
               fraction_interval_wilson(3, 10, 0.9), tolerance = 1e-4)
  expect_equal(wstat(c(10, 3), c(20, 4), 2, c(3, 1), single = TRUE),
               wstat(c(10, 3), c(20, 4), 2, c(3, 1)), tolerance = 1e-4)
  expect_equal(cstat_expected(4, single = TRUE), cstat_expected(4), tolerance = 1e-4)
})

test_that("invalid input gives an error condition", {
  expect_error(fraction_interval_wilson(11, 10, 0.9), class = "physstats_invalid_input")
  expect_error(beta_cdf(0.5, -1, 2), class = "physstats_invalid_input")
  expect_error(cash(c(1, 2), c(1)), class = "physstats_invalid_input")
  expect_error(wstat(c(1, 2), c(1), 2, c(1, 2)), class = "physstats_invalid_input")
  expect_error(cstat(c(1, -2), c(1, 2)), class = "physstats_invalid_input")
})
