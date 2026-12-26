# Replays the nozzle, compressor and pipeline functions against tests/data/nozzle_reference.tsv,
# tests/pipeline/refs.rs and tests/pipeline/refs_compression.rs (read in place, at the tolerances of
# tests/nozzle.rs, tests/pipeline.rs and tests/compression.rs), checks one invalid input for each
# function, and checks that every function of the two C headers is in the package.
root <- "../../.."
near <- function(got, want, tol) expect_lte(abs(got - want), tol * abs(want))
caught <- function(expr) tryCatch(expr, ricemath_error = function(e) e)
ns <- asNamespace("ricemathfluidcompressible")

test_that("every function of the nozzle, pipeline and pipe flow headers is in the package", {
  missing <- character()
  for (h in c("nozzle_pipeline", "pipe_flow")) {
    lines <- readLines(file.path(root, "capi/include", paste0("ricemath_fluid_compressible_", h, ".h")))
    found <- grep("^int32_t rm_comp_.*rm_comp_error_detail \\*detail\\);", lines, value = TRUE)
    names <- sub("^int32_t rm_comp_(\\w+)\\(.*", "\\1", found)
    missing <- c(missing, names[!vapply(names, exists, logical(1L), envir = ns, inherits = FALSE)])
  }
  expect_identical(missing, character())
})

rows <- local({
  lines <- readLines(file.path(root, "tests/data/nozzle_reference.tsv"))
  lines <- lines[!startsWith(lines, "#")]
  parts <- strsplit(lines, "\t")
  kind <- vapply(parts, `[`, "", 1L)
  split(lapply(parts, function(p) as.numeric(p[-1L])), kind)
})

test_that("the nozzle reference rows match", {
  for (r in rows$critical) near(nozzle_critical_pressure_ratio(r[1]), r[2], 1e-11)
  for (r in rows$choked_param) near(nozzle_choked_flow_parameter(r[1]), r[2], 1e-11)
  for (r in rows$param) near(nozzle_mass_flow_parameter(r[2], r[1]), r[3], 1e-11)
  for (r in rows$ratios) {
    tol <- if (r[2] < 1.01) 1e-8 else 1e-11
    got <- nozzle_pressure_ratios(r[2], r[1])
    for (i in 1:3) near(got[[i]], r[2 + i], tol)
  }
  for (r in rows$cf) {
    near(nozzle_thrust_coefficient(r[2], r[3], r[1]), r[4], if (r[2] < 1.01) 1e-8 else 1e-11)
  }
  for (r in rows$regime) expect_identical(nozzle_regime(r[2], r[3], r[1]), round(r[4]))
  for (r in rows$shock) {
    tol <- if (r[2] < 1.01) 1e-7 else 1e-10
    got <- nozzle_shock_location(r[2], r[3], r[1])
    for (i in 1:4) near(got[[i]], r[3 + i], tol)
  }
  for (r in rows$choked_mdot) {
    near(nozzle_choked_mass_flow(r[1], r[2], r[3], r[4], r[5]), r[6], 1e-11)
    near(nozzle_throat_area_for_mass_flow(r[6], r[2], r[3], r[4], r[5]), r[1], 1e-11)
  }
  for (r in rows$discharge) {
    got <- nozzle_discharge_mass_flow(r[1], r[2], r[3], r[4], r[5], r[6], r[7])
    near(got[["mass_flow"]], r[8], 1e-11)
    expect_identical(got[["choked"]], round(r[9]))
  }
  for (r in rows$cstar) near(nozzle_characteristic_velocity(r[1], r[2], r[3]), r[4], 1e-11)
  for (r in rows$isp) near(nozzle_specific_impulse(r[1], r[2]), r[3], 1e-11)
  near(nozzle_thrust(0.001, 1e6, 1.5), 1500, 1e-15)
  near(nozzle_mass_flow(0.001, 1, 1e6, 300, 1.4, 287.05), nozzle_choked_mass_flow(0.001, 1e6, 300, 1.4, 287.05), 1e-11)
  expect_gt(length(rows$regime), 100L)
})

test_that("the compression constants match", {
  lines <- readLines(file.path(root, "tests/pipeline/refs_compression.rs"))
  lines <- grep("const ", lines, value = TRUE)
  value <- function(n) as.numeric(gsub("_", "", sub(".*= ([0-9_.]+);.*", "\\1", grep(paste0(n, ":"), lines, value = TRUE))))
  near(isothermal_work_compression(1e5, 1e6, 300, 1), value("ISO_WORK"), 1e-13)
  near(isentropic_work_compression(300, 1.4, 1e5, 1e6, 1, 0.78), value("ISEN_WORK"), 1e-13)
  near(isentropic_t_rise_compression(286.8, 54050, 432400, 1.4, 1), value("T_RISE_ETA1"), 1e-13)
  near(isentropic_t_rise_compression(286.8, 54050, 432400, 1.4, 0.78), value("T_RISE_ETA078"), 1e-13)
  n <- polytropic_exponent(1.4, 0.78)
  near(n, value("POLY_EXP"), 1e-13)
  near(polytropic_efficiency_from_exponent(1.4, n), 0.78, 1e-13)
  s <- isentropic_efficiency_from_polytropic(10, 1.4, 0.78)
  near(s, value("ETA_S"), 1e-13)
  near(polytropic_efficiency_from_isentropic(10, 1.4, s), 0.78, 1e-12)
  expect_identical(compression_power(5000, 3), 15000)
  near(compression_power_mass(5000, 0.016, 2), 625000, 1e-15)
})

