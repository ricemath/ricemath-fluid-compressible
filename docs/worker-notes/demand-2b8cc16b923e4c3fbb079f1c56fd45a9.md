Repair attempt: reduce the Go helper row to its 400-line budget.
Inspect existing changes and preserve formulas, replay tolerances, and test coverage.
Run focused Go tests and tools/gate.sh; leave git writes to the launcher.
Focused race tests pass, including both mutation factors; reducing helper duplication while preserving coverage.
Reuse now includes fixture.Float, must for fixture loading, choose for branch and input-check selection, and failureSet for monotonic checks.
Row now totals 400 Go lines; gate reached Go lint but staticcheck could not write its default cache. Rerun with caches under /tmp.
Completed: six Go files total 400 lines (was 429); all Go race tests and mutation checks pass, full tools/gate.sh exits 0 with GATE GREEN using writable temporary caches. No git writes performed.
