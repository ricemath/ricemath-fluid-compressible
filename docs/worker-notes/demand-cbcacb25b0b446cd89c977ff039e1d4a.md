I will inspect the repo plan, existing number-form lists, and gate wiring.
I will fill incomplete list cells, add the focused public API/tool test, and update user docs via their source if generated.
I will run focused generator, Rust, and lint checks; the full gate exceeds this session budget.
Generated the batch number-form list and joined the index; both README and function page now explain the forms and exactness.
Added the Rust tool behavior and exact integer tests; next I’m checking generated metadata and compiling the packaged test.
The workspace and packaged number_forms test both pass (2 tests each); generator completeness, fmt, clippy, lint baseline and page checks pass.
I confirmed the joined list includes all 20 modules and the gate part uses --check --complete; the full gate is intentionally deferred per session limit.
Final review: no whitespace errors; finishing with the focused test evidence and full-gate limitation.
