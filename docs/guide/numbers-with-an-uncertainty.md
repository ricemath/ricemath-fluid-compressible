# Compute a result from measured numbers with an uncertainty

Use this page when an input is a measurement with a known error. For example, a Mach number of 2.00
that you know to within 0.02. You get the result and the standard deviation of the result.
You do not need this page for the plain calls. Every other page works without it.

In Rust, `Measured` is the type shared by the ricemath libraries (`ricemath_core::measured`). A measured number of another ricemath library goes into a `_u` function with no conversion. This API change is for release 0.2.0.

## When to use it and what std_dev means

Use an uncertain call when you want to know how much an error in an input changes the result.

`std_dev` is the standard deviation of a measured number. It has the unit of the number.
For a temperature, it is a temperature difference. A `std_dev` of 0 is an exact input.
When all inputs are exact, the result has a `std_dev` of 0.

A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

The result has the same value, bit for bit, as the plain call.

## Without uncertainty nothing changes

- The plain call has the same name, the same arguments and the same result type as before.
- The plain call is not slower.
- No new argument is needed and nothing more is to be installed.
- The error messages of the plain call stay the same.

To go from the plain call to the uncertain call, give each input as one measured number,
a value and a `std_dev`, in the order of the plain function.

## Worked example: the pressure ratio at Mach 2

The function is `isentropic_pressure_ratio` (gamma 1.4, Mach 2.0, Mach known to 0.02).
In each language the plain call is first and the uncertain call is next to it.

### Rust

| Plain call | Uncertain call |
|---|---|
| `isentropic_pressure_ratio(1.4_f64, 2.0)` | `isentropic_pressure_ratio_u(Measured::exact(1.4_f64), Measured::new(2.0, 0.02)?)` |

The program is `examples/uncertain_guide.rs`. It prints the plain result, the value and the
`std_dev` of the uncertain result, and a warning:

```rust
use std::io::Write;

use ricemath_fluid_compressible::uncertain::Measured;
use ricemath_fluid_compressible::{isentropic_pressure_ratio, isentropic_pressure_ratio_u};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout().lock();
    let plain = isentropic_pressure_ratio(1.4_f64, 2.0)?;
    let result = isentropic_pressure_ratio_u(Measured::exact(1.4_f64), Measured::new(2.0, 0.02)?)?;
    writeln!(out, "plain     = {plain:.6}")?;
    writeln!(out, "value     = {:.6}", result.value)?;
    writeln!(out, "std_dev   = {:.6}", result.std_dev)?;
    writeln!(
        out,
        "same bits = {}",
        result.value.to_bits() == plain.to_bits()
    )?;
    let near = isentropic_pressure_ratio_u(Measured::exact(1.4_f64), Measured::new(0.03, 0.02)?)?;
    match near.warning {
        Some(warning) => writeln!(out, "warning   = {warning}")?,
        None => writeln!(out, "warning   = none")?,
    }
    Ok(())
}
```

<!-- expected output of examples/uncertain_guide.rs -->
```text
plain     = 7.824449
value     = 7.824449
std_dev   = 0.243427
same bits = true
warning   = near_limit: mach
```

### Python

The uncertain number is any object with the attributes `nominal` and `std_dev`.
The inputs count as independent unless the number type of your own code tracks their links.

```python
import warnings
import pyrmathfluidcompressible as flow


class Measured:
    """A number with a standard deviation; it supports the few operators the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal = nominal
        self.std_dev = std_dev

    def __sub__(self, other):
        return Measured(self.nominal - other, self.std_dev)

    def __rmul__(self, scale):
        return Measured(scale * self.nominal, abs(scale) * self.std_dev)

    def __radd__(self, other):
        return Measured(other + self.nominal, self.std_dev)


plain = flow.isentropic_pressure_ratio(1.4, 2.0)
measured = flow.isentropic_pressure_ratio(1.4, Measured(2.0, 0.02))
print(f"plain   = {plain:.6f}")
print(f"nominal = {measured.nominal:.6f}")
print(f"std_dev = {measured.std_dev:.6f}")
print(measured.nominal == plain)
with warnings.catch_warnings(record=True) as caught:
    warnings.simplefilter("always")
    flow.isentropic_pressure_ratio(1.4, Measured(0.03, 0.02))
print(caught[0].category.__name__)
```

<!-- expected output of the Python example of numbers-with-an-uncertainty.md -->
```text
plain   = 7.824449
nominal = 7.824449
std_dev = 0.243427
True
NearLimitWarning
```

### JavaScript and TypeScript

The inputs count as independent. A plain number is exact.

