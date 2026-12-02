Port the Go float helpers, replay support, regimes, and isentropic functions in six files.
Write failing Go tests first, then preserve Rust validation and operation order.
Replay both fixture precisions without widening tolerance; verify mutation detection.
Run the focused race tests and the project gate; leave git writes to the launcher.
Tests written before production code; initial build checks missing symbols. Porting Rust arithmetic and input checks, then adding generic replay adapters.
