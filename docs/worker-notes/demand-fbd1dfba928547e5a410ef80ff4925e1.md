# Worker notes
- Plan: add a shared nm helper under capi/tests/ (Linux and macOS forms), point uncertain_calls.rs and other nm tests at it.
- Find why library() misses on Alpine (musl: no cdylib by default), fix cause, do not skip.
- Prove helper on fixed texts; missing symbol and empty listing must fail.
- Run only the focused tests, cargo fmt --check, clippy.
- wrote capi/tests/nm_symbols/mod.rs (helper + fixed-text tests), wired into uncertain_calls.rs; static_library() now honours CARGO_BUILD_TARGET. Next: run cargo test, fmt, clippy, CHANGELOG.
- tests pass (7 in uncertain_calls), fmt/clippy run; CHANGELOG line added. Next: commit.
- DONE: tests pass (9 in uncertain_calls), fmt clean, clippy -D warnings clean for capi tests. Committing.
- last: removed duplicate changelog line; final commit.
