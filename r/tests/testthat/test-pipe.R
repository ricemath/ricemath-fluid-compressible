# Replays the pipe flow functions against the reference rows of tests/pipe_flow/refs.rs
# (made by tools/oracle/gen_pipe_flow.py; read in place) at the tolerance of tests/pipe_flow.rs,
# and checks that every pipe flow function of the C header is in the package.
root <- "../../.."

refs <- readLines(file.path(root, "tests/pipe_flow/refs.rs"))
block <- function(tag) {
  start <- grep(paste0("const ", tag, ":"), refs)
  rows <- character()
  for (line in refs[(start + 1):length(refs)]) {
    if (grepl("^\\];", line)) break
    rows <- c(rows, line)
  }
  lapply(rows, function(r) as.numeric(strsplit(gsub("[][_ ]|,$", "", r), ",")[[1]]))
}
iso <- block("ISO")
adi <- block("ADI")

near <- function(got, want, tol) expect_lte(abs(got - want), tol * abs(want))
caught <- function(expr) tryCatch(expr, ricemath_error = function(e) e)

test_that("the isothermal functions match the reference rows", {
  expect_length(iso, 5L)
  for (row in iso) {
    p1 <- row[1]; g <- row[2]; t <- row[3]; r <- row[4]; f <- row[5]; l <- row[6]; d <- row[7]; p2 <- row[8]
    flow <- isothermal_mass_flux(p1, p2, t, r, f, l, d)
    expect_named(flow, c("mass_flux", "outlet_pressure", "choked"))
    expect_identical(unname(flow["choked"]), 0)
    near(flow[["mass_flux"]], g, 1e-9)
    near(isothermal_outlet_pressure(p1, g, t, r, f, l, d), p2, 1e-9)
    near(isothermal_inlet_pressure(p2, g, t, r, f, l, d), p1, 1e-9)
  }
})

test_that("the isothermal flow chokes and the choke ratio solves its equation", {
  ratio <- isothermal_choke_pressure_ratio(0.02 * 100 / 0.05)
  expect_identical(isothermal_choke_pressure_ratio(0), 1)
  near(ratio^2 - 1 - 2 * log(ratio), 40, 1e-9)
  flow <- isothermal_mass_flux(5e5, 1e3, 300, 287.05, 0.02, 100, 0.05)
  expect_identical(unname(flow["choked"]), 1)
  near(flow[["outlet_pressure"]], 5e5 / ratio, 1e-9)
})

test_that("the adiabatic function matches the reference rows", {
  expect_length(adi, 6L)
  r <- 287.05; t1 <- 300; p1 <- 3e5
  for (row in adi) {
    gamma <- row[1]; m1 <- row[2]; n <- row[3]
    flow <- adiabatic_mass_flux(gamma, p1, t1, p1 * row[5], r, n)
    expect_named(flow, c("mass_flux", "mach_1", "mach_2", "temperature_2", "outlet_pressure", "choked"))
    expect_identical(unname(flow["choked"]), 0)
    near(flow[["mach_1"]], m1, 1e-8)
    near(flow[["mach_2"]], row[4], 1e-8)
    near(flow[["temperature_2"]], t1 * row[6], 1e-9)
    near(flow[["mass_flux"]], p1 * m1 * sqrt(gamma / (r * t1)), 1e-8)
  }
  choked <- adiabatic_mass_flux(1.4, 3e5, 300, 1e3, 287.05, 32)
  expect_identical(unname(choked["choked"]), 1)
  expect_identical(unname(choked["mach_2"]), 1)
})

test_that("the volume flow at the reference state is the ideal gas law", {
  near(volumetric_flow_at_reference(2, 287.05, 101325, 273.15), 2 * 287.05 * 273.15 / 101325, 1e-14)
  expect_identical(volumetric_flow_at_reference(0, 287.05, 1e5, 300), 0)
})

test_that("the 32-bit forms agree with the 64-bit forms", {
  row <- iso[[1]]
  got <- isothermal_mass_flux_f32(row[1], row[8], row[3], row[4], row[5], row[6], row[7])
  near(got[["mass_flux"]], row[2], 1e-3)
})

test_that("an invalid input is an R error that names the input", {
  expect_identical(caught(isothermal_mass_flux(0, 4e5, 300, 287.05, 0.02, 100, 0.05))$argument, "p1")
  expect_identical(caught(isothermal_mass_flux(5e5, 6e5, 300, 287.05, 0.02, 100, 0.05))$argument, "p2")
  expect_identical(caught(isothermal_mass_flux(5e5, 4e5, 300, 287.05, 0.02, -1, 0.05))$argument, "length")
  expect_identical(caught(isothermal_choke_pressure_ratio(-1))$argument, "loss")
  expect_identical(caught(isothermal_outlet_pressure(5e5, 100, 300, 287.05, 0.02, 100, 0))$argument, "diameter")
  expect_identical(caught(isothermal_inlet_pressure(4e5, 100, NaN, 287.05, 0.02, 100, 0.05))$argument, "temperature")
  expect_identical(caught(adiabatic_mass_flux(0.5, 3e5, 300, 2e5, 287.05, 5))$argument, "gamma")
  expect_identical(caught(volumetric_flow_at_reference(1, 287.05, 0, 300))$argument, "reference_pressure")
  expect_s3_class(caught(volumetric_flow_at_reference("1", 287.05, 1e5, 300)), "ricemath_error")
})

test_that("every pipe flow function of the C header is in the package", {
  text <- readLines(file.path(root, "capi/include/ricemath_fluid_compressible_pipe_flow.h"))
  found <- grep("^int32_t rm_comp_\\w+\\(.*rm_comp_error_detail \\*detail\\);", text, value = TRUE)
  names <- sub("_f32$", "", sub("^int32_t rm_comp_(\\w+)\\(.*", "\\1", found))
  expect_length(unique(names), 6L)
  missing <- setdiff(unique(names), getNamespaceExports("ricemathfluidcompressible"))
  expect_identical(missing, character())
})
