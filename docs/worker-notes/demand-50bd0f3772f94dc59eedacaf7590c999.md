I inspected the existing archive header integration test and confirmed Cargo.toml is unchanged.
The reported lint was an assert on an empty vector; I replaced it with assert_eq! against an empty vector.
The focused integration test passed: six tests. Clippy with tests also passed.
Next I will run the directly relevant gate checks and review the final diff.
