# Worker notes: COMPRESSIBLE-MUTANTS-7-RAYLEIGH-INVERSE-NORMAL-SHOCK-SOLVE

Plan: read the 15 missed-mutant sites, write tests in tests/mutants_7_rayleigh_inverse_normal_shock.rs
(public fns) and #[cfg(test)] modules (private helpers two_prod, dd_ln1p, ratio_above_mach0_total_pressure),
list equivalent mutants in docs/mutants/7-rayleigh-inverse-normal-shock.md, run cargo mutants and tools/gate.sh.
Reference values from tests/fixtures or exact maths only.

- started: reading code sites and the earlier mutants_6 test file.
- the 15 mutants are the 15 that row 6 listed as equivalent; cargo is not on PATH and a direct cargo call needs approval, so I use tools/gate.sh only.
- added a cfg(test) probe for line 368: gammas 0, 1/2, 3/4, 7/8 give exact dyadic Mach-0 limits; if p0.1 == 0 there, it kills `<` to `<=`. Running the gate.
