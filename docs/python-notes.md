# pyrmathfluidcompressible: notes for Python users

## Number types

A floating argument accepts `float` and `int`.
It also accepts other objects that Python converts to `float`, for example `fractions.Fraction`.
A function without a suffix calculates in f64 and returns a `float`.
An `int` that is too large for a `float` raises an error.

```python
from fractions import Fraction

import pyrmathfluidcompressible as flow

expected = flow.isentropic_temperature_ratio(1.4, 2.0)
assert flow.isentropic_temperature_ratio(1.4, 2) == expected
assert flow.isentropic_temperature_ratio(1.4, Fraction(2)) == expected
```

## The f32 forms

Each function has a second form with the suffix `_f32`, for example `mach_angle_f32`.
It rounds all floating inputs to f32 and calculates in f32.
It returns a Python `float` that has exactly the f32 value.

## Sequences and arrays

Each call takes single numbers and returns one `float`.
The functions have no list, tuple or buffer arguments.
Use a loop or a comprehension for many values.

## NaN and infinity

Inputs must be finite.
NaN and infinity raise `InvalidInputError`.
In an `_f32` form, a number that is too large for f32 also raises it.

```python
import math

import pyrmathfluidcompressible as flow

for value in (math.nan, math.inf):
    try:
        flow.normal_shock_mach(1.4, value)
    except flow.InvalidInputError as error:
        print(error.name, error.reason)
```

## Errors

A Rust function returns an `Error` value, but a Python function raises an exception.
All calculation errors are subclasses of `FluidCompressibleError`.
The kind of a C status code is `status & 255`.

| Python class | Also a subclass of | Rust `Error` variant | C status kind |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | `InvalidInput` | 1 |
| `NoValueError` | `ArithmeticError` | `NoValue` | 2 |
| `NoConvergenceError` | `ArithmeticError` | `NoConvergence` | 3 |
| `NullPointerError` | none | none | 4 |
| `CorePanicError` | none | none (a caught panic) | 5 |
| `UnknownCoreError` | none | a variant that the package does not know | other |

An exception has the attributes `status`, `kind`, `kind_name`, `name` and `reason`.
The attribute `position` is the zero-based position of the bad argument, or `None`.

```python
import pyrmathfluidcompressible as flow

try:
    flow.normal_shock_mach(0.5, 2.0)
except ValueError as error:
    assert (error.name, error.position, error.status) == ("gamma", 0, 257)
```

## Wrong argument types

With the pyo3 module, a wrong argument type or argument count raises `TypeError`.
The `ctypes` layer raises `ctypes.ArgumentError` for a wrong type.
`ctypes.ArgumentError` is not a subclass of `TypeError`.

## Keyword arguments and defaults

You can give each argument by position or by name.
No argument has a default.

## Regime and branch codes

A `regime` argument accepts `Regime.SUBSONIC` (0) or `Regime.SUPERSONIC` (1).
The oblique shock `branch` argument accepts 0 (weak) or 1 (strong).
The values 2 and -1 raise `InvalidInputError`.
Give only 0 or 1, because the two layers treat very large integers differently.

## Threads and the GIL

The pyo3 module releases the GIL while it calculates.
The `ctypes` layer also releases the GIL during each library call.
You can call the functions from many threads.

## The layer in use

The package uses the pyo3 module when Python can import it.
If not, it uses the `ctypes` layer over the C library.
Both layers have the same function names, signatures, error classes and result bits.
The attribute `_backend` shows the layer.

```python
import pyrmathfluidcompressible as flow

assert flow._backend in ("pyo3", "ctypes")
print(flow._backend, flow.__version__)
```

## Differences from the Rust API

- The function names are the same. Python has no module paths such as `isentropic::`.
- Rust selects f32 or f64 with a generic type. Python uses the `_f32` suffix.
- Rust returns a `Result`. Python returns a `float` or raises an exception.
- Rust has the `ShockBranch` type. Python takes the integer 0 or 1 for `branch`.

## Units

Ratios, Mach numbers and `gamma` have no unit.
Angles are in radians.
The value of `gamma` must be greater than 1.

## Source package and free-threaded Python

The source package holds the Rust sources and no built library; `pip` builds the pyo3 module, which also exports the C functions, and the ctypes layer loads them from that file when it finds no other C library.
The wheels for free-threaded Python 3.14t are built with the feature `free-threaded` instead of the default feature `abi3`, because PyO3 supports the free-threaded build only from 3.14 and it cannot use abi3.
The workflow `wheels.yml` stores both with names that start with `extra-`, so the job `publish` does not take them.
