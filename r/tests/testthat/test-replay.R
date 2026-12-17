root <- Sys.getenv("RICEMATH_PHYSSTATS_ROOT", "../../..")

replay <- function(file, single) {
  path <- file.path(root, "tests", "fixtures", file)
  rows <- utils::read.delim(path, comment.char = "#", colClasses = "character", quote = "")
  eps <- if (single) 2^-23 else 2^-52
  exported <- setdiff(getNamespaceExports("physstats"), "physstats_version")
  expect_setequal(unique(rows$function.), exported)
  failures <- character()
  key <- paste(rows$function., rows$case)
  for (group in split(seq_len(nrow(rows)), key)) {
    first <- rows[group[1], ]
    args <- as.list(as.numeric(strsplit(first$args, ",", fixed = TRUE)[[1]]))
    got <- tryCatch(
      do.call(get(first$function., asNamespace("physstats")), c(args, single = single)),
      physstats_error = function(e) e
    )
    for (i in group) {
      row <- rows[i, ]
      label <- paste(row$function., row$case)
      if (row$error != "-") {
        ok <- if (row$error == "NoValue") {
          inherits(got, "physstats_no_value")
        } else {
          inherits(got, "physstats_invalid_input") &&
            identical(paste0("InvalidInput:", got$field), row$error)
        }
      } else if (inherits(got, "physstats_error")) {
        ok <- FALSE
      } else {
        y <- unname(got[as.integer(row$index) + 1L])
        o <- as.numeric(row$o)
        bound <- as.numeric(row$k) * eps * as.numeric(row$scale)
        ok <- isTRUE(y == o) || isTRUE(abs(y - o) <= bound)
      }
      if (!ok) failures <- c(failures, label)
    }
  }
  expect_identical(head(failures, 20), character())
  expect_gt(nrow(rows), 100)
}

test_that("each function agrees with the f64 fixtures", {
  replay("cases.tsv", FALSE)
})

test_that("each function agrees with the f32 fixtures", {
  replay("cases_f32.tsv", TRUE)
})
