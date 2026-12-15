Ada oblique replay failed: fixture rows with "-" in gamma/a1 (max angle, mach angle) were read as numbers.
Fix: read "-" as 0 in ada/tests/run_tests-oblique_tests.adb. All 8 AUnit tests pass (built and run locally).
Full tools/gate.sh not run here (needs approval for long run).
