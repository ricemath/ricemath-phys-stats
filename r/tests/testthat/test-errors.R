test_that("rejected input gives an error condition and R keeps running", {
  e <- tryCatch(normal_sf(NaN), physstats_error = function(e) e)
  expect_s3_class(e, "physstats_invalid_input")
  expect_identical(e$field, "z")
  for (n in list(-1, 1.5, NA, 1e10)) {
    expect_error(poisson_pmf(n, 1), class = "physstats_invalid_input")
  }
  expect_error(normal_sf(c(1, 2)), class = "physstats_invalid_input")
  expect_error(normal_sf("1"), class = "physstats_invalid_input")
  expect_error(upper_limit(3, 2, single = TRUE), class = "physstats_invalid_input")
  expect_error(discovery_count(1e7, 40), class = "physstats_no_value")
  expect_equal(normal_sf(0), 0.5)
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
  env <- new.env(parent = globalenv())
  output <- capture.output(for (line in parse(text = block("<!-- example -->"))) eval(line, env))
  expect_identical(output, block("<!-- example output -->"))
})
