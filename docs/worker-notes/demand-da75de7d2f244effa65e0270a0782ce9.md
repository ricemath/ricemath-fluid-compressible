Port the six Rust Fanno relations into the existing generic Go API.
Write fixture and property tests first, preserving Rust operation and error order.
Change only the two Fanno Go files plus this required work record.
Run focused race tests and the declared gate; leave commits to the launcher.
Existing Fanno files are already present; reviewed them against the Rust formulas and tests. The current CodeGraph index contains no matching source; direct reads were required. Next: focused race tests and gate.
Added negative-gamma, negative-infinity, and signed-zero domain coverage before further implementation changes. Focused race tests, Go lint, and the full gate are running.
