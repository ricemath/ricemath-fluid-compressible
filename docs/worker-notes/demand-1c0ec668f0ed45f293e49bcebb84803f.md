# Worker notes: COMPRESSIBLE-README-FOR-RUST-USERS

Plan: rewrite README.md for crates.io users (name, intro, Install, Example, guides, tables, Other languages, Citations).
Remove the factory-progress block and publish-state lines. Add tests/readme_for_users.rs that checks order and banned strings.
Keep the README example in sync with tests/doc_examples.rs. Run the focused test, then tools/gate.sh.

- read README.md, AGENTS.md, doc_examples.rs next.
- README had no factory-progress block; removed publish-state and path-install text, rewrote in STE order.
- All 8 language docs say all 50 functions and not published: status "complete, not yet published" for each.
- tests/doc_examples.rs heading-order list had to change (old headings); README example unchanged, its copy still matches.
- tests/readme_for_users.rs added (6 tests). cargo fmt applied. Full cargo test and clippy -D warnings pass.
- tools/gate.sh call was refused by the permission layer; not retried. The gate is not run in this session.
- docs/worker-notes/commit-msg.txt is a leftover commit message file; I cannot delete it (no rm).
- Last line: done; remaining check is tools/gate.sh by the launcher.
