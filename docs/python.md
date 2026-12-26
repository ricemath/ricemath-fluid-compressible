# Python bindings

## Status

The package `pyrmathfluidcompressible` lives in [python/](../python/).
The wheel uses the compiled pyo3 module `pyrmathfluidcompressible._native_pyo3`.
maturin builds the platform wheels (`cp311-abi3-<platform>`, Python 3.11 and later) from
[python/pyproject.toml](../python/pyproject.toml). Each wheel holds the pyo3 module and the
ctypes layer, with its C library in `pyrmathfluidcompressible/_lib/`. `import
pyrmathfluidcompressible` takes the functions, `Regime` and the error classes from the pyo3
module. When the pyo3 module cannot be imported, the package uses the ctypes layer over the
C library. Both layers have the same names, signatures, error classes and result bits.
`pyrmathfluidcompressible._backend` is `"pyo3"` or `"ctypes"`. It exposes all 50 perfect-gas
compressible-flow functions in f64 and f32. Runtime code uses only the Python standard
library; the checks use pytest and ruff.

## Install

```sh
pip install pyrmathfluidcompressible
```

```python
import pyrmathfluidcompressible
```

You need Python 3.11 or later.
There are wheels for Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (x86_64).
The wheel has no runtime dependency.
On import, the package loads the C library from the first of these places that applies:

1. The file in `RICEMATH_FLUID_COMPRESSIBLE_LIB`.
2. `_lib/` next to `_native.py` (an installed wheel).
3. `target/release/` of a source checkout.

### Build from source

You need cargo and maturin. Start in the repository root.
These commands are for Linux:

```sh
cargo build --release --locked -p ricemath-fluid-compressible-capi
mkdir -p python/pyrmathfluidcompressible/_lib
cp target/release/libricemath_fluid_compressible_capi.so python/pyrmathfluidcompressible/_lib/
cd python
maturin build --release --locked --out ../wheelhouse
```

On macOS, copy `libricemath_fluid_compressible_capi.dylib` instead.
On Windows, copy `ricemath_fluid_compressible_capi.dll` instead.
Then install the wheel from `wheelhouse/` with `pip install`.

## Why ctypes

`ctypes` calls the existing C ABI from Python without a Python extension build
or an additional runtime dependency. The Rust core supplies the mathematics and
uses `libm` for transcendental operations. Python does no independent numerical
calculation. See [the C API](c-api.md) for ABI and error detail rules.

## Setup

