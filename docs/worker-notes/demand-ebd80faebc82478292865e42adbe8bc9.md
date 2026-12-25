Start: read AGENTS.md and the two notes, check which Rust functions exist, then add C exports.
Wrote capi/src/nozzle_pipeline.rs (nozzle, compression, pipeline plain exports); building. Next: header, test, gate list. _u forms and other languages not yet done.
C exports done and tested; committed. Next: docs page, changelog, then other languages if time.
Python ctypes done+tested+committed (pyo3 not done). Next docs/CHANGELOG.
Docs added; gate failed at pages footer, fixed; rerunning gate
Fixing clippy in capi test (strict lints); ~35 min used
clippy fixed; rerunning gate
