# Release notes

This file lists what is new for a user of `ricemath-fluid-compressible`. The newest release is first.
The plain-word description of each function is in [docs/pages/functions.md](docs/pages/functions.md).

## Unreleased

<!-- parts -->
- New pages for Kotlin, PHP, Swift and Visual Basic say that each package is in preparation and name the page to use now. The Languages line links to them.
- C library: the shared library records its short name (SONAME `lib<name>.so` on Linux, install name `@rpath/lib<name>.dylib` on macOS), so a program linked with it no longer looks for a build folder. The release workflow checks the name and runs the library from a folder with no build folder.
- Release wheels: every `maturin build` step of `.github/workflows/wheels.yml` (Linux image, macOS, Windows and free-threaded) first runs `tools/python/stage_licences.sh`, which copies `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into `python/` and stops when one is missing. After the build, each job runs `tools/python/check_wheel_licences.py` on its wheels, which fails unless every wheel holds those files under `*.dist-info/licenses/`, equal to the root files. The gate does the same around its own wheel build. `tests/wheel_licences.rs` fails when a build step has no stage call or no check call.
- Licences: `NOTICE` ends with the licence texts of the crates that the wheel, the npm package and the C archive contain. `tools/third_party_notices.py --write` builds that section and the gate runs `--check`. `libm` is listed as MIT only. The wheel, npm and C packages carry the same `NOTICE`, checked by `tools/check_notice_copies.py`. The copies of `LICENSE-MIT` and `LICENSE-APACHE` in `python/` are no longer tracked in git; the build copies them.
- Python: every public name of `pyrmathfluidcompressible` now has a complete type (`pyright --verifytypes` reports 100 percent, and the gate runs it). The result types `ConeFlow`, `RegularReflection`, `VibrationalShock`, `IsothermalFlow` and `AdiabaticFlow` are `NamedTuple` classes with typed fields; the function names carry a declared callable type. No behaviour and no name changes.
- The gate's Ada step now checks the measured-overload programs against `tests/data/uncertain_reference.tsv` and fails unless each prints `0 failures`.
- `tests/ada_measured.rs` builds `ada/examples/examples.gpr` when `gprbuild` is present, serialized so parallel tests do not race.
- Release CI: the native and musl jobs now name every test file of `capi/tests/` that they can run (the emulated jobs test only the root crate, as before). The native and musl jobs build the C library before they test it. `uncertain_release` runs on Linux and macOS only (it calls `cc`, which the Windows runner lacks). `tests/capi_test_jobs.rs` fails when a test file is in neither a job nor an `# exception:` line of `.github/workflows/release-ci.yml`. The run here was offline: the workflow itself has not been started.
- Tests: the test of the exported C symbols (`capi/tests/uncertain_calls.rs`) reads `nm` through one helper (`capi/tests/nm_symbols/mod.rs`) that takes the defined global names in the Linux form and the macOS form (one leading `_` removed on Apple targets) and also reads the listing after an error exit. The static library is looked up under the build target triple when one is set (as on the musl runs). A missing symbol and an empty listing still fail; the helper is proved on fixed texts. No result changes.
- Ada: the gate no longer shows a SKIPPED line when the Ada test project is broken. With gprbuild installed, it checks only that AUnit is found (`gprls -P aunit`; exit 1 and a message that names AUnit otherwise), then builds and runs the tests with the compiler's messages visible. Check: a syntax error put in one test file stopped the step with the compiler's message (see the commit message).
- Ada: the gate now runs gnatcheck (with the tool folder `$HOME/.local/opt/gnatcheck/gate-bin` put on `PATH` when it exists), turns any non-zero exit into a red gate and prints the findings. `ada/gnatcheck.rules` uses the rule name `Goto_Statements` in the spelling the tool accepts. `Compute` in `ricemath_normal_shock_inverse.adb` is split into private helpers to meet the complexity limit of 20; no result changes.
- Tests: `cargo test` now passes in the downloaded crate package; the tests of the repository itself (documents, other languages, generators) stay out of the package, and the gate and the platform runs test the unpacked package.
- Rust API change (for release 0.2.0; the package version does not change): `uncertain::Measured`, `Warning`, `WarningKind`, `Uncertain` and `Unavailable` are now the shared types of the ricemath libraries (`ricemath_core::measured`, alias `num_core`), exported at the same paths, and `uncertain::Fraction` is exported so that `Measured::from_fraction` can be used. A `Measured` value of another ricemath library goes into a `_u` function with no conversion. `Measured::new` now gives the shared error type; `?` changes it into `uncertain::UncertainError` with the same input name and text. `WarningKind` has one more variant (`OutsideCalibration`) and is non-exhaustive, so a `match` needs a `_` arm. The fields of `Measured` are read with `value()` and `std_dev()`. Every value, warning and error text is the same as before. Test: `tests/shared_measured.rs`.
- Perl, R and MATLAB: the 29 nozzle-flow, gas-pipeline and compressor-work functions (nozzle_*, pipeline_*, compression and polytropic functions), in `f64` and `f32`, over the C library, with replay tests on `tests/data/nozzle_reference.tsv` and `tests/pipeline/`, a coverage test of the two C headers, and a page section for each function.
- Fortran, COBOL and the Excel XLL now have the nozzle flow, compressor work, gas pipeline and pipe flow functions of the C library (35 functions), with pages, replay tests and a coverage test.
- Java and C#: the 29 nozzle-flow, gas-pipeline and compressor-work functions of the C library (`nozzle_*`, `pipeline_*`, `compression_power*`, the work, efficiency and exponent functions) now have methods in double and float form, with the input records `PipelineInput` and `PipelineInputF32`; the bindings are written by `tools/capi/gen_nozzle_pipeline_bindings.py`, the pages `java/README.md` and `csharp/README.md` have a section for each, and the gate replays `tests/data/nozzle_reference.tsv`, `tests/pipeline/` and the compression values in both languages.
- Ada and JavaScript: the nozzle functions (`nozzle_*` and `pipeline_flow_all`) now have a section each in `docs/ada.md` and `wasm/js/README.md`, and `tools/check_nozzle_coverage.py` (in the gate) fails when a nozzle function of the C header is missing from `ada/` or `wasm/js/`. The code does not change.
- CI: the GitHub gate runs only for pushes to `main`, `dev-*` and `release/**` and for tags, and for pull requests; task branches are gated on the local machine before merge. Runs of the same ref cancel the older run, except for tags and release branches.
- C#: the 50 uncertain functions now have a method with the same name that takes one `Measured` per input (and a `Propagate` method with arrays and a correlation matrix), written by `tools/capi/gen_csharp_uncertain.py`. `Uncertain.ToString()` shows warnings; reading `StdDev` of an unavailable output throws `FluidCompressibleException` (`ErrorKind.Unavailable`). Plain calls do not change. Test: `UncertainCallsTests`.
- New guide page `docs/guide/numbers-with-an-uncertainty.md`: when to use measured numbers, what `std_dev` means, a worked example for each language, warnings, unavailable outputs, correlated inputs. Plain calls do not change. `docs/pages/functions.md` has a line on the uncertain form of each function, and `README.md` has a later section with the plain and the uncertain call side by side.
- Excel (Office add-in): the `_U` form of 50 functions (inputs in the plain order, then one standard deviation for each input; gives one row: value, std_dev, note). The 11 X28 functions have no `_U` form in this add-in yet. Existing formulas do not change.
- Rust, Go and Ada: f32 maximum and sonic oblique shock deflection and wave angle are now correct at very large Mach (for example 2^40 + 2^18); before, an overflow gave 0 and `pi/2`. Results that were correct keep their bits.
- Go and Ada: the plain nozzle-flow, pipeline-formula and compressor-work functions (31 functions, native ports of the Rust code), with replay tests on the shared reference files and an invalid-input test. WebAssembly and JavaScript (`m.nozzle`, `m.compression`, `m.pipeline`) have the plain functions too. The Excel add-in (29 functions, formula by name as text) has them too.
- Fortran and MATLAB: the six `pipe_flow` functions (isothermal choke ratio, mass flux, outlet and inlet pressure; adiabatic mass flux; volume flow at a reference state) in `f64` and `f32`. Fortran has the new module `ricemath_fluid_compressible_pipe_flow` (made by `tools/gen_fortran_pipe_flow.py`); MATLAB has the wrappers made by `tools/matlab/gen_mex.py`. Tests `fortran/test/pipe_flow.f90` and `matlab/tests/test_pipe_flow.m` replay `tests/pipe_flow/refs.rs`, give an invalid input to each function and read the C header, so a missing function fails the test with its name. The pages `fortran/README.md` and `docs/matlab.md` no longer list these functions as missing.
- Java and C#: the six `pipe_flow` functions and the 11 X28 functions (conical shock, shock polar, regular reflection, end wall reflected shock, vibrational gas) in `double` and `float` forms. A function with several results returns an array. Tests: `PipeFlowX28Test` (Java) and `PipeFlowX28Tests` (C#) read both C headers and fail when a plain function has no method; they replay `tests/pipe_flow/refs.rs` and the bits of `tests/data/plain_api.txt`. Java also has the uncertain forms of the X28 functions (measured overload and `Propagate` method, `Uncertain[]` for a function with several results; test `UncertainX28Test`). C# has them too: `Measured` and `Uncertain` types, a measured method and a `Propagate` method for each of the 11 functions, written by `tools/capi/gen_csharp_uncertain_x28.py`; test `UncertainX28Tests`. The other functions have no uncertain form in C# yet.
- Perl: the six `pipe_flow` functions in the new module `Math::RiceMath::FluidCompressible::PipeFlow` (`f64` and `f32`), with a test against `tests/pipe_flow/refs.rs` and a coverage test of the C header. The page `docs/perl.md` has an example for each.
- R: the six `pipe_flow` functions (isothermal choke ratio, mass flux, outlet and inlet pressure; adiabatic mass flux; volume flow at a reference state) in `f64` and `f32`, with a replay test against `tests/pipe_flow/refs.rs` and a coverage test of the C header. These functions have no uncertainty form in the C library.
- COBOL: the 11 X28 functions (conical shock, shock polar, regular reflection, end wall reflected shock, vibrational gas) and their `_u` measured calls are now in the copybook and on the COBOL page, with a replay test `cobol/test/x28.cob` against `tests/data/plain_api.txt` that also checks the page against the C header.
- Excel XLL: the 11 X28 functions (conical shock, shock polar, regular reflection, end wall, vibrational gas) and the `_U` form of 61 functions (each number with a standard deviation; gives value, std_dev and note). The replay test reads `tests/data/uncertain_reference.tsv`, and the coverage test reads the plain, X28 and uncertain C headers.
- Excel, R, Perl and Fortran: the 11 X28 functions (conical shock, shock polar, regular reflection, end wall reflected shock, vibrational gas) are now in each language, with a replay test against `tests/data/plain_api.txt`, an invalid input test and a test that reads the C header and names a missing function. The measured forms (`_u`, `_propagate`) are still named in the "Not in this language" line of each page, as for all other functions.
- C and Python: the nozzle-flow, compressor-work and pipeline-formula functions (plain forms, `f64` and `f32`). The pipeline input is a C struct; the formula is an integer code in C and a name in Python. The forms with uncertainty and the other languages are not done yet.
- C library and Python: the six `pipe_flow` functions (isothermal choke ratio, mass flux, outlet and inlet pressure; adiabatic mass flux; volume flow at a reference state) in `f64` and `f32`: C header `ricemath_fluid_compressible_pipe_flow.h`, Python module `pyrmathfluidcompressible.pipe_flow` through ctypes. The other languages name them as not available yet.
- Gate: new check `tools/check_scope_c_forms.py` fails, with the function name, when a function that `docs/uncertainty-scope.md` marks "In scope" has no C `_u` or `_propagate` form. Generated bindings are unchanged: no C form was added.
- Rust: new modules `pipeline` (eight named gas-pipeline flow formulas, their inverses for pressure, length and diameter, the flow with uncertainty and budget) and `compression` (isothermal and isentropic work, outlet temperature, polytropic exponent and efficiency, power). No present function changes.
- C: `_u`, `_f32_u`, `_propagate` and `_f32_propagate` for the 11 X28 functions (conical shock, shock polar, regular reflection, end wall, vibrational gas), declared in `ricemath_fluid_compressible_uncertain_x28.h`. Functions with more than one result write K measured outputs, the K by N gradient and the K by K covariance.
- Ada: the gate now runs `tools/check_ada_uncertain_coverage.py` on the real tree, so a C function with a `_u` or `_propagate` form and no Ada measured form fails the gate. The page `docs/ada.md` names all 50 measured forms and has a checked plain and measured example (`ada/examples/example_measured.adb`). The plain calls do not change.
- Ada: measured forms for the last 23 functions that had none: four normal-shock ratios, the six oblique-shock functions and the wave angle, three Prandtl-Meyer functions, six Rayleigh ratios and three Rayleigh inverses. Every C function with a `_u` form now has an Ada form. The plain calls do not change.
- Rust: new module `pipe_flow` for gas flow in a long pipe with Darcy friction: isothermal mass flux, outlet and inlet pressure and the choke ratio, adiabatic (Fanno) mass flux from the two pressures, and the volume flow at a reference state. No present function changes.
- Ada: measured forms (value and standard deviation per input, optional correlation matrix, gradient, note) for 23 more functions: `Expansion_Fan_Mach`, `Mach_Angle`, six Fanno functions, four Fanno and isentropic inverses, `Normal_Shock_Density_Ratio`, `Normal_Shock_Mach` and five shock inverses. The gradient comes from extrapolated central differences of the plain call. The plain calls do not change. A new check, `tools/check_ada_uncertain_coverage.py`, lists the C functions that still have no Ada form (23 remain).
- Python: the wheels workflow builds a source package (it needs Rust to install and holds no built C library) and wheels for free-threaded Python 3.14t. Both are not on PyPI yet. The normal wheels do not change.
- Rust: new module `nozzle` with perfect-gas nozzle flow: mass flow and choking, the regime from the back pressure, the shock position, the thrust coefficient, `c*` and specific impulse, and `_u` forms for the mass flow and the thrust. The other functions do not change.
- COBOL: a user page, [cobol/README.md](cobol/README.md), with install steps, one example and its real output, how to read an error, and all 50 functions with inputs, units and results, plain and measured. The gate builds and runs the COBOL tests.
- C archives: a new archive for Windows on ARM64 and level builds (x86-64-v3 and x86-64-v4) for Linux and Windows. The normal archives do not change.
- COBOL: the copybook `RMCOMPU.cpy` has one `-U` entry for each of the 50 C measured functions. The call passes arrays by reference to the C `_propagate` function and reads the note text. The plain calls do not change.
- Fortran: every function has a measured form (one `measured` value per input, an optional correlation matrix, a gradient and a note). The plain calls do not change.
- Ada: the four isentropic ratio functions have measured forms with a gradient and a note. The plain calls do not change. The other Ada functions have no measured form yet.
- Python (ctypes layer): the scalar functions accept arguments that have `nominal` and `std_dev`, mixed with plain numbers. They use the C `_propagate` functions, warn with `NearLimitWarning`, and raise `BadStdDevError` or `UnavailableError`. Plain calls do not change. The compiled pyo3 layer is not changed yet.