From the repository root, build the C shared library, then expose the package:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-compressible-capi
PYTHONPATH=python python3 python/examples/example.py
```

Without an installed wheel, import loads the library from `target/release/` in this checkout:
`libricemath_fluid_compressible_capi.so` on Linux,
`libricemath_fluid_compressible_capi.dylib` on macOS, or
`ricemath_fluid_compressible_capi.dll` on Windows. To use a different build,
set `RICEMATH_FLUID_COMPRESSIBLE_LIB` to the shared library's full path before
importing the package; keep `PYTHONPATH` pointed at this checkout's `python/`:

```sh
export PYTHONPATH="$PWD/python"
export RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
python3 python/examples/example.py
```

An explicit library path replaces the default. The library is loaded once and
cached; changing the environment after import does not select another library.
The loaded core version is available as `pyrmathfluidcompressible.__version__`.

## API

Every public export in `__all__` appears in the tables below. Numerical functions
accept positional or keyword arguments in the order shown. Unsuffixed functions
call the f64 C entry point and return a Python `float`. `_f32` functions round
all floating inputs to f32, compute in f32, and return the f32 result widened
exactly to a Python `float`. C output and detail pointers are supplied internally.
Ratios, Mach numbers and `gamma` are dimensionless; angles are in radians.
The [README function index](../README.md#function-index) describes each result
and its domain. For `regime`, pass `Regime.SUBSONIC` (0) or
`Regime.SUPERSONIC` (1); for the oblique shock `branch`, pass 0 (weak) or 1
(strong). The caller selects the branch explicitly.

| Python function | C function | Arguments → result |
|---|---|---|
| `isentropic_temperature_ratio` | `rm_comp_isentropic_temperature_ratio` | `(gamma, mach) -> float` |
| `isentropic_temperature_ratio_f32` | `rm_comp_isentropic_temperature_ratio_f32` | `(gamma, mach) -> float` |
| `isentropic_pressure_ratio` | `rm_comp_isentropic_pressure_ratio` | `(gamma, mach) -> float` |
| `isentropic_pressure_ratio_f32` | `rm_comp_isentropic_pressure_ratio_f32` | `(gamma, mach) -> float` |
| `isentropic_density_ratio` | `rm_comp_isentropic_density_ratio` | `(gamma, mach) -> float` |
| `isentropic_density_ratio_f32` | `rm_comp_isentropic_density_ratio_f32` | `(gamma, mach) -> float` |
| `isentropic_area_ratio` | `rm_comp_isentropic_area_ratio` | `(gamma, mach) -> float` |
| `isentropic_area_ratio_f32` | `rm_comp_isentropic_area_ratio_f32` | `(gamma, mach) -> float` |
| `fanno_temperature_ratio` | `rm_comp_fanno_temperature_ratio` | `(gamma, mach) -> float` |
| `fanno_temperature_ratio_f32` | `rm_comp_fanno_temperature_ratio_f32` | `(gamma, mach) -> float` |
| `fanno_pressure_ratio` | `rm_comp_fanno_pressure_ratio` | `(gamma, mach) -> float` |
| `fanno_pressure_ratio_f32` | `rm_comp_fanno_pressure_ratio_f32` | `(gamma, mach) -> float` |
| `fanno_density_ratio` | `rm_comp_fanno_density_ratio` | `(gamma, mach) -> float` |
| `fanno_density_ratio_f32` | `rm_comp_fanno_density_ratio_f32` | `(gamma, mach) -> float` |
| `fanno_velocity_ratio` | `rm_comp_fanno_velocity_ratio` | `(gamma, mach) -> float` |
| `fanno_velocity_ratio_f32` | `rm_comp_fanno_velocity_ratio_f32` | `(gamma, mach) -> float` |
| `fanno_total_pressure_ratio` | `rm_comp_fanno_total_pressure_ratio` | `(gamma, mach) -> float` |
| `fanno_total_pressure_ratio_f32` | `rm_comp_fanno_total_pressure_ratio_f32` | `(gamma, mach) -> float` |
| `fanno_friction_parameter` | `rm_comp_fanno_friction_parameter` | `(gamma, mach) -> float` |
| `fanno_friction_parameter_f32` | `rm_comp_fanno_friction_parameter_f32` | `(gamma, mach) -> float` |
| `fanno_mach_from_friction_parameter` | `rm_comp_fanno_mach_from_friction_parameter` | `(gamma, value, regime) -> float` |
| `fanno_mach_from_friction_parameter_f32` | `rm_comp_fanno_mach_from_friction_parameter_f32` | `(gamma, value, regime) -> float` |
| `fanno_mach_from_total_pressure_ratio` | `rm_comp_fanno_mach_from_total_pressure_ratio` | `(gamma, ratio, regime) -> float` |
| `fanno_mach_from_total_pressure_ratio_f32` | `rm_comp_fanno_mach_from_total_pressure_ratio_f32` | `(gamma, ratio, regime) -> float` |
| `fanno_mach_from_temperature_ratio` | `rm_comp_fanno_mach_from_temperature_ratio` | `(gamma, ratio) -> float` |
| `fanno_mach_from_temperature_ratio_f32` | `rm_comp_fanno_mach_from_temperature_ratio_f32` | `(gamma, ratio) -> float` |
| `fanno_mach_from_pressure_ratio` | `rm_comp_fanno_mach_from_pressure_ratio` | `(gamma, ratio) -> float` |
| `fanno_mach_from_pressure_ratio_f32` | `rm_comp_fanno_mach_from_pressure_ratio_f32` | `(gamma, ratio) -> float` |
| `isentropic_mach_from_temperature_ratio` | `rm_comp_isentropic_mach_from_temperature_ratio` | `(gamma, ratio) -> float` |
| `isentropic_mach_from_temperature_ratio_f32` | `rm_comp_isentropic_mach_from_temperature_ratio_f32` | `(gamma, ratio) -> float` |
| `isentropic_mach_from_pressure_ratio` | `rm_comp_isentropic_mach_from_pressure_ratio` | `(gamma, ratio) -> float` |
| `isentropic_mach_from_pressure_ratio_f32` | `rm_comp_isentropic_mach_from_pressure_ratio_f32` | `(gamma, ratio) -> float` |
| `isentropic_mach_from_density_ratio` | `rm_comp_isentropic_mach_from_density_ratio` | `(gamma, ratio) -> float` |
| `isentropic_mach_from_density_ratio_f32` | `rm_comp_isentropic_mach_from_density_ratio_f32` | `(gamma, ratio) -> float` |
| `isentropic_mach_from_area_ratio` | `rm_comp_isentropic_mach_from_area_ratio` | `(gamma, ratio, regime) -> float` |
| `isentropic_mach_from_area_ratio_f32` | `rm_comp_isentropic_mach_from_area_ratio_f32` | `(gamma, ratio, regime) -> float` |
| `normal_shock_mach` | `rm_comp_normal_shock_mach` | `(gamma, mach) -> float` |
| `normal_shock_mach_f32` | `rm_comp_normal_shock_mach_f32` | `(gamma, mach) -> float` |
| `normal_shock_pressure_ratio` | `rm_comp_normal_shock_pressure_ratio` | `(gamma, mach) -> float` |
| `normal_shock_pressure_ratio_f32` | `rm_comp_normal_shock_pressure_ratio_f32` | `(gamma, mach) -> float` |
| `normal_shock_density_ratio` | `rm_comp_normal_shock_density_ratio` | `(gamma, mach) -> float` |
| `normal_shock_density_ratio_f32` | `rm_comp_normal_shock_density_ratio_f32` | `(gamma, mach) -> float` |
| `normal_shock_temperature_ratio` | `rm_comp_normal_shock_temperature_ratio` | `(gamma, mach) -> float` |
| `normal_shock_temperature_ratio_f32` | `rm_comp_normal_shock_temperature_ratio_f32` | `(gamma, mach) -> float` |
| `normal_shock_total_pressure_ratio` | `rm_comp_normal_shock_total_pressure_ratio` | `(gamma, mach) -> float` |
| `normal_shock_total_pressure_ratio_f32` | `rm_comp_normal_shock_total_pressure_ratio_f32` | `(gamma, mach) -> float` |
| `normal_shock_pitot_ratio` | `rm_comp_normal_shock_pitot_ratio` | `(gamma, mach) -> float` |
| `normal_shock_pitot_ratio_f32` | `rm_comp_normal_shock_pitot_ratio_f32` | `(gamma, mach) -> float` |
| `normal_shock_mach_from_pressure_ratio` | `rm_comp_normal_shock_mach_from_pressure_ratio` | `(gamma, ratio) -> float` |
| `normal_shock_mach_from_pressure_ratio_f32` | `rm_comp_normal_shock_mach_from_pressure_ratio_f32` | `(gamma, ratio) -> float` |
| `normal_shock_mach_from_density_ratio` | `rm_comp_normal_shock_mach_from_density_ratio` | `(gamma, ratio) -> float` |
| `normal_shock_mach_from_density_ratio_f32` | `rm_comp_normal_shock_mach_from_density_ratio_f32` | `(gamma, ratio) -> float` |
| `normal_shock_mach_from_temperature_ratio` | `rm_comp_normal_shock_mach_from_temperature_ratio` | `(gamma, ratio) -> float` |
| `normal_shock_mach_from_temperature_ratio_f32` | `rm_comp_normal_shock_mach_from_temperature_ratio_f32` | `(gamma, ratio) -> float` |
| `normal_shock_mach_from_downstream_mach` | `rm_comp_normal_shock_mach_from_downstream_mach` | `(gamma, mach2) -> float` |
| `normal_shock_mach_from_downstream_mach_f32` | `rm_comp_normal_shock_mach_from_downstream_mach_f32` | `(gamma, mach2) -> float` |
| `normal_shock_mach_from_total_pressure_ratio` | `rm_comp_normal_shock_mach_from_total_pressure_ratio` | `(gamma, ratio) -> float` |
| `normal_shock_mach_from_total_pressure_ratio_f32` | `rm_comp_normal_shock_mach_from_total_pressure_ratio_f32` | `(gamma, ratio) -> float` |
| `oblique_shock_deflection` | `rm_comp_oblique_shock_deflection` | `(gamma, mach, beta) -> float` |
| `oblique_shock_deflection_f32` | `rm_comp_oblique_shock_deflection_f32` | `(gamma, mach, beta) -> float` |
| `oblique_shock_downstream_mach` | `rm_comp_oblique_shock_downstream_mach` | `(gamma, mach, beta) -> float` |
| `oblique_shock_downstream_mach_f32` | `rm_comp_oblique_shock_downstream_mach_f32` | `(gamma, mach, beta) -> float` |
| `oblique_shock_max_deflection` | `rm_comp_oblique_shock_max_deflection` | `(gamma, mach) -> float` |
| `oblique_shock_max_deflection_f32` | `rm_comp_oblique_shock_max_deflection_f32` | `(gamma, mach) -> float` |
| `oblique_shock_max_deflection_wave_angle` | `rm_comp_oblique_shock_max_deflection_wave_angle` | `(gamma, mach) -> float` |
| `oblique_shock_max_deflection_wave_angle_f32` | `rm_comp_oblique_shock_max_deflection_wave_angle_f32` | `(gamma, mach) -> float` |
| `oblique_shock_sonic_wave_angle` | `rm_comp_oblique_shock_sonic_wave_angle` | `(gamma, mach) -> float` |
| `oblique_shock_sonic_wave_angle_f32` | `rm_comp_oblique_shock_sonic_wave_angle_f32` | `(gamma, mach) -> float` |
| `oblique_shock_sonic_deflection` | `rm_comp_oblique_shock_sonic_deflection` | `(gamma, mach) -> float` |
| `oblique_shock_sonic_deflection_f32` | `rm_comp_oblique_shock_sonic_deflection_f32` | `(gamma, mach) -> float` |
| `oblique_shock_wave_angle` | `rm_comp_oblique_shock_wave_angle` | `(gamma, mach, theta, branch) -> float` |
| `oblique_shock_wave_angle_f32` | `rm_comp_oblique_shock_wave_angle_f32` | `(gamma, mach, theta, branch) -> float` |
| `prandtl_meyer_angle` | `rm_comp_prandtl_meyer_angle` | `(gamma, mach) -> float` |
| `prandtl_meyer_angle_f32` | `rm_comp_prandtl_meyer_angle_f32` | `(gamma, mach) -> float` |
| `prandtl_meyer_max_angle` | `rm_comp_prandtl_meyer_max_angle` | `(gamma) -> float` |
| `prandtl_meyer_max_angle_f32` | `rm_comp_prandtl_meyer_max_angle_f32` | `(gamma) -> float` |
| `prandtl_meyer_mach` | `rm_comp_prandtl_meyer_mach` | `(gamma, nu) -> float` |
| `prandtl_meyer_mach_f32` | `rm_comp_prandtl_meyer_mach_f32` | `(gamma, nu) -> float` |
| `expansion_fan_mach` | `rm_comp_expansion_fan_mach` | `(gamma, mach, turn) -> float` |
| `expansion_fan_mach_f32` | `rm_comp_expansion_fan_mach_f32` | `(gamma, mach, turn) -> float` |
| `mach_angle` | `rm_comp_mach_angle` | `(mach) -> float` |
| `mach_angle_f32` | `rm_comp_mach_angle_f32` | `(mach) -> float` |
| `rayleigh_pressure_ratio` | `rm_comp_rayleigh_pressure_ratio` | `(gamma, mach) -> float` |
| `rayleigh_pressure_ratio_f32` | `rm_comp_rayleigh_pressure_ratio_f32` | `(gamma, mach) -> float` |
| `rayleigh_temperature_ratio` | `rm_comp_rayleigh_temperature_ratio` | `(gamma, mach) -> float` |
| `rayleigh_temperature_ratio_f32` | `rm_comp_rayleigh_temperature_ratio_f32` | `(gamma, mach) -> float` |
| `rayleigh_density_ratio` | `rm_comp_rayleigh_density_ratio` | `(gamma, mach) -> float` |
| `rayleigh_density_ratio_f32` | `rm_comp_rayleigh_density_ratio_f32` | `(gamma, mach) -> float` |
| `rayleigh_velocity_ratio` | `rm_comp_rayleigh_velocity_ratio` | `(gamma, mach) -> float` |
| `rayleigh_velocity_ratio_f32` | `rm_comp_rayleigh_velocity_ratio_f32` | `(gamma, mach) -> float` |
| `rayleigh_total_temperature_ratio` | `rm_comp_rayleigh_total_temperature_ratio` | `(gamma, mach) -> float` |
| `rayleigh_total_temperature_ratio_f32` | `rm_comp_rayleigh_total_temperature_ratio_f32` | `(gamma, mach) -> float` |
| `rayleigh_total_pressure_ratio` | `rm_comp_rayleigh_total_pressure_ratio` | `(gamma, mach) -> float` |
| `rayleigh_total_pressure_ratio_f32` | `rm_comp_rayleigh_total_pressure_ratio_f32` | `(gamma, mach) -> float` |
| `rayleigh_mach_from_total_temperature_ratio` | `rm_comp_rayleigh_mach_from_total_temperature_ratio` | `(gamma, ratio, regime) -> float` |
| `rayleigh_mach_from_total_temperature_ratio_f32` | `rm_comp_rayleigh_mach_from_total_temperature_ratio_f32` | `(gamma, ratio, regime) -> float` |
| `rayleigh_mach_from_total_pressure_ratio` | `rm_comp_rayleigh_mach_from_total_pressure_ratio` | `(gamma, ratio, regime) -> float` |
| `rayleigh_mach_from_total_pressure_ratio_f32` | `rm_comp_rayleigh_mach_from_total_pressure_ratio_f32` | `(gamma, ratio, regime) -> float` |
| `rayleigh_mach_from_pressure_ratio` | `rm_comp_rayleigh_mach_from_pressure_ratio` | `(gamma, ratio) -> float` |
| `rayleigh_mach_from_pressure_ratio_f32` | `rm_comp_rayleigh_mach_from_pressure_ratio_f32` | `(gamma, ratio) -> float` |

All computing functions raise a `FluidCompressibleError` subclass when C returns
a nonzero status. Argument binding errors raise Python `TypeError`.

| Python export | C counterpart | Type or meaning |
|---|---|---|
| `Regime` | `RM_COMP_SUBSONIC`, `RM_COMP_SUPERSONIC` | `IntEnum`: `SUBSONIC = 0`, `SUPERSONIC = 1` |
| `FluidCompressibleError` | nonzero compute status and `rm_comp_error_detail` | Base exception for computing errors |
| `InvalidInputError` | `RM_COMP_INVALID_INPUT` (1) | Also a `ValueError`; input outside its domain |
| `NoValueError` | `RM_COMP_NO_VALUE` (2) | Also an `ArithmeticError`; no finite answer |
| `NoConvergenceError` | `RM_COMP_NO_CONVERGENCE` (3) | Also an `ArithmeticError`; solver limit reached |
| `NullPointerError` | `RM_COMP_NULL_POINTER` (4) | Output pointer is null |
| `CorePanicError` | `RM_COMP_PANIC` (5) | An unwinding core panic was caught |
| `UnknownCoreError` | `RM_COMP_UNKNOWN_ERROR` (6), other error kinds | Unrecognized core error |
| `BadStdDevError` | `RM_COMP_BAD_STD_DEV` (7) | A standard deviation is negative, infinite or NaN; `name` is `std_dev` |
| `BadCorrelationError` | `RM_COMP_BAD_CORRELATION` (8) | The correlation matrix is not valid |
| `UnavailableError` | `RM_COMP_UNAVAILABLE` (9) | The only output has no correct standard deviation |
| `NearLimitWarning` | note `near_limit` of a propagate call | `UserWarning`; the interval of two deviations leaves the valid range |
| `LibraryNotFoundError` | no C call | `OSError`; shared library file is missing |

## Error fields

Every `FluidCompressibleError` copies the detail fields into Python values before
raising. A later call cannot overwrite these attributes:

| Attribute | Python type | Meaning |
|---|---|---|
| `status` | `int` | Complete encoded C error code |
| `kind` | `int` | Low byte of the status |
| `kind_name` | `str` | C error kind name, such as `invalid_input` |
| `position` | `int` or `None` | Zero-based C argument position, or no applicable argument |
| `name` | `str` | Core field name, or an empty string when absent |
| `reason` | `str` | Reason from the C detail struct |
| `expected`, `found`, `index` | `int` or `None` | Optional integer details, according to the C set flags |
| `expected_value`, `found_value` | `float` or `None` | Optional numerical details, according to the C set flags |

The status is `kind + 256 * (position + 1)` when an argument applies, and just
`kind` otherwise. For example, invalid `gamma` at position 0 returns status 257.
Nonfinite inputs are rejected, `gamma` must exceed 1, and each function has its
own domain. Valid inputs without an attainable finite result raise `NoValueError`.

## Threads

The C library has no stored error state. Each Python call creates a separate
output value and detail struct. `ctypes.CDLL` releases the interpreter lock during
native calls, so calls can run concurrently without sharing output or error
storage. Exception attributes belong to the call that raised them.

[test_threads.py](../python/tests/test_threads.py) uses eight workers to run every
Rust result row four times. It compares each returned bit pattern, or exception
class, status and name, with a serial run, with a total time limit of 20 seconds.

## pyo3 module

`pyrmathfluidcompressible._native_pyo3` (built from `python/pyo3`) has every public
function of the ctypes layer, in f64 and f32 forms, with the same parameter names, plus
`Regime` and the error classes. Each call releases the interpreter lock (`Python::detach`,
the pyo3 0.30 name of `allow_threads`) around the core math. An error raises the class,
status and message that the ctypes layer raises for the same inputs. The ctypes layer has
no slice function today, so no function takes a buffer input. The stubs are in
`_native_pyo3.pyi`; [test_bdd_pyo3_parity.py](../python/tests/test_bdd_pyo3_parity.py)
checks names, signatures, bit-equal results, errors, the lock release and the stubs.

## Equal bits

The Python binding delegates to the same Rust core as C. Fixture replay compares
all generated f64 and f32 rows with native Rust results: result bits, status
codes and invalid-input names. For f32 rows both sides widen the f32 value to
f64 before comparing its bits; no numerical tolerance is introduced.
Coverage includes success and error rows, inverse branches and limiting inputs.

Run the checks from the repository root after building the C library:

```sh
mkdir -p target/python
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-compressible-wasm --example fixture_results > target/python/fixture_results.tsv
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
PYTHONPATH=python RICEMATH_FLUID_COMPRESSIBLE_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q python/tests
```

The result table comes from Rust and the existing fixture generators; it is not
handwritten. The project gate is `nice -n 10 tools/gate.sh`; run the Python checks
above separately because the current gate does not include a Python test step.

## Example

[python/examples/example.py](../python/examples/example.py) imports only the
package and `sys`. It prints the same lines as
[capi/examples/example.c](../capi/examples/example.c): f64 with `.17g`, f32 with
`.9g`, both regimes, both shock branches, and an invalid-input detail.
Run it with `PYTHONPATH=python python3 python/examples/example.py`.
[test_example.py](../python/tests/test_example.py) runs it in a subprocess and
compares its output with the block below and with the C document's example block.
It also checks the document sections and every name of `__all__` in the API tables.

<!-- expected output of python/examples/example.py -->
```text
7.8244490668672642
1.68749988
0.57735026918962573
0.72087386148474519
0.37224448620275014
2
0.71465087852608333
1.4426572346584614
0.46041368208269473
257 invalid_input 0 gamma: must be finite and greater than 1
```

## Numbers with an uncertainty (optional)

A worked example in each language is in the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md).

This section is optional. Plain calls do not change: a plain number gives the same type and the same result bits as before, and the package does not import any uncertainty package.

All 50 functions (and their `_f32` forms) accept an uncertain number in place of a plain number, under the same function name. An uncertain number is any object that has the attributes `nominal` and `std_dev`. The package adds no dependency. The result of a call with an uncertain input is built from the same type as the input, so the caller's own arithmetic tracks the correlation between calls. An object with a `covariance(other)` method gives correlation between the inputs of one call.

Plain call and uncertain call side by side:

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
    flow.isentropic_temperature_ratio(1.4, Measured(0.01, 0.02))
print(caught[0].category.__name__)
```

<!-- expected output of the uncertainty example -->
```text
plain   = 7.824449
nominal = 7.824449
std_dev = 0.243427
True
NearLimitWarning
```

The nominal of the uncertain result has the same bits as the plain result. When the interval of two deviations around an input leaves its valid range, or the point is near a corner, the call returns the result and issues `NearLimitWarning` with the input name. A point where the C function gives an error raises the error class of the binding, with the input or output name. A bad `std_dev` raises an error that names `std_dev`. A list or array with an uncertain element raises `TypeError`: pass scalars.

Use one uncertain input in two calls and subtract the results: the deviation follows the combined derivative, not that of independent values, when the number type of the caller tracks its sources.
