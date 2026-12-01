# COMPRESSIBLE-ROOT-RE-EXPORTS-AND-VALIDATION-REPORT

Will re-export every public function of the named modules at the crate root (same style as `isentropic`), add `examples/validation_report.rs` that replays each function for f64 and f32 into deterministic JSON, commit `docs/validation-report.json`, and add one `cmp` step in `tools/gate.sh` after `cargo test`.

Why: the 0.1 release needs root re-exports (design point C11) and a measured report the gate compares. No other files; no fixture edits; no allocation in `src/`.

Next: read AGENTS.md, PLAN.md, `src/lib.rs`, `tools/gate.sh`, and the replay helper so the example matches existing test closures.
Read the replay helper and the 50 `pub fn` signatures. Report order follows `pub mod` order in `src/lib.rs`, then source order in each module, f64 then f32. Closures match the test files. JSON is one array, one object per line, keys name, type, rows, error_rows, x_rows, worst with `{:.3e}`.
Writing `src/lib.rs` re-exports, `examples/validation_report.rs`, and the `cmp` step in `tools/gate.sh`.
The example compiled after the replay macro accepted `_` as `tt` (a macro `ident` rejects `_`). `tests/common/mod.rs` included with no change. Next: run the example to write `docs/validation-report.json`.
First run wrote 100 JSON entries (50 functions, f64 then f32). Clippy is clean. Shortened the example so the row stays under 400 added lines. Next: confirm the short example writes the same bytes, run the doc test, try the gate `cmp` failure, then `tools/gate.sh`.
The short example matched `docs/validation-report.json` byte for byte. `cargo test --doc` passed (52 tests). Added lines versus the base: 368, under the 400-line limit.
Commit-message note: changed `worst` of `fanno_temperature_ratio` for f64 from `1.221e0` to `1.222e0`. `cmp target/validation-report.json docs/validation-report.json` failed: differ at byte 101, line 2, exit 1. Restored the file; `cmp` then exited 0. `tests/common/` needed no change.
Next: `tools/gate.sh` for GATE GREEN. About to spend the remaining time on that gate.
`tools/gate.sh` exited 0. Last line: GATE GREEN. The report step compared `target/validation-report.json` with `docs/validation-report.json` and matched. Doc tests include the new root re-export example (`src/lib.rs` line 30). Done.
- 2026-12-01T06:00:11Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:01:11Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:02:11Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:03:11Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:04:11Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:05:12Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:06:12Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:09:42Z launcher: no commit for 60 s; 661 s elapsed. Files changed so far: docs/validation-report.json, docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md, examples/validation_report.rs, src/lib.rs, tools/gate.sh.
- 2026-12-01T06:12:44Z launcher: no commit for 60 s; 842 s elapsed. Files changed so far: docs/validation-report.json, docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md, examples/validation_report.rs, src/lib.rs, tools/gate.sh.
