Plan: capi/tests is missing on this head (tests/capi_test_jobs.rs panics at line 14).
Check git history for capi/tests and the release-ci workflow, then restore or fix the check.
- Cause: tests/capi_test_jobs.rs is packaged but reads capi/tests (not in the crate). Fix: exclude it in Cargo.toml include list.
- Done: Cargo.toml exclude, check test passes (4/4), package list excludes it. Committing.
