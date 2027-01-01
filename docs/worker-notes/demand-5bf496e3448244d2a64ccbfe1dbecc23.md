Start: fix review findings: header lacks comp_volumetric_flow_at_reference _i64/_ratio; pyo3 compile errors (39). Plan: inspect header generator, fix.
Fixed gen_keep.py module lookup (plain fn was matched in number_forms.rs docs); regenerated keep.rs; pyo3 cargo check ok, check_c_exports ok (616), uncertain_release ok, all gen_*.py --check ok. Done.
