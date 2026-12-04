Previously not caught: 51; killed: pending verification; equivalent: 2.

The solver is private, so the new tests live in the `#[cfg(test)]` module of
`src/solve.rs`. Production code is unchanged. Reference points are exact binary
fractions or intersections of lines through the specified plateau residuals;
no fixture was added or edited.

| Location in `src/solve.rs` | Mutation | Equivalence reason |
| --- | --- | --- |
| 98, `lo_side_negative` | `<` to `<=` | The endpoint equality returns precede residual construction, and subtracting distinct floating-point values cannot round to zero, so `g_lo` is nonzero here. |
| 120, side selection | `<` to `<=` | The `fx == target` return precedes residual construction, and subtracting distinct floating-point values cannot round to zero, so `gx` is nonzero here. |

The locations above use the current source; the supplied list used lines 96 and
118 respectively.

| Given / When / Then | Test in `src/solve.rs` |
| --- | --- |
| Given a stagnant growth bracket or disabled growth, when a target is unreachable, then the exact evaluation budget and `NoValue` are preserved. | `mutation_growth_limit_and_no_growth_counts` |
| Given a monotonic jump, when interpolation and the two-step width safeguard run, then the exact evaluation points and callback error are preserved. | `mutation_interpolation_and_safeguard_trace` |
| Given repeated movement of either endpoint, when Illinois weights are halved, then the rational secant intersections and callback error are preserved. | `mutation_illinois_repeated_endpoint_weights` |
| Given a bracket at the width tolerance, when endpoint residuals differ or tie, then the nearer endpoint is returned with a low-end tie break and two evaluations. | `mutation_tolerance_and_residual_ties` |
| Given adjacent subnormals, when a midpoint cannot advance, then the nearer endpoint is returned without another evaluation. | `mutation_subnormal_midpoint_cannot_advance` |
| Given a bracket that reaches tolerance after refinement, when residuals differ or tie, then the nearer endpoint and low-end tie break use exactly three evaluations. | `mutation_refinement_selects_closer_endpoint_and_breaks_ties_low` |
| Given a jump requiring more than 200 bisections, when the refinement budget is exhausted on either side of zero, then `NoConvergence` follows exactly 202 evaluations. | `mutation_refinement_limit_is_an_error` |
| Given a secant rounded to either endpoint, when the point is rejected, then bisection continues to the next interior point and preserves the callback error. | `mutation_rounded_secant_uses_midpoint_instead_of_stopping` |
