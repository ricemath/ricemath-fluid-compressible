I will compare the retained scope findings with the current checkout and repository rules.
I will preserve the local platform workflow templates and required wheel publication behavior.
I will make only the compatibility changes needed by the authorized task and run focused checks.
I will run the declared project gate and record its result before handing back the work.
The current files already have the minimal test compatibility updates; I restored PROVENANCE.md to the pre-task version and corrected stale wheel documentation about deployment targets and publishing.
All 130 workflow regression checks and the focused oracle-density Rust test passed; byte comparison confirms the original publish job is preserved and provenance is restored. The full gate is running.
All 15 Python documentation tests passed, including the nine-row wheel matrix comparison. The full gate passed lint and continues through existing Rust tests; no further source change is needed so far.
The documentation tests pass and the gate has completed the core Rust and C API unit tests. I am waiting for the remaining integration and language checks; there are no new failures.
The gate passed C release workflow checks and reached the SIMD build and test stage. The authorized compatibility files remain intact, and no workflow change was needed in this attempt.
The SIMD suite and forced scalar batch replay passed. The gate continues to build the remaining configurations; all completed checks are green.
The gate continues through no_std checks after passing SIMD and scalar tests. No failure or additional edit is required at this stage.
The no_std, Fortran, C smoke, and wasm checks passed, including 13,262 equal-bit wasm replay rows. The gate is now building and checking the installed Python wheel.
All 10 installed-wheel tests passed, including the updated workflow assertion and bit-equal replay. The pyo3 build and clippy checks also passed; the gate continues to the remaining bindings.
All 31 pyo3 tests passed. Go build, formatting, staticcheck, and lint passed; the gate is running the race detector and benchmark checks.
Go race tests, cross builds, and standalone-module tests passed. Ada gate contract tests and the warnings-as-errors library build passed; the remaining language checks continue.
The gate reached MATLAB/Octave after Ada and Perl checks. Generated-file comparisons and MATLAB lint passed, and initial Octave test files passed; no changes were needed.
MATLAB/Octave and all 48 Excel wrapper tests passed. The XLL Windows cross-build passed, and its static analysis and runtime checks are the remaining gate stages.
Final: nice -n 10 tools/gate.sh exited 0 and ended with GATE GREEN. All 130 workflow checks, 15 documentation tests, the oracle-density test, and installed-wheel tests passed. Provenance matches the pre-task base, and the original publish job remains byte-identical.
