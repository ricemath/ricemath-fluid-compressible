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
Focused ctypes, replay, thread and documentation tests: 18 passed, 2 skipped, 1 deselected (8.75 s). The excluded historical scope test fails unchanged on the base; the optional pyo3 suite requires its separately built extension.
Retained sites for the commit message: python/pyrmathfluidcompressible/nozzle_pipeline.py::nozzle_discharge_mass_flow (PLR0913 and PLR0917): the public seven-argument signature is fixed by the compatibility guardrail. Clearing these requires an owner-approved lint exception or API change.
The existing S311 pair in tools/oracle/gen_pipeline.py is outside the listed lint set and remains: the seeded RNG defines reproducible fixtures. No generator was run for either oracle; no fixture bytes or MANIFEST changed.
tools/lint/baseline.txt has no entries for any assigned file on the base, so no Rust/foreign exception count can be lowered. Ruff baseline shrank from 22 files to 2, without adding any pair.
Final: implementation is partial only for the two public-signature lint findings. Focused checks pass; full tools/gate.sh intentionally left to the factory under the session rule. No publish or Git write was performed.
Final checks completed: C smoke 168 checks; Rust nozzle 8 tests; bibliography 11 tests; export checker 10 tests; JavaScript replay 13,262 equal-bit rows; lint checker, tsc, Clippy, Go lint/vet/tests, fixture integrity and whitespace checks pass.
