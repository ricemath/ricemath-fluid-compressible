I will add a deterministic NOTICE generator based on the locked offline Cargo metadata and dependency tree.
I will inspect package assembly steps and existing archive/wheel checks before editing.
I will preserve the existing NOTICE head, correct the libm license attribution, and add focused validation.
Then I will run only the relevant script and packaging checks because the full gate exceeds this run's limit.
Initial inspection: npm and C release already copy NOTICE; wheel fallback omits the root license files from the package payload, and the wheel workflow relies on maturin metadata.
Next I am checking the linked crate inventory for all root and pyo3 workspaces before generating any notice text.
