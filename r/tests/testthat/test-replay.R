# Replays every row of tests/fixtures. The test folder is three levels below the root.
root <- "../../.."

header_names <- function() {
  lines <- readLines(file.path(root, "capi/include/ricemath_fluid_compressible.h"))
  found <- grep("^int32_t rm_comp_.*rm_comp_error_detail \\*detail\\);", lines, value = TRUE)
  sub("^int32_t rm_comp_(\\w+)\\(.*", "\\1", found)
}

replay <- function(file, suffix, eps) {
  table <- read.delim(file.path(root, "tests/fixtures", file), comment.char = "#",
                      colClasses = "character", quote = "", check.names = FALSE)
  failures <- character()
  for (i in seq_len(nrow(table))) {
    row <- table[i, ]
    f <- get(paste0(row[["function"]], suffix), asNamespace("ricemathfluidcompressible"))
    given <- c(row$gamma, row$a1, row$a2)
    args <- as.list(as.numeric(given[given != "-"]))
    if (row$branch != "-") args <- c(args, row$branch)
    got <- tryCatch(do.call(f, args), ricemath_error = function(e) e)
    ok <- if (row$error == "NoValue") {
      inherits(got, "ricemath_error") && got$kind == 2L
    } else if (startsWith(row$error, "InvalidInput:")) {
      inherits(got, "ricemath_error") && got$kind == 1L &&
        identical(got$argument, sub("^InvalidInput:", "", row$error))
    } else if (inherits(got, "ricemath_error")) {
      FALSE
    } else {
      o <- as.numeric(row$o)
      bound <- as.numeric(row$k) * eps * as.numeric(row$scale)
      route_o <- isTRUE(got == o || abs(got - o) <= bound)
      route_x <- TRUE
      if (row$x != "-") {
        x <- as.numeric(row$x)
        route_x <- isTRUE(got == x || abs(got - x) <= bound + abs(x - o))
      }
      route_o && route_x
    }
    if (!ok) failures <- c(failures, paste(file, "row", i, row[["function"]]))
  }
  list(failures = failures, functions = unique(paste0(table[["function"]], suffix)))
}

double <- replay("values.tsv", "", 2^-52)
single <- replay("values_f32.tsv", "_f32", 2^-23)

test_that("double precision results agree with the fixtures", {
  expect_identical(head(double$failures, 20), character())
})

test_that("single precision results agree with the fixtures", {
  expect_identical(head(single$failures, 20), character())
})

test_that("every function of the header has fixture rows", {
  expect_setequal(c(double$functions, single$functions), header_names())
})
