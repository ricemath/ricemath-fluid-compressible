# Milestone COMPRESSIBLE-MS-RELEASE-f431b7c1: Release: the next version

- COMPRESSIBLE-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/fluid-compressible: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 9e9f2cce3a40311f1f28ea501c1f37cf59951357
- COMPRESSIBLE-PYTHON-PYO3-PYRMATHFLUIDCOMPRESSIBLE | Python pyrmathfluidcompressible by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - COMPRESSIBLE-PYTHON-PYO3-PYRMATHFLUIDCOMPRESSIBLE-1 | pyo3 package for pyrmathfluidcompressible: Cargo package, module skeleton and exception classes | 13b103e3d0c758d1708777190628d1d7cbd4842b
  - COMPRESSIBLE-PYTHON-PYO3-PYRMATHFLUIDCOMPRESSIBLE-2 | pyo3 functions for pyrmathfluidcompressible: every public ctypes function with the same signature, buffer inputs and released GIL | 4bbd3e3149e2fd1be4945b339b101d9ad8dfd215
  - COMPRESSIBLE-PYTHON-PYO3-PYRMATHFLUIDCOMPRESSIBLE-3 | pyo3 replay, wheel switch to maturin, CI workflow and docs for pyrmathfluidcompressible | 6432888580f45a02c2a8656999efe3cf3c016981
  - COMPRESSIBLE-PYTHON-WHEEL-PYRMATHFLUIDCOMPRESSIBLE | Python wheel pyrmathfluidcompressible: the Rust C library inside a platform wheel, import package pyrmathfluidcompressible, gate step, wheel workflow | 9eeefb5330eca111b1f0c4caa8a36277339dbcd4
