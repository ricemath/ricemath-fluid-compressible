# COMPRESSIBLE-ROOT-RE-EXPORTS-AND-VALIDATION-REPORT

Will re-export every public function of the named modules at the crate root (same style as `isentropic`), add `examples/validation_report.rs` that replays each function for f64 and f32 into deterministic JSON, commit `docs/validation-report.json`, and add one `cmp` step in `tools/gate.sh` after `cargo test`.

Why: the 0.1 release needs root re-exports (design point C11) and a measured report the gate compares. No other files; no fixture edits; no allocation in `src/`.

Next: read AGENTS.md, PLAN.md, `src/lib.rs`, `tools/gate.sh`, and the replay helper so the example matches existing test closures.
- 2026-12-01T06:00:11Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:01:11Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:02:11Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:03:11Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:04:11Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:05:12Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
- 2026-12-01T06:06:12Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: docs/worker-notes/demand-49583beb58fa44beb013b546ff0bf88c.md.
