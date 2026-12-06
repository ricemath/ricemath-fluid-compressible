KEY_TAIL: SVERIF-FIX-1-EDGE-AND-PROPERTY-TESTS
TITLE: Compressible SVERIF fix 1: tests for the statements of docs/sverif/dod.md that SVERIF-2 skipped (F1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B): D3.1 to D3.4 to D3.13, D3.15, D3.16, D4.2, D4.4 to D4.6 and D4.8 to D4.19 lack complete tests. No ignored test turns on. Add the tests to tests/sverif.rs (the files it may change: tests/sverif.rs and tests/sverif/generated/fresh_points.tsv, made by tools/sverif/fresh_points.py): range-end and adjacent-value checks, bit-pattern checks (zero, subnormal, smallest normal, largest finite), the conservation and monotonic properties, and the gamma-to-1 limit, with the bounds of PLAN.md C9. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each floating argument at NaN, infinities, negative values, +0, -0, the smallest subnormal, the smallest normal and the largest finite value, when the function is called at f32 and f64, then argument validation order holds and the result equals the oracle class (value, NoValue or InvalidInput with its name) in tests/sverif.rs.
2. Given each range end of D3.4 to D3.13 and the next representable value on each side, when the function is called, then the result is a value or the error named in dod.md.
3. Given fresh Mach sequences on both sides of Mach 1, when the properties of D4.4, D4.5, D4.8 to D4.19 are evaluated, then every identity and monotonic claim holds within the propagated C9 bound.