```js
const plain = flow.f64.isentropicPressureRatio(1.4, 2);
const r = flow.f64.isentropicPressureRatio(1.4, { value: 2, stdDev: 0.02 });
// r.value is the same as plain; r.stdDev is the standard deviation; r.warnings holds a near_limit entry when it applies
```

### Go

```go
plain, err := fluidcompressible.IsentropicPressureRatio(1.4, 2.0)
gamma, _ := fluidcompressible.NewMeasured(1.4, 0.0)
mach, _ := fluidcompressible.NewMeasured(2.0, 0.02)
measured, err := fluidcompressible.IsentropicPressureRatioU(gamma, mach)
// measured.Value equals plain; measured.StdDev is the standard deviation; measured.Warning is nil or a warning
```

### Java

```java
double plain = FluidCompressible.isentropicPressureRatio(1.4, 2.0);
Uncertain measured = FluidCompressible.isentropicPressureRatio(
        new Measured(1.4, 0.0), new Measured(2.0, 0.02));
// measured.value() equals plain; measured.stdDev() is the standard deviation
```

### C#

```csharp
double plain = Compressible.IsentropicPressureRatio(1.4, 2.0);
Uncertain measured = Compressible.IsentropicPressureRatio(Measured.Exact(1.4), new Measured(2.0, 0.02));
// measured.Value equals plain; measured.StdDev is the standard deviation
```

### Perl

The inputs count as independent. A plain number is exact.

```perl
my $plain = isentropic_pressure_ratio( 1.4, 2 );
my $r = isentropic_pressure_ratio( 1.4, { value => 2, std_dev => 0.02 } );
# $r->{value} is the same as $plain; $r->{std_dev} is the standard deviation
```

### MATLAB and Octave

The inputs count as independent. A plain number is exact.

```matlab
plain = ricemath.fluidcompressible.isentropic_pressure_ratio(1.4, 2);
r = ricemath.fluidcompressible.isentropic_pressure_ratio(1.4, struct('value', 2, 'std_dev', 0.02));
% r.value is the same as plain; r.std_dev is the standard deviation
```

### Other languages

The Ada, Fortran, C, COBOL and Excel pages show the same call with the same words.
Ada and Fortran use the same name for the plain and the uncertain call. C and COBOL use a name with
the ending `_u`. Excel uses a name with the ending `_U` and takes the value and the `std_dev` from cells.
The Fourier transform libraries use the ending `_u` for arrays of samples.

## What a warning looks like

A warning is not a failure. You get the full result, and the warning names the input.

The warning `near_limit` means that the value plus or minus 2 standard deviations of an input
leaves the range of that input. A value that is outside the range is an error, as in the plain call.

| Language | How the warning shows |
|---|---|
| Rust | `result.warning` is `Some(warning)`; the text is `near_limit: mach` |
| Python | a `NearLimitWarning` from the `warnings` module |
| JavaScript | an entry in `r.warnings` and a `console.warn` line |
| Go | `measured.Warning` is not nil |
| Java | `measured.warnings()` lists a `near_limit` warning that names the input |
| C# | `measured.Warnings` lists `near_limit: mach`; `ToString()` shows it |
| Perl | a `near_limit` message from `carp` that names the input |
| MATLAB and Octave | a `near_limit` warning that names the input |

Near a corner, the formula changes within 2 standard deviations of the value. The call gives the
`near_limit` warning and the larger `std_dev` of the two sides, plus the size of the step across the corner.

## An output that is unavailable

At a jump, the formula changes and the value of an output steps by more than a small part of its
`std_dev`. That output is unavailable, with the reason. The other outputs of the same call are normal.
A function with one output, or with no output left, gives an error.
No call gives a wrong `std_dev`.

What to do: make the `std_dev` of the input smaller, or move the input away from the jump,
and call again.

## Correlated inputs

Two inputs may be linked, for example two values that come from one sensor. Use the form that takes
arrays of values and standard deviations and a correlation matrix (`_propagate`).
The variance of the result is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`.
`g` holds the slopes of the result, `u` the standard deviations and `r` the correlation matrix.
Without a matrix, `r` is the identity matrix: the inputs are independent.

## The method is first order

The `std_dev` of the result comes from the slope of the function at the nominal point.
It is exact for a straight line and close for a small `std_dev`. When the `std_dev` of an input is
large, the result is only a guide. A warning tells you when that is likely.

## Related

- [Function reference](../pages/functions.md): the uncertain form, the limits and corners of each function
- [Isentropic ratios](isentropic-ratios-and-mach-number.md)
- [Guide index](index.md)
