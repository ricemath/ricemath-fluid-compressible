I will add a deterministic NOTICE generator based on the locked offline Cargo metadata and dependency tree.
I will inspect package assembly steps and existing archive/wheel checks before editing.
I will preserve the existing NOTICE head, correct the libm license attribution, and add focused validation.
Then I will run only the relevant script and packaging checks because the full gate exceeds this run's limit.
Initial inspection: npm and C release already copy NOTICE; wheel fallback omits the root license files from the package payload, and the wheel workflow relies on maturin metadata.
Next I am checking the linked crate inventory for all root and pyo3 workspaces before generating any notice text.
- 2026-12-27T05:30:58Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/wheels.yml, NOTICE, docs/worker-notes/demand-29ca5d1aadbc4526b3b2f96af64e1b6c.md, python/pyproject.toml, tools/gate.sh, tools/third_party_notices.py, wasm/tests/package.mjs.
