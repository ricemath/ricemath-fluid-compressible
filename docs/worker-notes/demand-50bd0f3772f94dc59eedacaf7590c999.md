Inspect packet-scoped workflow and header test changes; restore unauthorized Cargo.toml change if present.
Read repository plan and relevant source state, then repair only authorized files.
Run focused checks for the workflow header list and Rust header regression test.
Reviewed workflow, docs, capi test, and package manifest; Cargo.toml has no base-relative change. Focused test passes: cargo test --offline --locked --test c_archive_headers (6 passed). Next: inspect diff and record final status.
Final focused checks pass: rustfmt check, c_archive_headers (6 tests), and git diff whitespace check. No full gate run per session limit. No Cargo.toml change needed; packet scope includes no manifest edit.