- Rust: the three Taylor-Maccoll conical shock functions have `_u` and `_propagate` forms that take numbers with an uncertainty. The plain calls do not change.

- The library can be used from more languages. These are in this repository and in no package registry yet. Build each one from a checkout:
  - C: a static and a shared library with a header, `capi/include/ricemath_fluid_compressible.h`. Every function is there in `f64` and `f32`. See [docs/c-api.md](docs/c-api.md).
  - Go: see [docs/go.md](docs/go.md). `go get` does not work yet.
  - Perl: see [docs/perl.md](docs/perl.md).
  - MATLAB and Octave: see [docs/matlab.md](docs/matlab.md).
  - C# and .NET: the NuGet package `RiceMath.FluidCompressible` holds the C library for each platform. It is built by `.github/workflows/nuget.yml` and is not published yet. See [csharp/README.md](csharp/README.md).
  - Excel: see [docs/excel.md](docs/excel.md) and [docs/excel-xll.md](docs/excel-xll.md).
- New pages in plain words: [docs/pages/functions.md](docs/pages/functions.md) explains each function. [docs/pages/under-construction.md](docs/pages/under-construction.md) lists the languages that are not ready.

## 0.1.2 for Rust and Python (2026-12-14)

- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17
- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. [docs/pages/functions.md](docs/pages/functions.md) explains each function.
- Rust: new batch functions `isentropic_temperature_ratio_batch` and `normal_shock_pressure_ratio_batch`. Each one computes its function for many inputs in one call. Each result has the same bits as the function for one input, or its error.
- Rust: if a slice has the wrong length, a batch call gives `BatchError` and does not change the output. `batch_kernel` gives the name of the code that the batch functions use.
- Rust: the opt-in feature `simd` lets the batch functions use AVX2 processor steps. The default build does not use it and has no unsafe code.
- No change to the other functions or their results. The Python package has no batch functions.

