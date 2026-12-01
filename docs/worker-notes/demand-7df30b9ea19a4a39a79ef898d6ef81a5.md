I will add C ABI fixture replay and thread-isolation tests without changing fixtures or core code.
Replay will compare all 50 functions at both precisions against the Rust core, including error records.
I will check that a deliberate Fanno wrapper miswire is detected, restore it, and run the project gate.
Test counts, timings, and mutation-check results will be recorded here for the launcher commit.
The checkout index contains no Rust symbols, so CodeGraph could not supply source; I read the named files directly. The C ABI already uses thread-local error storage. I am writing independent argument dispatch and both tests.
Both test files are written. Replay uses one 50-entry macro table for both precisions and both call paths; the concurrent test uses four scoped threads and five rotated passes. The first focused test run is compiling.
Focused tests pass: values.tsv 6653 rows / 1159 errors; values_f32.tsv 6609 rows / 1212 errors. Replay took 0.12 s; threads took 0.09 s. The deliberate Fanno pressure-to-temperature miswire made both replay tests fail with fanno_pressure_ratio diagnostics; the original C ABI source is restored. Include these results in the launcher commit message.
The mutation check detected 219 differing Fanno rows and both replay tests failed as required. The gate reached clippy and found test helpers outside a test module plus a multi-call unsafe block; I am fixing test structure without adding lint exceptions.
The test helpers now live in cfg(test) modules and each unsafe block contains one C call. No lint exceptions were added. The full gate is running again after those fixes.
