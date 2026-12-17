root <- Sys.getenv("RICEMATH_PHYSSTATS_ROOT", "../../..")

replay <- function(file, single) {
  rows <- utils::read.delim(file.path(root, "tests", "fixtures", file), comment.char = "#",
                            colClasses = "character", quote = "")
  eps <- if (single) 2^-23 else 2^-52
  expect_setequal(c(unique(rows$function.), "physstats_version"), getNamespaceExports("physstats"))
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
