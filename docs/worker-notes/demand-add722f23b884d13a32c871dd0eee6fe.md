# Worker notes: COMPRESSIBLE-MUTANTS-7-RAYLEIGH-INVERSE-NORMAL-SHOCK-SOLVE

Plan: read the 15 missed-mutant sites, write tests in tests/mutants_7_rayleigh_inverse_normal_shock.rs
(public fns) and #[cfg(test)] modules (private helpers two_prod, dd_ln1p, ratio_above_mach0_total_pressure),
list equivalent mutants in docs/mutants/7-rayleigh-inverse-normal-shock.md, run cargo mutants and tools/gate.sh.
Reference values from tests/fixtures or exact maths only.

- started: reading code sites and the earlier mutants_6 test file.
