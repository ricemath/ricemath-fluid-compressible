# pyrmathfluidcompressible

Compressible gas flow for Python: isentropic Mach relations, normal and oblique shocks,
Prandtl-Meyer expansion, Fanno friction and Rayleigh heat addition, in f64 and f32.

The package calls the C library of the Rust crate `ricemath-fluid-compressible` through
ctypes. The platform wheel holds that library in `pyrmathfluidcompressible/_lib/`.

```sh
pip install pyrmathfluidcompressible
```

```python
import pyrmathfluidcompressible
```

Source and documentation: <https://github.com/ricemath/ricemath-fluid-compressible-rust>
(see `docs/python.md`). Licence: MIT OR Apache-2.0.
