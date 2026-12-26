root <- Sys.getenv("RICEMATH_PHYSSTATS_ROOT", "../../..")

numbers <- function(text) as.numeric(strsplit(text, " ", fixed = TRUE)[[1]])

test_that("each ratio row agrees with tests/data/count_ratio.tsv", {
  lines <- readLines(file.path(root, "tests", "data", "count_ratio.tsv"))
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  expect_gt(length(lines), 10)
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    a <- strsplit(f[2], "|", fixed = TRUE)[[1]]
    priors <- if (length(a) > 6) as.numeric(a[7:8]) else c(0.5, 0.5)
    fn <- if (f[1] == "ratio") count_ratio_interval else hardness_ratio_interval
    got <- fn(as.numeric(a[1]), as.numeric(a[2]), as.numeric(a[3]), as.numeric(a[4]),
              as.numeric(a[5]), a[6], priors[1], priors[2])
    want <- strsplit(f[3], " ", fixed = TRUE)[[1]]
    expect_equal(unname(got[["low"]]), as.numeric(want[1]), tolerance = 1e-9, info = line)
    if (want[2] == "none") {
      expect_true(is.na(got[["high"]]), info = line)
      expect_identical(attr(got, "kind"), "absent_limit")
    } else {
      expect_equal(unname(got[["high"]]), as.numeric(want[2]), tolerance = 1e-9, info = line)
      expect_identical(attr(got, "kind"), "ok")
    }
  }
})

test_that("an absent upper limit is NA with the kind absent_limit", {
  got <- count_ratio_interval(5, 0, 1, 1, 0.9, "exact")
  expect_identical(got[["high"]], NA_real_)
  expect_identical(attr(got, "kind"), "absent_limit")
  expect_gt(got[["low"]], 0)
})

test_that("float results agree and invalid input raises", {
  expect_equal(count_ratio_interval(5, 2, 1, 1, 0.9, single = TRUE)[["high"]],
               count_ratio_interval(5, 2, 1, 1, 0.9)[["high"]], tolerance = 1e-4)
  expect_error(count_ratio_interval(5, 2, 1, 1, 1.5), class = "physstats_invalid_input")
  expect_error(hardness_ratio_interval(5, 2, 1, 1, 0.9, "nope"), class = "physstats_invalid_input")
})
