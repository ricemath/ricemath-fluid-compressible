caught <- function(expr) tryCatch(expr, ricemath_error = function(e) e)

test_that("a rejected input is an R error that names the input", {
  e <- caught(isentropic_pressure_ratio(0.5, 2))
  expect_s3_class(e, "ricemath_error")
  expect_identical(e$kind, 1L)
  expect_identical(e$argument, "gamma")
  expect_identical(caught(isentropic_pressure_ratio(1.4, -1))$argument, "mach")
  expect_identical(caught(isentropic_pressure_ratio_f32(1.4, NaN))$argument, "mach")
  expect_identical(caught(isentropic_pressure_ratio(NA, 2))$argument, "gamma")
})

test_that("a value of the wrong type or length is an R error", {
  expect_identical(caught(mach_angle("2"))$argument, "mach")
  expect_identical(caught(mach_angle(c(2, 3)))$argument, "mach")
  expect_identical(caught(isentropic_mach_from_area_ratio(1.4, 2, "fast"))$argument, "regime")
  expect_identical(caught(oblique_shock_wave_angle(1.4, 2, 0.1, NA))$argument, "branch")
})

test_that("the process goes on after an error", {
  for (i in 1:100) caught(normal_shock_mach(1.4, 0.5))
  expect_gt(normal_shock_mach(1.4, 2), 0)
})

test_that("library information is available", {
  expect_match(rm_version(), "^[0-9]+\\.[0-9]+\\.[0-9]+")
  code <- 1L + 256L * 2L
  expect_identical(rm_error_kind(code), 1L)
  expect_identical(rm_error_kind_name(code), rm_status_name(1L))
  expect_true(nzchar(rm_status_name(0L)))
})
