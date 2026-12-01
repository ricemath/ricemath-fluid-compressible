Implement the four Fanno inverse functions within the assigned module, test, and spec files.
Read the plan, provenance, module contracts, and shared solver before implementation.
Write replay and property tests first and confirm they fail against the stub.
Validate focused tests in both feature modes, then run the declared project gate.
Read the contracts and shared solver; the new replay/property tests fail with unresolved imports for all four missing functions, as required. Next implement the specified methods.
Initial implementation passed properties but replay exposed two overflowing f32 upper brackets and an upward-rounded f64 temperature limit. Represented overflowing area brackets as infinity inside the solver and compared the temperature limit without rounding gamma + 1; all focused tests now pass.
