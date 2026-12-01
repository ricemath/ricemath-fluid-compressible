I will reproduce the retained normal-shock inverse replay failures and inspect the numerical path.
I will preserve the inverse acceptance criteria and limit source changes to the inverse and the authorized total-pressure forward function.
I will run focused tests, then the declared gate, and record the results here.
Reproduced both replay failures: only the total-pressure inverse fails, for gamma near one; the four closed forms and route P tests pass.
Added an independent isothermal-limit regression; it fails on the retained forward formula. Replaced the near-gamma-one exponent with algebraically combined logarithms, keeping the original path elsewhere.
Focused forward and inverse suites pass (12 tests). The first gate stopped at formatting because direct rustfmt used the default edition; restored the project edition formatting and rerun the gate.
The full standard-feature test suite and clippy pass. The gate is now running host no_std tests and documentation checks; fixture hashes and spec consistency already pass.
All standard and host no_std tests pass. Documentation with warnings denied found an existing redundant link target in the inverse module; removed that target and rerun the gate.
The gate reached GATE GREEN, including the microcontroller no_std build. Consolidated repeated no-shock assertions into a generic helper to keep the complete row below its 400-line limit, preserving both float types and expanding f32 gamma coverage.
Complete: final tools/gate.sh exits 0 and ends GATE GREEN, including host no_std tests and thumbv7em-none-eabihf build. Protected paths match the source head; the row remains below 400 added lines. The authorized forward change removes near-gamma-one cancellation that caused both inverse replay failures.
