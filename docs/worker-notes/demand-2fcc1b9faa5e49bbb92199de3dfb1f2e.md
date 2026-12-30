Plan: set ada/alire.toml authors/maintainers exactly, add a Rust test under tests/ that reads them via CARGO_MANIFEST_DIR with a guard, run it, commit.
Edited alire.toml (authors, maintainers) and added tests/ada_alire_fields.rs. Running it now.
Tests pass. Committing. Full gate not run (session budget); go/ has no go.mod here.
