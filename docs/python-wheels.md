# pyrmathfluidcompressible wheels

## Platforms

The workflow [wheels.yml](../.github/workflows/wheels.yml) builds these wheels:

| Operating system | CPU | Wheel platform tag | Python and ABI tag | Build runner |
|---|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux2014_x86_64` | `cp311-abi3` | `ubuntu-24.04` |
| Linux (glibc) | aarch64 | `manylinux2014_aarch64` | `cp311-abi3` | `ubuntu-24.04-arm` |
| Linux (glibc) | i686 | `manylinux2014_i686` | `cp311-abi3` | `ubuntu-24.04` |
| Linux (musl) | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` | `ubuntu-24.04` |
| Linux (musl) | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` | `ubuntu-24.04-arm` |
| macOS | x86_64 | `macosx_*_x86_64` | `cp311-abi3` | `macos-15-intel` |
| macOS | arm64 | `macosx_*_arm64` | `cp311-abi3` | `macos-15` |
| Windows | x86_64 | `win_amd64` | `cp311-abi3` | `windows-2025` |
| Windows | arm64 | `win_arm64` | `cp311-abi3` | `windows-11-arm` |

The `*` stands for a version number in the file name.
The Linux wheels are built inside the manylinux2014 and musllinux_1_2 images.
The manylinux2014 images set the minimum glibc version.
The workflow sets macOS deployment targets to 10.12 for x86_64 and 11.0 for arm64.

## Contents

A wheel holds these parts:

- The compiled pyo3 module `pyrmathfluidcompressible._native_pyo3`.
- The C library of the Rust crate, in `pyrmathfluidcompressible/_lib/`.
- The `ctypes` layer, which is Python code that calls the C library.
- The marker file `py.typed`.
- The type stubs `__init__.pyi` and `_native_pyo3.pyi`.

## Runtime dependencies

A wheel has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow builds no source distribution.
To build the package yourself, see [the install guide](python-install.md#build-from-source).

## How the wheels are made

The workflow starts for a tag that begins with `py-v`.
A person can also start it by hand.
Each job does these steps:

1. It builds the C library.
2. It builds the wheel with maturin.
3. It installs the wheel in a new virtual environment.
4. It runs the replay test of the Rust results.
5. It stores the wheel as a workflow artifact.

On a `py-v*` tag, the `publish` job uploads the wheels to PyPI.
It uses trusted publishing with the `pypi` environment.
A manual run builds and tests the wheels without publishing.
