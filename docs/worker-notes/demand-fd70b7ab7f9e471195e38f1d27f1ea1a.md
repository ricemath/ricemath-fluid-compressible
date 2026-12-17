# COMPRESSIBLE-X28-CONICAL-SHOCKS-TAYLOR-MACCOL-ADAPL

Intent: native Ada port and Perl FFI binding for the eleven x28 functions listed as built in docs/expansion/x28-conical-shocks-taylor-maccol.md (conical, shock polar, reflection, vibrational).

Why: the note says C and wasm exist and require Rust bit agreement; Ada is a native port (ada/ only) and Perl binds the C library (perl/ only). Tests must agree with Rust under the existing rule. Gate last line must be GATE GREEN.

Plan: read Ada/Perl layouts, C x28 header, and Rust solvers; add Ada modules plus tests; add Perl bindings plus tests; extend the expansion note; run the focused tests then tools/gate.sh.

Tried: the eleven functions are in the Rust crate and the C header. Ada is a native generic port; Perl binds C and must stay out of the main 50-name export list so the fixture replay still matches. Next: write the four Ada packages and perl/lib HighSpeed, then compare with target/wasm/x28_results.tsv.
- 2026-12-17T00:15:05Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-fd70b7ab7f9e471195e38f1d27f1ea1a.md.
- 2026-12-17T00:16:08Z launcher: no commit for 60 s; 154 s elapsed. Files changed so far: docs/worker-notes/demand-fd70b7ab7f9e471195e38f1d27f1ea1a.md.
- 2026-12-17T00:17:12Z launcher: no commit for 60 s; 217 s elapsed. Files changed so far: docs/worker-notes/demand-fd70b7ab7f9e471195e38f1d27f1ea1a.md.
- 2026-12-17T00:18:14Z launcher: no commit for 60 s; 279 s elapsed. Files changed so far: docs/worker-notes/demand-fd70b7ab7f9e471195e38f1d27f1ea1a.md.
- 2026-12-17T00:19:17Z launcher: no commit for 60 s; 342 s elapsed. Files changed so far: docs/worker-notes/demand-fd70b7ab7f9e471195e38f1d27f1ea1a.md.
- 2026-12-17T00:20:21Z launcher: no commit for 60 s; 406 s elapsed. Files changed so far: docs/worker-notes/demand-fd70b7ab7f9e471195e38f1d27f1ea1a.md.
- 2026-12-17T00:22:26Z launcher: no commit for 60 s; 532 s elapsed. Files changed so far: docs/worker-notes/demand-fd70b7ab7f9e471195e38f1d27f1ea1a.md.
- 2026-12-17T00:23:29Z launcher: no commit for 61 s; 594 s elapsed. Files changed so far: docs/worker-notes/demand-fd70b7ab7f9e471195e38f1d27f1ea1a.md.
- 2026-12-17T00:24:32Z launcher: no commit for 62 s; 657 s elapsed. Files changed so far: docs/worker-notes/demand-fd70b7ab7f9e471195e38f1d27f1ea1a.md.
