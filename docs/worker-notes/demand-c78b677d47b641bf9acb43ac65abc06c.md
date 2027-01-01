Review gate scope: inspect the existing selector and Rust regression tests.
Implement language ownership, Rust-only test scope, and repository-check selection.
Keep the full merge gate unchanged and run focused checks only.
Inspection found unknown ownership for tests/docs and language gate files; gate parts also contain binding tests and need scope filtering.
New ownership cases failed through the existing Rust self-test runner, as expected. mw-test supplied unrelated Python paths to cargo, so focused cargo runs are used directly.
Implemented ownership and step filtering, including gate-part expansion with subshell isolation; checking dependency retention and shell validity next.
Found false dependency retention from shared folder names and heredoc variables; replaced test-step restoration with explicit NEEDS and kept setup restoration. Added Python's actual wasm fixture dependency.
Selection checks now cover every language, Rust-only tests, neutral docs, ambiguous/unknown tools, NEEDS, and gate parts. Added shell execution of a small setup-isolation case and a Rust test for unchanged no-review fallback.
Focused Rust runner passed both tests in 2.20 seconds. Standalone self-test also passed; finishing lint, formatting, and a final diff check. No merge gate was run or changed.
Final checks found two style issues in new test assertions and a Python loop lint; corrected them without lint exceptions. Added ownership coverage for every language's folder, page, generator, gate part, gaps file, and lint file.
Final verification passed: 2 Rust tests (2.02 s), selector self-test, ruff, Rust formatting, focused clippy, parts, basics, lint self-test/check, and diff whitespace checks. The basics link check required bibliography generation, matching the gate's normal setup; it then passed. Work is complete; the factory runs the full merge gate.
