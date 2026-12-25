## Numbers with an uncertainty (optional)

This section is optional. Plain calls do not change: a plain number gives the same type and the same result bits as before, and the package has no `Imports` entry for an uncertainty package.

All 50 functions (and their `_f32` forms) accept an uncertain number in place of a plain number, under the same function name. An uncertain number is an S3 object of class `uncertain`. You supply the accessors `nominal()` and `std_dev()` for its class, and the arithmetic operators. A `covariance()` accessor is optional and gives correlation between the inputs of one call.

Plain call and uncertain call side by side:

<!-- uncertainty example -->
```r
library(ricemathfluidcompressible)

measured <- function(nominal, std_dev) {
  structure(list(nominal = nominal, std_dev = std_dev), class = c("measured", "uncertain"))
}
nominal.measured <- function(x) if (inherits(x, "measured")) x$nominal else x
std_dev.measured <- function(x) x$std_dev
Ops.measured <- function(e1, e2) {
  one <- if (inherits(e1, "measured")) e1 else e2
  other <- if (inherits(e1, "measured")) e2 else e1
  scale <- if (.Generic == "*") abs(other) else 1
  measured(get(.Generic)(nominal.measured(e1), nominal.measured(e2)), scale * one$std_dev)
}

isentropic_pressure_ratio(1.4, 2)
result <- isentropic_pressure_ratio(1.4, measured(2, 0.02))
nominal.measured(result)
std_dev.measured(result)
```

The output is:

<!-- uncertainty output -->
```
[1] 7.824449
[1] 7.824449
[1] 0.2434273
```

The nominal of the uncertain result has the same bits as the plain result. When the interval of two deviations around an input leaves its valid range, or the point is near a corner, the call returns the result and signals a warning of class `near_limit` with the input name. A point where the C function gives an error raises the error of the binding, with the input or output name. A bad `std_dev` is named in the error. A list with an uncertain element gives `ricemath_type_error`: pass scalars.

Use one uncertain input in two calls and subtract the results: the deviation follows the combined derivative, not that of independent values, when the class of the caller tracks its sources.

## Library information

- `rm_version()`: the version of the C library, as text.
- `rm_error_kind(code)`: the error kind of a return code of the C library.
- `rm_error_kind_name(code)`: the name of that kind.
- `rm_status_name(status)`: the name of a kind number.

Not in this language: isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, batch_kernel

## Release notes

First version of the R package: every function of the C library header, in double and single precision.

## Source

The source of the R package is in <https://github.com/ricemath/ricemath-fluid-compressible/tree/main/r>.