test_that("the sixty pipeline cases match", {
  lines <- readLines(file.path(root, "tests/pipeline/refs.rs"))
  start <- grep("const CASES:", lines)
  cases <- list()
  for (line in lines[(start + 1):length(lines)]) {
    if (grepl("^\\];", line)) break
    cases[[length(cases) + 1L]] <- as.numeric(strsplit(gsub("[][_ ]|,$", "", line), ",")[[1]])
  }
  expect_length(cases, 60L)
  for (row in cases) {
    f <- round(row[1])
    input <- list(sg = row[2], t_avg = row[3], length = row[4], diameter = row[5], p1 = row[6], p2 = row[7],
                  z_avg = row[8], efficiency = row[9], viscosity = row[10], t_std = 288.7, p_std = 101325)
    q <- row[11]
    near(pipeline_flow(f, input), q, 1e-12)
    near(pipeline_inlet_pressure(f, input, q), row[6], 1e-10)
    near(pipeline_outlet_pressure(f, input, q), row[7], 1e-10)
    near(pipeline_length(f, input, q), row[4], 1e-10)
    near(pipeline_diameter(f, input, q), row[5], 1e-10)
    all <- pipeline_flow_all(input)
    expect_length(all, 8L)
    near(all[[f + 1L]], q, 1e-12)
  }
})

test_that("each function rejects an invalid input", {
  good <- list(sg = 0.7, t_avg = 280, length = 1e5, diameter = 0.3, p1 = 9e6, p2 = 2e6, z_avg = 0.9,
               efficiency = 1, viscosity = 1e-5, t_std = 288.7, p_std = 101325)
  bad <- modifyList(good, list(sg = 0))
  calls <- list(
    nozzle_mass_flow_parameter = list(NaN, 1.4), nozzle_choked_flow_parameter = list(NaN),
    nozzle_mass_flow = list(NaN, 1, 1e6, 300, 1.4, 287), nozzle_choked_mass_flow = list(NaN, 1e6, 300, 1.4, 287),
    nozzle_throat_area_for_mass_flow = list(NaN, 1e6, 300, 1.4, 287),
    nozzle_critical_pressure_ratio = list(NaN), nozzle_thrust_coefficient = list(NaN, 0.1, 1.4),
    nozzle_thrust = list(NaN, 1e6, 1.5), nozzle_characteristic_velocity = list(NaN, 1.2, 400),
    nozzle_specific_impulse = list(NaN, 1700),
    nozzle_discharge_mass_flow = list(NaN, 1e6, 300, 8e5, 1.4, 287, 0.9),
    nozzle_pressure_ratios = list(NaN, 1.4), nozzle_shock_location = list(NaN, 0.6, 1.4),
    isothermal_work_compression = list(NaN, 1e6, 300, 1),
    isentropic_work_compression = list(NaN, 1.4, 1e5, 1e6, 1, 0.78),
    isentropic_t_rise_compression = list(NaN, 54050, 432400, 1.4, 1),
    polytropic_exponent = list(NaN, 0.78), polytropic_efficiency_from_exponent = list(NaN, 1.5),
    isentropic_efficiency_from_polytropic = list(NaN, 1.4, 0.78),
    polytropic_efficiency_from_isentropic = list(NaN, 1.4, 0.7),
    compression_power = list(NaN, 3), compression_power_mass = list(NaN, 0.016, 2),
    nozzle_regime = list(NaN, 0.6, 1.4),
    pipeline_flow = list(0, bad), pipeline_flow_all = list(bad),
    pipeline_inlet_pressure = list(0, bad, 30), pipeline_outlet_pressure = list(0, bad, 30),
    pipeline_length = list(0, bad, 30), pipeline_diameter = list(0, bad, 30)
  )
  expect_length(calls, 29L)
  for (name in names(calls)) {
    e <- caught(do.call(get(name, ns), calls[[name]]))
    expect_s3_class(e, "ricemath_error")
    expect_identical(e$kind, 1L)
    e32 <- caught(do.call(get(paste0(name, "_f32"), ns), calls[[name]]))
    expect_s3_class(e32, "ricemath_error")
  }
  expect_s3_class(caught(pipeline_flow(0, list(sg = 1))), "ricemath_error")
})
