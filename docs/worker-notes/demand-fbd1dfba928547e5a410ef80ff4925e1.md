# Worker notes
- Plan: add a shared nm helper under capi/tests/ (Linux and macOS forms), point uncertain_calls.rs and other nm tests at it.
- Find why library() misses on Alpine (musl: no cdylib by default), fix cause, do not skip.
- Prove helper on fixed texts; missing symbol and empty listing must fail.
- Run only the focused tests, cargo fmt --check, clippy.
