Implement density sampling for the compressible fixture generator within the authorized file set.
Preserve default fixture bytes and require a separate destination for dense output.
Check dense row coverage, default compatibility, and the repository gate.
The generator owns all grids; there are no Python tests in tools/oracle. CodeGraph has no indexed symbols, so direct reads were necessary.
Use synchronized grid slices to multiply sampling by K without a Cartesian K-per-axis explosion; preserve the original slice and all validation routes.
The focused Rust regression test first failed on missing density helpers, then passed after implementation (0.11 seconds).
Added positive-integer validation and resolved-path protection, including symlink and ancestor destinations; next check full oracle generation and the gate.
Prepared an isolated oracle environment under target with the fixture header's Python version, to compare default bytes using identical dependency versions.
The CLI/grid regression covers density 1, 2, 3, and 10 plus invalid densities and protected output aliases; full generation remains to verify.
Started real default-density and density-10 generation with Python 3.14.4 and exactly the recorded mpmath/numpy/scipy/sympy versions.
Both outputs use separate target directories, leaving committed fixtures protected while the compatibility and row-count checks run.
Updated only the generator source hash in MANIFEST; fixture integrity and spec checks pass at the start of the full gate.
The real oracle runs continue; they will establish default byte equality and density-10 coverage before handoff.
