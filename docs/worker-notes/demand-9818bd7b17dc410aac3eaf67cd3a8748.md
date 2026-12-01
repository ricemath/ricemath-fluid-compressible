# Worker notes
- Plan: write capi/include/ricemath_fluid_compressible.h from capi/src/lib.rs, capi/tests/smoke.c, add 3 steps to tools/gate.sh.
- Then try int64_t status once (smoke must fail), run gate, commit.
- Wrote header, smoke.c, gate steps; trimmed to stay within the 400-line limit.
- A piped gate command and a direct cc compile needed approval; neither was retried. Used plain tools/gate.sh.
- int64_t try: gate exited 1 in the "C lint v1" step (it runs smoke.c first, output discarded); the named smoke step and its layout line were not observed.
- Correct header restored; gate GREEN, 131 checks. Committing. Done.
