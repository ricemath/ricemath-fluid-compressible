Port the six Rust Fanno functions to the Go package with matching validation and arithmetic.
Write fixture replays and property tests first, and verify they fail before implementation.
Only add the two assigned Go files and this required worker record.
Run focused race tests and the declared project gate; leave changes on disk for the launcher.
Read the Rust methods, tests and fixture headers; added replay and property tests first, including both precisions and errors.As validation checks. The focused run fails because the six functions do not exist, as required; next implement their stable arithmetic.
Implemented all six functions with Rust validation order and stable forms. Focused race tests pass: 730 float64 and 721 float32 fixture rows, plus sonic, gas-law, conservation, friction, series and domain checks. Next run the complete gate.
The full gate has passed fixture integrity, specs, Rust docs/fmt/clippy, lint baseline and C lint so far. Reviewed the 238-line Go addition and formatting; no changes to fixtures, dependencies or existing implementation files.
