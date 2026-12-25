# Run the uncertain example of r/README.md and compare its output with the documented block.
root <- Sys.getenv("RICEMATH_PHYSSTATS_ROOT", "../../..")

test_that("Executable fraction example of the README", {
  text <- paste(readLines(file.path(root, "r", "README.md")), collapse = "\n")
  code <- sub("(?s).*<!-- fraction example -->\n```r\n(.*?)\n```\nThe output is:.*", "\\1", text, perl = TRUE)
  shown <- sub("(?s).*<!-- fraction example output -->\n```text\n(.*?)\n```.*", "\\1", text, perl = TRUE)
  expect_false(identical(code, text))
  got <- capture.output(eval(parse(text = code), envir = new.env(parent = globalenv())))
  expect_identical(paste(got, collapse = "\n"), shown)
})

test_that("Executable R example of the README", {
  text <- paste(readLines(file.path(root, "r", "README.md")), collapse = "\n")
  code <- sub("(?s).*<!-- uncertain example -->\n```r\n(.*?)\n```\nThe output is:.*", "\\1", text, perl = TRUE)
  shown <- sub("(?s).*<!-- uncertain example output -->\n```text\n(.*?)\n```.*", "\\1", text, perl = TRUE)
  expect_false(identical(code, text))
  got <- capture.output(eval(parse(text = code), envir = new.env(parent = globalenv())))
  expect_identical(paste(got, collapse = "\n"), shown)
})
