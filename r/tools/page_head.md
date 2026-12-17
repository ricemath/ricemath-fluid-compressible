## What the library does

The library does the arithmetic of gas flow at high speed: isentropic flow, normal and oblique shocks, Prandtl-Meyer expansions, and duct flow with friction (Fanno) or heating (Rayleigh). It assumes a perfect gas. This R package calls the C library of the same project.

## Install

You need R, a C compiler and Rust. Get the source, build the C library, then install the package. Run these commands in the folder of the source:

```sh
git clone https://github.com/ricemath/ricemath-fluid-compressible
cd ricemath-fluid-compressible
cargo build --release -p ricemath-fluid-compressible-capi
R CMD INSTALL --preclean --clean r
```

The package is not on CRAN.

## Example

Air (gamma 1.4) flows at Mach 2 and meets a normal shock.

<!-- example -->
```r
library(ricemathfluidcompressible)
isentropic_pressure_ratio(1.4, 2)
normal_shock_mach(1.4, 2)
isentropic_mach_from_area_ratio(1.4, 2, "supersonic")
```

The output is:

<!-- output -->
```
[1] 7.824449
[1] 0.5773503
[1] 2.197198
```

## How to read an error

A function that has no answer raises an R error. R does not stop your session, and you can catch the error:

```r
answer <- tryCatch(
  isentropic_pressure_ratio(0.5, 2),
  ricemath_error = function(e) e
)
answer$kind_name  # what went wrong
answer$argument   # which input, here "gamma"
```

The error has these parts:

- `kind`: 1 an input is out of range, 2 no answer exists, 3 the solver did not finish, 4 an output pointer is missing, 5 the library failed inside, 6 an unknown error.
- `kind_name`: the name of the kind.
- `argument`: the name of the input that is wrong. It is `NA` when no single input is to blame.
- `reason`: more words about the problem. It can be empty.

Each input is one value, not a vector. To compute many values, use `vapply`:

```r
vapply(c(1.5, 2, 3), function(m) isentropic_pressure_ratio(1.4, m), numeric(1))
```

## Single precision

Each function below also has a form that ends in `_f32`, for example `isentropic_pressure_ratio_f32`. It computes in single precision and takes the same inputs.
