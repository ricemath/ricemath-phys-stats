root <- Sys.getenv("RICEMATH_PHYSSTATS_ROOT", "../../..")

# Replayed by test-z-bi-fc-gauss.R from tests/data.
new_functions <- c("onoff_p_bi", "onoff_z_bi", "fc_gauss_acceptance", "fc_gauss_interval", "fc_gauss_interval_sigma")

replay <- function(file, single) {
  rows <- utils::read.delim(file.path(root, "tests", "fixtures", file), comment.char = "#",
                            colClasses = "character", quote = "")
  eps <- if (single) 2^-23 else 2^-52
  expect_setequal(c(unique(rows$function.), "physstats_version", new_functions), getNamespaceExports("physstats"))
  failures <- character()
  for (group in split(seq_len(nrow(rows)), paste(rows$function., rows$case))) {
    first <- rows[group[1], ]
    args <- as.list(as.numeric(strsplit(first$args, ",", fixed = TRUE)[[1]]))
    got <- tryCatch(
      do.call(get(first$function., asNamespace("physstats")), c(args, single = single)),
      physstats_error = function(e) e
    )
    for (i in group) {
      row <- rows[i, ]
      if (row$error == "NoValue") {
        ok <- inherits(got, "physstats_no_value")
      } else if (row$error != "-") {
        ok <- inherits(got, "physstats_invalid_input") &&
          identical(paste0("InvalidInput:", got$field), row$error)
      } else if (inherits(got, "physstats_error")) {
        ok <- FALSE
      } else {
        y <- unname(got[as.integer(row$index) + 1L])
        o <- as.numeric(row$o)
        ok <- isTRUE(y == o) || isTRUE(abs(y - o) <= as.numeric(row$k) * eps * as.numeric(row$scale))
      }
      if (!ok) failures <- c(failures, paste(row$function., row$case))
    }
  }
  expect_identical(head(failures, 20), character())
  expect_gt(nrow(rows), 100)
}

test_that("each function agrees with the f64 fixtures", replay("cases.tsv", FALSE))
test_that("each function agrees with the f32 fixtures", replay("cases_f32.tsv", TRUE))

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
