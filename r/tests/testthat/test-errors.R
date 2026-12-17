test_that("rejected input gives an error condition and R keeps running", {
  e <- tryCatch(normal_sf(NaN), physstats_error = function(e) e)
  expect_s3_class(e, "physstats_invalid_input")
  expect_identical(e$field, "z")
  expect_error(poisson_pmf(-1, 1), class = "physstats_invalid_input")
  expect_error(poisson_pmf(1.5, 1), class = "physstats_invalid_input")
  expect_error(poisson_pmf(NA, 1), class = "physstats_invalid_input")
  expect_error(poisson_pmf(1e10, 1), class = "physstats_invalid_input")
  expect_error(normal_sf(c(1, 2)), class = "physstats_invalid_input")
  expect_error(normal_sf("1"), class = "physstats_invalid_input")
  expect_error(upper_limit(3, 2, single = TRUE), class = "physstats_invalid_input")
  expect_error(discovery_count(1e7, 40), class = "physstats_no_value")
  expect_equal(normal_sf(0), 0.5)
})

test_that("the version is the package version", {
  expect_identical(physstats_version(), as.character(utils::packageVersion("physstats")))
})

test_that("the example of the user page prints the documented output", {
  root <- Sys.getenv("RICEMATH_PHYSSTATS_ROOT", "../../..")
  page <- readLines(file.path(root, "r", "README.md"))
  block <- function(marker) {
    start <- which(page == marker) + 1L
    end <- which(page == "```")
    page[seq(start + 1L, min(end[end > start]) - 1L)]
  }
  code <- parse(text = block("<!-- example -->"))
  env <- new.env(parent = globalenv())
  output <- capture.output(for (line in code) eval(line, env))
  expect_identical(output, block("<!-- example output -->"))
})