## 0.1.1 for Python (2026-12-13)

- First release on PyPI, as `pyrmathfluidcompressible`. It calls the C library with `ctypes`. It has `f64` and `f32` functions. See [docs/python.md](docs/python.md).

## 0.1.1 for JavaScript (2026-12-12)

- First release on npm, as `@ricemath/fluid-compressible`. It is a WebAssembly module with a JavaScript wrapper. It gives the same results, bit for bit, as the Rust library. See [docs/wasm.md](docs/wasm.md).

## 0.1.1 for Rust (2026-12-08)

- The README is now written for users of the library.

## 0.1.0 for Rust (2026-12-08)

First release on crates.io, as `ricemath-fluid-compressible`.

- All 50 functions work for `f32` and `f64`, and each is available at the crate root.
  The [README function table](README.md#functions) lists the allowed ranges and the measured errors.
- The library has no `unsafe` code and no allocation. It works without the standard library (`no_std`). Its only dependency is `libm`, so results are the same on every platform.
- Isentropic flow (no friction, no heat exchange, no shock):
  `isentropic_temperature_ratio`, `isentropic_pressure_ratio`,
  `isentropic_density_ratio`, `isentropic_area_ratio`.
  The inverse functions give the Mach number from a ratio:
  `isentropic_mach_from_temperature_ratio`, `isentropic_mach_from_pressure_ratio`,
  `isentropic_mach_from_density_ratio`, `isentropic_mach_from_area_ratio`.
- Normal shock:
  `normal_shock_mach`, `normal_shock_pressure_ratio`,
  `normal_shock_density_ratio`, `normal_shock_temperature_ratio`,
  `normal_shock_total_pressure_ratio`, `normal_shock_pitot_ratio`.
  Inverse functions: `normal_shock_mach_from_pressure_ratio`, `normal_shock_mach_from_density_ratio`,
  `normal_shock_mach_from_temperature_ratio`, `normal_shock_mach_from_downstream_mach`,
  `normal_shock_mach_from_total_pressure_ratio`.
- Oblique shock:
  `oblique_shock_deflection`, `oblique_shock_downstream_mach`,
  `oblique_shock_max_deflection`, `oblique_shock_max_deflection_wave_angle`,
  `oblique_shock_sonic_wave_angle`, `oblique_shock_sonic_deflection`, `oblique_shock_wave_angle`.
- Prandtl-Meyer expansion:
  `prandtl_meyer_angle`, `prandtl_meyer_max_angle`,
  `prandtl_meyer_mach`, `expansion_fan_mach`, `mach_angle`.
- Fanno flow (friction):
  `fanno_temperature_ratio`, `fanno_pressure_ratio`,
  `fanno_density_ratio`, `fanno_velocity_ratio`,
  `fanno_total_pressure_ratio`, `fanno_friction_parameter`.
  Inverse functions: `fanno_mach_from_friction_parameter`, `fanno_mach_from_total_pressure_ratio`,
  `fanno_mach_from_temperature_ratio`, `fanno_mach_from_pressure_ratio`.
- Rayleigh flow (heat added):
  `rayleigh_pressure_ratio`, `rayleigh_temperature_ratio`,
  `rayleigh_density_ratio`, `rayleigh_velocity_ratio`,
  `rayleigh_total_temperature_ratio`, `rayleigh_total_pressure_ratio`.
  Inverse functions: `rayleigh_mach_from_total_temperature_ratio`, `rayleigh_mach_from_total_pressure_ratio`,
  `rayleigh_mach_from_pressure_ratio`.
- Where an inverse function has two answers, you choose one with `Regime` (subsonic or supersonic) or `ShockBranch` (weak or strong).
- The [validation report](docs/validation-report.json) checks 100 cases (50 functions, both number types) against an independent high-precision calculation.

- Java: measured overloads and `*Propagate` methods for the in-scope functions (`tools/capi/gen_java_uncertain.py`).
- Gate: a review (`SKYBUILD_REVIEW_BASE` set) runs only the gate steps of the languages its change touches (`tools/gate_scope.py`); the merge gate runs every step.
