Review gate scope: inspect the existing selector and Rust regression tests.
Implement language ownership, Rust-only test scope, and repository-check selection.
Keep the full merge gate unchanged and run focused checks only.
Inspection found unknown ownership for tests/docs and language gate files; gate parts also contain binding tests and need scope filtering.
