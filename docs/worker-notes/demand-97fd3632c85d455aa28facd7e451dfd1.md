Continue the existing uncertainty implementation; preserve the accepted scope and criteria.
Resolve the retained packaged-test missing-file failure and pipeline rustdoc gaps.
Check the changed files with focused package, documentation, Rust tests and lint steps.
Do not run the full gate; the factory owns that validation for this run.
The docs-dependent reason assertion is already excluded from the package; added the missing Usage, Examples and See also sections to all four pipeline inverses. Focused uncertainty tests and the doc checker are next.
Rustdoc checker, generator freshness, bibliography and formatting checks pass. The first mw-test attempt selected unrelated Python paths; retrying with explicit full selection for the three named Rust targets.
Explicit mw-test selection passed all 33 uncertainty tests; documentation, specs, bibliography, generator, formatting and library Clippy checks pass. Checking the four pipeline doctests and packaged uncertainty targets next.
All four pipeline doctests pass. Cargo package lists and archive build pass, with the docs-dependent test excluded. Adjusted the focused packaged-test invocation for mw-test relative paths and its existing offline option; no source change needed.
README and sverif targets pass (53 tests total, one pre-existing ignored case); lint standard v1 passes. Packaged test extraction under target hit Cargo workspace discovery, so rerunning from a temporary unpack directory as the gate does.
Finished: all 32 packaged uncertainty tests pass, alongside 33 repository uncertainty tests, four pipeline doctests and 53 README/sverif tests (one existing ignored case). Rustdoc, bibliography, specs, generator freshness, formatting and lint checks pass. Full gate remains for factory validation, as required.
