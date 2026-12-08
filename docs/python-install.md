# Install pyrmathfluidcompressible

## Install a wheel

```sh
pip install pyrmathfluidcompressible
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheels have the `cp311-abi3` tag.
One wheel serves CPython 3.11 and later CPython 3 versions on its platform.
The [wheel notes](python-wheels.md) list the platforms.

## Use a virtual environment

On Linux and macOS, run these commands:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install pyrmathfluidcompressible
```

On Windows, run these commands in PowerShell:

```powershell
python -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathfluidcompressible
```

## Check the installation

Run this code:

```python
import pyrmathfluidcompressible as flow

print(f"M2 = {flow.normal_shock_mach(1.4, 2.0):.6f}")
```

The output is:

```text
M2 = 0.577350
```

## Build from source

Use this procedure when no wheel matches your platform.
No source distribution is built, so you build from a copy of the repository.
The repository is <https://github.com/ricemath/ricemath-fluid-compressible>.

You need these tools:

- Python 3.11 or later.
- The `stable` Rust toolchain that `rust-toolchain.toml` names. The minimum Rust version is 1.85.
- maturin, version 1.9 or later and below 2.

Start in the repository root.
These commands are for Linux, in a virtual environment:

```sh
pip install "maturin>=1.9,<2"
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
cargo build --offline --locked --release -p ricemath-fluid-compressible-capi
mkdir -p python/pyrmathfluidcompressible/_lib
cp target/release/libricemath_fluid_compressible_capi.so python/pyrmathfluidcompressible/_lib/
cd python
python3 -m maturin build --offline --release --locked --out ../target/wheels
pip install ../target/wheels/pyrmathfluidcompressible-*.whl
```

On macOS, copy `libricemath_fluid_compressible_capi.dylib` instead.
On Windows, copy `ricemath_fluid_compressible_capi.dll` instead.
On Windows, use `python` in place of `python3`.
On Windows, give `pip install` the full name of the wheel file.

## Use your own C library

The environment variable `RICEMATH_FLUID_COMPRESSIBLE_LIB` gives the full path of a C library.
Set it before you import the package.
Start in the repository root:

```sh
export RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
```

The package looks for the library in this order:

1. The file in `RICEMATH_FLUID_COMPRESSIBLE_LIB`.
2. The `_lib/` folder of the installed package.
3. The `target/release/` folder of a source checkout.

When the variable is set, the package tries only that file.
A wheel calculates with its compiled pyo3 module.
Thus the variable does not change the calculation functions of a wheel.
See [the layer in use](python-notes.md#the-layer-in-use).

## The error for a missing library

Without the pyo3 module and without a library, the import raises `LibraryNotFoundError`.
This class is a subclass of `OSError`.
The message has this form:

```text
library not found: RICEMATH_FLUID_COMPRESSIBLE_LIB=None, bundled <path> and default <path>
```

## Uninstall

```sh
pip uninstall pyrmathfluidcompressible
```
