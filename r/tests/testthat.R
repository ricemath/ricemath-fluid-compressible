library(testthat)
library(ricemathfluidcompressible)

# Run from the root of the source folder, or from r/tests (R CMD check).
folder <- if (dir.exists("r/tests/testthat")) "r/tests/testthat" else "testthat"
test_dir(folder, package = "ricemathfluidcompressible", load_package = "installed",
         stop_on_failure = TRUE, stop_on_warning = TRUE)
