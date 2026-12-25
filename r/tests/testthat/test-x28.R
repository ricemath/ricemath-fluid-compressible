# Replays the X28 functions against tests/data/plain_api.txt (exact result bits of the Rust crate)
# and checks that every X28 function of the C header is in the package.
root <- "../../.."

# split a decimal 64-bit number into its high and low 32-bit parts without a 64-bit type
hilo <- function(text) {
  hi <- 0
  lo <- 0
  for (d in as.integer(strsplit(text, "")[[1]])) {
    lo <- lo * 10 + d
    hi <- hi * 10 + floor(lo / 2^32)
    lo <- lo %% 2^32
  }
  c(hi, lo)
}

bits64 <- function(x) {
  raw <- writeBin(x, raw(), size = 8L, endian = "little")
  u <- function(r) sum(as.numeric(r) * 256^(0:3))
  c(u(raw[5:8]), u(raw[1:4]))
}

bits32 <- function(x) {
  u <- writeBin(x, raw(), size = 4L, endian = "little")
  sum(as.numeric(u) * 256^(0:3))
}

lines <- readLines(file.path(root, "tests/data/plain_api.txt"))
lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
rows <- strsplit(lines, "\t")
reference <- setNames(vapply(rows, `[`, "", 2L), vapply(rows, `[`, "", 1L))

points <- list(
  conical_shock_flow_taylor_maccoll = list(c(1.3, 2.0, 0.7), c(1.4, 2.5, 0.8), c(1.6, 3.0, 0.9)),
  shock_polar_velocity = list(c(1.3, 2.0, 0.7), c(1.4, 2.5, 0.8), c(1.6, 3.0, 0.9)),
  shock_polar_pressure = list(c(1.3, 2.0, 0.7), c(1.4, 2.5, 0.8), c(1.6, 3.0, 0.9)),
  end_wall_reflected_shock_pressure_ratio = list(c(1.3, 2.0), c(1.4, 2.5), c(1.6, 3.0)),
  conical_shock_max_cone_angle_taylor_maccoll = list(c(1.3, 2.0), c(1.4, 2.5), c(1.6, 3.0)),
  conical_shock_wave_angle_taylor_maccoll = list(list(1.3, 2.0, 0.15, "weak"),
    list(1.4, 2.5, 0.2, "strong"), list(1.6, 3.0, 0.25, "weak")),
  oblique_shock_regular_reflection = list(list(1.3, 2.0, 0.6, "weak"),
    list(1.4, 2.5, 0.55, "strong"), list(1.6, 3.0, 0.5, "weak")),
  vibrational_gamma = list(c(1.3, 3055, 500), c(1.4, 3055, 800), c(1.6, 3055, 1000)),
  vibrational_isentropic_mach = list(c(1.3, 3055, 2000, 500), c(1.4, 3055, 2000, 800),
    c(1.6, 3055, 2000, 1000)),
  vibrational_isentropic_pressure_ratio = list(c(1.3, 3055, 2000, 500), c(1.4, 3055, 2000, 800),
    c(1.6, 3055, 2000, 1000)),
  vibrational_normal_shock = list(c(1.3, 3055, 2.0, 500), c(1.4, 3055, 2.5, 800),
    c(1.6, 3055, 3.0, 1000))
)

test_that("each X28 function gives the bits of the Rust crate", {
  for (name in names(points)) {
    for (i in seq_along(points[[name]])) {
      args <- as.list(points[[name]][[i]])
      for (single in c(FALSE, TRUE)) {
        f <- get(if (single) paste0(name, "_f32") else name,
                 asNamespace("ricemathfluidcompressible"))
        want <- strsplit(reference[[sprintf("bits:%s:%s:%d", name, if (single) "f32" else "f64", i - 1L)]], ",")[[1]]
        got <- unname(do.call(f, args))
        expect_length(got, length(want))
        for (k in seq_along(want)) {
          if (single) {
            expect_identical(bits32(got[k]), as.numeric(want[k]), info = paste(name, i, k))
          } else {
            expect_identical(bits64(got[k]), hilo(want[k]), info = paste(name, i, k))
          }
        }
      }
    }
  }
})

test_that("a result with more than one number has names", {
  expect_named(conical_shock_flow_taylor_maccoll(1.4, 2.5, 0.8),
               c("cone_angle", "surface_mach", "surface_pressure_ratio"))
  expect_named(vibrational_normal_shock(1.4, 3055, 2.5, 800),
               c("pressure_ratio", "density_ratio", "temperature_ratio"))
})

test_that("an invalid input is an R error that names the input", {
  caught <- function(expr) tryCatch(expr, ricemath_error = function(e) e)
  expect_identical(caught(shock_polar_pressure(0.5, 2, 0.7))$argument, "gamma")
  expect_identical(caught(end_wall_reflected_shock_pressure_ratio(1.4, "fast"))$argument, "mach")
  expect_identical(caught(oblique_shock_regular_reflection(1.4, 2, 0.6, "up"))$argument, "branch")
  expect_s3_class(caught(vibrational_normal_shock(1.4, -1, 2, 500)), "ricemath_error")
})

test_that("every X28 function of the C header is in the package", {
  text <- readLines(file.path(root, "capi/include/ricemath_fluid_compressible_x28.h"))
  found <- grep("^int32_t rm_comp_\\w+\\(.*rm_comp_error_detail \\*detail\\);", text, value = TRUE)
  names <- sub("_f32$", "", sub("^int32_t rm_comp_(\\w+)\\(.*", "\\1", found))
  missing <- setdiff(unique(names), getNamespaceExports("ricemathfluidcompressible"))
  expect_identical(missing, character())
})
