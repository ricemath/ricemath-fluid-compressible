# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| sympy | 1.14.0 | BSD-3-Clause | documentation | route S of the oblique wave angle (`Poly.nroots` of the cubic in `sin^2(beta)`); source not read |
| numpy | 2.3.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| scipy (`scipy.optimize.brentq`) | 1.16.3 | BSD-3-Clause | documentation | route X values of the inverse functions; source not read |
| NACA Report 1135 | as published | public domain | text | read on 2026-12-27 from the working copy docs/sources/naca-report-1135.pdf (address https://ntrs.nasa.gov/api/citations/19930091059/downloads/19930091059.pdf, SHA-256 1971643025181d1216b0b0a359d2a5a3adf5d254d3e158e19ba880b368b86e53); only equation numbers and page numbers were taken, into docs/bibliography/functions.toml; no formula, constant or table was copied; the PDF is not committed |
<!-- parts -->

## Citations in the specifications

The files in `spec/` cite these sources. The "Read" column says what was read. `none` means that no text of the source was read.

| Source | Used for | Read | Locator |
|---|---|---|---|
| The relations of one-dimensional flow of a perfect gas (energy, mass and momentum equations, the isentropic relations), as textbooks give them | the formulas of every function | none | missing |
| NACA Report 1135 (public domain) | named as the source of the relations; no table or text was used | none | missing |
| numpy 2.3.5 | reference values of the textbook forms in float64 | none | reference values only; source not read |
| scipy 1.16.3, `scipy.optimize.brentq` | reference values of the inverse functions | none | reference values only; source not read |

## How the code was written

The Rust code is written new from the mathematical relations (the energy, mass and momentum equations of a
perfect gas, the isentropic relations, the theta-beta-M relation, the Prandtl-Meyer integral, the Fanno and
Rayleigh relations). No upstream code is ported. The stable forms of the stub docs (for example the series
of the Prandtl-Meyer function near Mach 1 and the rationalized `cos^2(beta)` of the maximum deflection) were
derived in the seed session from these relations and checked against the oracle.

The Python package `fluids` (MIT, named by the plan as a source): no `fluids` code was read or copied for
this repository, and `fluids` was not installed where the fixtures were made. There is no independent
gas-dynamics package among the validation routes of the seed. A later row may add a comparison with the
tables of NACA Report 1135 when a session reads them; that row adds the report as read in the table above
first.

Pipeline formulas and compression (task COMPRESSIBLE-PIPELINE-FORMULAS-AND-COMPRESSION-RS): the equations and
check values came through the work packet of the task, which quotes the documentation page of `fluids`
(<https://fluids.readthedocs.io/fluids.compressible.html>, MIT, read on 2026-12-24 by the author of the task
text). This repository read no `fluids` code. The primary sources of that page (Menon; Crane TP 410; GPSA;
Coelho and Pinho 2007) were not read. The efficiency relation `eta_s(eta_p)` was derived for the task text.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code (among them the GPL package `pygasflow`). Their existence may be named; their text and code
may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of `fluids` while writing this repository. Nothing was downloaded.
| https://ntrs.nasa.gov/api/citations/19930091059/downloads/19930091059.pdf | 2026-12-26 | 1971643025181d1216b0b0a359d2a5a3adf5d254d3e158e19ba880b368b86e53 | not kept: docs/sources/naca-report-1135.pdf |
