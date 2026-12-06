Mutants not caught before this row: 1; killed by this row: 1; listed as equivalent: 0.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/oblique_wave.rs `mach_angle` | `<=` to `>` | Killed, not equivalent: the atan2 form and the asin form differ in the last bits, and `tests/mutants_4_oblique_wave.rs` compares the bits on both sides of Mach 2. |

No equivalent mutants. No defect found in the real code.
