Port the Go float helpers, replay support, regimes, and isentropic functions in six files.
Write failing Go tests first, then preserve Rust validation and operation order.
Replay both fixture precisions without widening tolerance; verify mutation detection.
Run the focused race tests and the project gate; leave git writes to the launcher.
Tests written before production code; initial build checks missing symbols. Porting Rust arithmetic and input checks, then adding generic replay adapters.
Focused race tests launched; replay matches Rust O/X/P formulas and typed error checks. Reviewing lint and reducing the six Go files to the row line limit.
Both precision replays pass: 485 rows each, including expected error kinds and names. Mutation factors 1+1e-6 and 1+2^-40 are rejected; reducing replay duplication and adding float edge checks.
Full gate launched; Go tests pass. Lint reports two redundant negations; correcting those while sharing validation without changing calculation order.
Gate found lint exception baseline is zero. Removed all exceptions and used Go names expM1, ln1p, closeEnough; replay now accepts typed function values for every numeric signature through one generic adapter.
Gate passes the zero-new-exception check. Focused replay and property tests rerun after refactoring shared validation and replay signature dispatch; no tolerance changes.
The gate reached Go staticcheck after Rust/C/WebAssembly passed, then hit a read-only cache path. Rerunning with tool caches under /tmp; task files remain limited to six Go files plus this required note.
Full gate exits zero with final line GATE GREEN, including all Go cross builds. Final compacting pass retains the property checks and both mutation rejection checks.
Final: six Go files implement the port and tests; gate exits 0 with GATE GREEN, focused race replay passes 485 rows per precision, both mutation factors are rejected. No git writes performed; launcher owns commits. Remaining constraint: six Go files total 429 physical lines, exceeding the 400-line cap; report partial rather than claim the cap is met.
