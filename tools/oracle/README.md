# tools/oracle

Python tools that make the fixtures. They need mpmath, sympy, numpy and scipy (system Python is enough; no
virtual environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (the closed form of each relation in mpmath at 70 digits, and an mpmath bracketing solver for the inverse functions), route S (an independent mpmath calculation of each relation: conservation equations, `mpmath.quad` of the defining integrals, the cubic of the oblique wave angle with sympy, Newton steps for the inverse functions) and route X (numpy float64 of the textbook forms, `scipy.optimize.brentq` for the inverse functions). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs. It sets the tolerance factor `k` of each forward fixture row. It is not code under test. |
| `gen_fixtures.py` | The grids, the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror and the oracle differ on where a function has a value, or when a row cannot be computed. |

Run from the repository root (about 1.5 minutes):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.

Use `--density K` (a positive integer, default 1) to sample each grid K times as densely using paired slices that retain the original inputs and run the same oracle checks.
For K greater than 1, `--out DIR` is required and must be separate from `tests/fixtures/`; for example, `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out target/dense-fixtures` writes fixtures with a density header and the same tolerance rules.
