I will add a deterministic NOTICE generator based on the locked offline Cargo metadata and dependency tree.
I will inspect package assembly steps and existing archive/wheel checks before editing.
I will preserve the existing NOTICE head, correct the libm license attribution, and add focused validation.
Then I will run only the relevant script and packaging checks because the full gate exceeds this run's limit.
Initial inspection: npm and C release already copy NOTICE; wheel fallback omits the root license files from the package payload, and the wheel workflow relies on maturin metadata.
Next I am checking the linked crate inventory for all root and pyo3 workspaces before generating any notice text.
- 2026-12-27T05:30:58Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/wheels.yml, NOTICE, docs/worker-notes/demand-29ca5d1aadbc4526b3b2f96af64e1b6c.md, python/pyproject.toml, tools/gate.sh, tools/third_party_notices.py, wasm/tests/package.mjs.
The notice generator check passed and the focused npm package test passed all 8 tests in about 31 seconds.
I added exact comparisons for staged C archive licence files and wheel contents, plus ignore rules for wheel staging copies.
Next I am running the workflow syntax checks and reviewing only task-scoped changes; full gate is intentionally not run per the task budget.
Final checks passed: Ruff, workflow line checker, generated NOTICE check, shell syntax, npm package tests, and base diff whitespace check.
The full tools/gate.sh was not run because the task budget says it can take up to 37 minutes; the factory is expected to run it after this attempt.
