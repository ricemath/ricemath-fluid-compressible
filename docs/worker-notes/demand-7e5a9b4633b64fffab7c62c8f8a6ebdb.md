I will make the gate fail immediately for missing prerequisites and make CI run that gate.
I will first add isolated Node regression tests, then update only the authorized gate and workflow paths.
I will preserve repository-file guards, pin workflow actions, and run focused tests and the full gate.
Added isolated prerequisite and action-pin regression tests; confirmed they fail against the original gate before implementation.
All 47 focused regression cases pass after adding fail-fast prerequisites and removing tool/target skip paths. CI now installs prerequisites and invokes the gate directly; repository-file guards remain.
The full gate fails correctly at preflight because x86_64-pc-windows-gnu is absent. No tools or targets were installed outside the checkout; reviewing the remaining diff and strengthening workflow checks next.
Expanded to 50 passing Node tests, including actual workflow wiring, subpath pins, short-hash rejection, and an absent workflows directory. Fixture integrity and repository lint-policy checks also pass.
Preserved file guards: no C files, no JavaScript files, wasm/js JavaScript presence, capi/tests/smoke.c, excel/tools/addin.mjs, and excel/manifest.xml; only their tool guards were removed.
Finished implementation and review: 50 Node tests pass; shell syntax, fixture integrity, lint-policy self-tests, and diff whitespace pass. Full gate cannot reach GATE GREEN because the installed targets omit x86_64-pc-windows-gnu; CI setup installs it.
