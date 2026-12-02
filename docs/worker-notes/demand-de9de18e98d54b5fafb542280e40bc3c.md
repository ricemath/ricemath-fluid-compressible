Port the nine Rayleigh forward and inverse functions into the existing Go package.
Write fixture replays and property/error tests first, then preserve Rust arithmetic and validation order.
Verify the complete public API mapping and run the declared project gate.
Keep implementation changes within the four assigned Go files; this required note records progress.
Rust inverse code uses compensated arithmetic for endpoint decisions; preserve it rather than simplifying the limits.
Added table-driven replay, property, validation-order, endpoint, and public API coverage tests before implementation; running the expected compile failure.
- 2026-12-02T21:00:48Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-de9de18e98d54b5fafb542280e40bc3c.md, go/rayleigh_inverse_test.go, go/rayleigh_test.go.
Implemented all nine functions and compensated endpoint helpers; focused race tests now running after the expected missing-symbol failure.
All Go linters report zero issues; the full gate is running. Implementation and tests total 544 lines, below the 800-line limit.
Inverse replays pass for both types. Corrected a new endpoint test: float32 gamma=1.4 has a rounded-up gamma+1 that Rust rejects; added explicit coverage.
Focused race tests pass: 1126 float64 and 1111 float32 fixture rows, all Rust property-test ports, validation order, endpoint edges, and the 50-function API map. Full gate remains in progress.
The first gate passed Rust, no_std, C and WebAssembly checks, then staticcheck could not write its read-only home cache. Rerunning unchanged gate with temporary cache environment variables.
Review confirms only four assigned Go files plus this required progress note differ from the dependency head; whitespace checks pass, with 570 Go lines added.
Completed: all nine functions and all requested Rust test ports are present; 2237 fixture rows and the 50-function API map pass. The full gate exits zero with final line GATE GREEN using writable temporary caches. No tests omitted.
