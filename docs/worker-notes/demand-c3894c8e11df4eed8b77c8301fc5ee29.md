Resolve the README merge conflict while preserving both documentation changes.
Reproduce the WebAssembly documentation example failure and correct its cause.
Use the existing gate and focused example checks to validate the resolved tree.
Keep the base branch, fixtures, dependencies, and publishing controls unchanged.
Resolved README markers: retained the base error descriptions and the WebAssembly section; checking the example output next.
Native WebAssembly build passed; Node example output matches docs/wasm.md byte for byte. Moved its README paragraph under Other languages to satisfy the base section-order test.
