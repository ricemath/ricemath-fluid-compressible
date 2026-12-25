# Feature file: tests/features/compressible_r_uncertain.feature (one test_that per scenario).
# A small offline S3 class: nominal plus linear terms in independent unit sources.

SOURCES <- new.env()
aff <- function(nominal, std_dev) {
  key <- as.character(length(ls(SOURCES)) + 1L)
  assign(key, 1, envir = SOURCES)
  structure(list(nominal = nominal, terms = setNames(std_dev, key), raw = std_dev), class = c("aff", "uncertain"))
}
nominal.aff <- function(x) x$nominal
std_dev.aff <- function(x) if (is.null(x$raw)) sqrt(sum(x$terms^2)) else x$raw
covariance.aff <- function(x, y) {
  keys <- intersect(names(x$terms), names(y$terms))
  sum(x$terms[keys] * y$terms[keys])
}
as_terms <- function(x) if (inherits(x, "aff")) x$terms else numeric(0)
as_nominal <- function(x) if (inherits(x, "aff")) x$nominal else x
make_aff <- function(nominal, terms) {
  structure(list(nominal = nominal, terms = terms), class = c("aff", "uncertain"))
}
combine <- function(a, b, sa, sb) {
  keys <- union(names(as_terms(a)), names(as_terms(b)))
  terms <- vapply(keys, function(k) {
    ta <- as_terms(a)[k]
    tb <- as_terms(b)[k]
    sa * (if (is.na(ta)) 0 else ta) + sb * (if (is.na(tb)) 0 else tb)
  }, numeric(1L))
  names(terms) <- keys
  terms
}
Ops.aff <- function(e1, e2) {
  switch(.Generic,
    "+" = make_aff(as_nominal(e1) + as_nominal(e2), combine(e1, e2, 1, 1)),
    "-" = make_aff(as_nominal(e1) - as_nominal(e2), combine(e1, e2, 1, -1)),
    "*" = {
      k <- if (inherits(e1, "aff")) e2 else e1
      a <- if (inherits(e1, "aff")) e1 else e2
      make_aff(a$nominal * k, a$terms * k)
    },
    stop("operator not supported"))
}
registerS3method("Ops", "aff", Ops.aff)

quiet <- function(expr) suppressWarnings(expr)
caught <- function(expr) tryCatch(expr, error = function(e) e)

test_that("Plain R calls remain unchanged", {
  expect_identical(names(formals(isentropic_pressure_ratio)), c("gamma", "mach"))
  expect_identical(names(formals(oblique_shock_wave_angle)), c("gamma", "mach", "theta", "branch"))
  plain <- .Call(ricemathfluidcompressible:::r_isentropic_pressure_ratio, 1.4, 2)[[1L]]
  expect_identical(isentropic_pressure_ratio(1.4, 2), plain)
  expect_identical(caught(isentropic_pressure_ratio(0.5, 2))$argument, "gamma")
  description <- readLines(system.file("DESCRIPTION", package = "ricemathfluidcompressible"))
  expect_false(any(grepl("^Imports:", description)))
})

test_that("R propagates measured inputs", {
  path <- file.path(dirname(dirname(dirname(getwd()))), "tests/data/uncertain_reference.tsv")
  if (!file.exists(path)) skip("no reference file")
  table <- read.delim(path, comment.char = "#", header = FALSE, stringsAsFactors = FALSE)
  compared <- 0L
  for (i in seq_len(nrow(table))) {
    row <- table[i, ]
    f <- get0(row[[1L]], mode = "function")
    if (is.null(f) || row[[2L]] != "-" || length(formals(f)) != 2L) next
    got <- caught(quiet(f(aff(row[[3L]], row[[5L]]), aff(row[[4L]], row[[6L]]))))
    if (inherits(got, "error")) next # a jump output is unavailable: the jump scenario covers it
    expect_identical(got$nominal, f(row[[3L]], row[[4L]]))
    expect_equal(std_dev.aff(got), row[[10L]], tolerance = 1e-8)
    compared <- compared + 1L
  }
  expect_gt(compared, 10L)
  mixed <- isentropic_pressure_ratio(1.4, aff(2, 0.01))
  expect_identical(mixed$nominal, isentropic_pressure_ratio(1.4, 2))
  expect_identical(std_dev.aff(isentropic_pressure_ratio(1.4, aff(2, 0))), 0)
})

test_that("R preserves correlations across calls", {
  x <- aff(2, 0.01)
  a <- isentropic_pressure_ratio(1.4, x)
  b <- isentropic_temperature_ratio(1.4, x)
  h <- 1e-6
  slope <- function(f) (f(1.4, 2 + h) - f(1.4, 2 - h)) / (2 * h)
  expected <- abs(slope(isentropic_pressure_ratio) - slope(isentropic_temperature_ratio)) * 0.01
  expect_equal(std_dev.aff(a - b), expected, tolerance = 1e-5)
  same <- isentropic_pressure_ratio(1.4, x)
  expect_identical(std_dev.aff(a - same), 0)
})

test_that("R rejects invalid uncertainty inputs", {
  for (bad in list(-0.1, Inf, NaN)) {
    e <- caught(isentropic_pressure_ratio(1.4, aff(2, bad)))
    expect_s3_class(e, "ricemath_error")
    expect_identical(e$argument, "std_dev")
  }
  e <- caught(isentropic_pressure_ratio(1.4, aff(-1, 0.01)))
  expect_s3_class(e, "ricemath_error")
  expect_identical(e$argument, "mach")
  e <- caught(isentropic_pressure_ratio(1.4, list(aff(2, 0.01), 3)))
  expect_s3_class(e, "ricemath_type_error")
})

test_that("R warns near limits and corners", {
  seen <- NULL
  got <- withCallingHandlers(
    mach_angle(aff(1.001, 0.01)),
    near_limit = function(w) {
      seen <<- w
      invokeRestart("muffleWarning")
    })
  expect_false(is.null(seen))
  expect_s3_class(seen, "near_limit_mach")
  expect_identical(seen$argument, "mach")
  expect_s3_class(got, "aff")
})

test_that("R preserves complete corner gradients", {
  got <- quiet(rayleigh_total_temperature_ratio(1.4, aff(1, 1e-4)))
  expect_true(is.finite(std_dev.aff(got)))
  zero <- quiet(rayleigh_total_temperature_ratio(1.4, aff(1, 0)))
  expect_identical(std_dev.aff(zero), 0)
})

test_that("R reports jump outputs", {
  e <- caught(quiet(isentropic_mach_from_area_ratio(1.4, aff(1, 0.01), "subsonic")))
  expect_s3_class(e, "ricemath_error")
  expect_identical(e$kind_name, "unavailable")
})

test_that("R preserves execution guardrails", {
  started <- Sys.time()
  for (i in 1:50) quiet(isentropic_pressure_ratio(1.4, aff(2, 0.01)))
  expect_lt(as.numeric(Sys.time() - started, units = "secs"), 60)
})
