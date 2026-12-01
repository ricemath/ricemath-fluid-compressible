Resolve the README merge conflict while preserving both documentation changes.
Reproduce the WebAssembly documentation example failure and correct its cause.
Use the existing gate and focused example checks to validate the resolved tree.
Keep the base branch, fixtures, dependencies, and publishing controls unchanged.
Resolved README markers: retained the base error descriptions and the WebAssembly section; checking the example output next.
Native WebAssembly build passed; Node example output matches docs/wasm.md byte for byte. Moved its README paragraph under Other languages to satisfy the base section-order test.
Focused README test reproduced a section-order failure, then all four tests passed after the paragraph move. Full gate is running; fixture, spec, format, clippy, and language lint checks passed.
Complete: tools/gate.sh exited 0 with GATE GREEN, including all Rust modes, C checks, WebAssembly types, 13,262 equal-bit fixture rows, and documented example comparison; git diff --check passed.
