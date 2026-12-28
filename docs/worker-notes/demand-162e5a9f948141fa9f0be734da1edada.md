Task: clear the listed lint findings while preserving behavior and public signatures.
Read PLAN.md, AGENTS.md and provenance before code changes; use repository lint configuration.
Fix listed Python, JavaScript and Go sites, then reduce only the corresponding baselines.
Run focused gate steps within the session budget; the factory runs the full gate.

Initial Ruff fixes and formatting applied; Go discarded errors now checked and gamma subtraction preserved. Next: focused tests and remaining annotations.
Added concrete parameter/return annotations and behavior docstrings to the listed generators and tests; first Go test run started.
Go error checks compiled after correcting a redeclaration; generator string wrapping is being checked for exact output preservation. Bibliography and export tests started.
Go tests pass (14.5 s). Bibliography test suite passes (11 tests); export parser passes with two native-library skips. Remaining work is concentrated in long templates and helper interfaces.
Generator long templates now split into adjacent literals with expression order preserved. Shell-free subprocess helpers added; checking their existing callers.
Most Python findings cleared; checked Go errors, pointer-based smooth gradient inputs, and preserved seam arithmetic. Focused validation is now running.
Generator output comparison started using captured writes only. Public discharge signature and seeded oracle RNG retained to preserve compatibility and reference generation.
Initial source comparison was blocked by the git-show wrapper truncating large blobs; use complete blob reads for byte comparison. No fixture data changed.
Ruff baseline reduced to the actual residual pairs; strict listed tools/tests pass except the pre-existing seeded-RNG warning. Generator outputs compared with complete base blobs.
Captured generator writes are byte-identical for all ten modified binding/documentation generators. Lint checker and TypeScript pass; pyright reports 100% completeness. Native tests, Go and Clippy are running.
Go lint reports 0 issues; go vet and go test pass. Native Python focused tests: 12 passed, 1 skipped. Export test exposed a temporary-directory Path conversion, corrected before rerun.
Clippy workspace/all-targets passed with warnings denied. Oracle arithmetic trees are identical after excluding the newly added union-type annotations. Native fixture replay and full Python suite started.
Export parser regression tests now pass all 10 cases. Broad Python collection requires the optional pyo3 extension; focused ctypes replay/thread tests are being run separately.
JavaScript: all 13,262 fixture rows replay with equal bits; nozzle/pipeline reference replay passes. Full page-formatting branches compare byte-identically; oracle numerical operation trees match the base.
