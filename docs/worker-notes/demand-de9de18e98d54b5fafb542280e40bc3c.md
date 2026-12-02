Port the nine Rayleigh forward and inverse functions into the existing Go package.
Write fixture replays and property/error tests first, then preserve Rust arithmetic and validation order.
Verify the complete public API mapping and run the declared project gate.
Keep implementation changes within the four assigned Go files; this required note records progress.
Rust inverse code uses compensated arithmetic for endpoint decisions; preserve it rather than simplifying the limits.
Added table-driven replay, property, validation-order, endpoint, and public API coverage tests before implementation; running the expected compile failure.
