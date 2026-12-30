Plan: pin libm =0.2.16, add test in plain_api_unchanged.rs, new tests edge_inputs/properties/api_names, fix faults found. Wed Dec 30 09:23:05 PM UTC 2026
edge_inputs.rs generated and compiles; fixing good inputs; found fault: pipeline NaN viscosity accepted. Next: fix src, properties.rs, api_names.rs, plain_api pin, changelog Wed Dec 30 09:25:12 PM UTC 2026
go/ada pipeline NaN fix done; next properties.rs, api_names.rs, plain_api pin, changelog
- 2026-12-30T21:32:29Z launcher: no commit for 60 s; 574 s elapsed. Files changed so far: Cargo.toml, ada/src/ricemath_nozzle_pipeline.adb, docs/worker-notes/demand-aefb42c1a0ee4e40aa8bd509d358e6d7.md, go/pipeline_formulas.go, src/pipeline.rs, tests/edge_inputs.rs, tests/properties.rs.
