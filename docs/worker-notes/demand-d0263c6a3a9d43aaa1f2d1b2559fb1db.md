I will reproduce the retained WebAssembly documentation example failure.
I will keep the existing implementation and limit fixes to the authorized files.
I will verify exact example output, deliberate mismatch detection, and the full project gate.
Git writes are disabled; the launcher will commit the completed files.
The retained docs/wasm.md expected-output block is empty, so test -s fails. The example also reverses the pressure-ratio label; I will correct it and fill the block from a module run.
Filled the expected output directly from Node and fixed the p0/p label. Focused comparison passes; changing one expected number gives diff exit 1; restored output passes. Added gate step measured 0.085 seconds. Simulated missing Node and missing target each print the required SKIPPED line and exit 0.
