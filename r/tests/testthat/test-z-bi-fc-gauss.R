root <- Sys.getenv("RICEMATH_PHYSSTATS_ROOT", "../../..")

# Given the reference rows of tests/data, when each function is called, then it agrees to the Rust tolerance.
near <- function(got, want, tol) abs(got - want) <= tol * max(1, abs(want))

test_that("the binomial on/off and Gaussian Feldman-Cousins functions agree with the reference rows", {
  lines <- readLines(file.path(root, "tests", "data", "z_bi_fc_gauss.tsv"))
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  expect_gt(length(lines), 100)
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    a <- as.numeric(strsplit(f[2], "|", fixed = TRUE)[[1]])
    v <- as.numeric(strsplit(f[3], " ", fixed = TRUE)[[1]])
    if (f[1] == "zbi") {
      p <- onoff_p_bi(a[1], a[2], a[3])
      expect_true(abs(p - v[1]) <= 1e-11 * abs(v[1]), info = line)
      if (a[1] == 0) {
        e <- tryCatch(onoff_z_bi(a[1], a[2], a[3]), physstats_error = function(e) e)
        expect_s3_class(e, "physstats_no_value")
      } else {
        expect_true(near(onoff_z_bi(a[1], a[2], a[3]), v[2], 1e-11), info = line)
      }
    } else if (f[1] == "fcacc") {
      r <- fc_gauss_acceptance(a[1], a[2])
      expect_true(near(r[["low"]], v[1], 1e-10) && near(r[["high"]], v[2], 1e-10), info = line)
    } else if (f[1] == "fcint") {
      r <- fc_gauss_interval(a[1], a[2])
      expect_true(near(r[["low"]], v[1], 1e-10) && near(r[["high"]], v[2], 1e-10), info = line)
      s <- fc_gauss_interval_sigma(2 * a[1], 2, a[2])
      expect_true(near(s[["high"]], 2 * r[["high"]], 1e-10), info = line)
      expect_length(fc_gauss_interval(a[1], a[2], single = TRUE), 2)
    }
  }
})

test_that("invalid input gives physstats_invalid_input and R keeps running", {
  e <- tryCatch(onoff_p_bi(3, 3, 0), physstats_error = function(e) e)
  expect_s3_class(e, "physstats_invalid_input")
  e <- tryCatch(fc_gauss_interval(1, 2), physstats_error = function(e) e)
  expect_s3_class(e, "physstats_invalid_input")
  e <- tryCatch(fc_gauss_interval_sigma(1, 0, 0.9), physstats_error = function(e) e)
  expect_s3_class(e, "physstats_invalid_input")
})
