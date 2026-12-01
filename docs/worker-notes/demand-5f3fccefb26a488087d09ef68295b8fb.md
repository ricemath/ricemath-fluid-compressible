# COMPRESSIBLE-RAYLEIGH-FLOW-INVERSE

Continue the existing inverse implementation. Review says `tools/gate.sh` exits 101 because replay tests fail (`pressure_replay_f64`, `total_pressure_replay_f64`, `total_pressure_replay_f32`, and one more).

Plan: read `src/rayleigh.rs`, `src/solve.rs`, and a working inverse (`fanno_inverse` or `isentropic_inverse`). Run `cargo test --offline --test rayleigh_inverse` to see which rows miss the fixture bound. Fix only `src/rayleigh_inverse.rs` (and tests if the route P cases are wrong). Do not touch fixtures, tools, or other modules.

Why: the stub method and the spec are already coded; the retained finding is numerical or range handling that the replay helper rejects.

Replay: pressure fails where `gamma + 1` rounds above the exact sum (f64 gamma 5/3, f32 gamma 1.4). Total pressure fails where Mach-0 `p0/p0*` rounds across the exact limit, and where f32 supersonic growth hits an overflowing forward value before Mach 10. Next: exact endpoint tests (TwoSum, double-double Mach-0 limit) and a finite ceiling when the forward ratio overflows.
- 2026-12-01T05:07:53Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:08:53Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:09:53Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:10:53Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:11:53Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:12:53Z launcher: no commit for 60 s; 390 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:13:53Z launcher: no commit for 60 s; 450 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:14:54Z launcher: no commit for 60 s; 510 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:15:54Z launcher: no commit for 60 s; 570 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:16:54Z launcher: no commit for 60 s; 630 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:17:54Z launcher: no commit for 60 s; 690 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:18:54Z launcher: no commit for 60 s; 750 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:19:54Z launcher: no commit for 60 s; 810 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:20:54Z launcher: no commit for 60 s; 870 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:21:54Z launcher: no commit for 60 s; 930 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
- 2026-12-01T05:22:54Z launcher: no commit for 60 s; 990 s elapsed. Files changed so far: docs/worker-notes/demand-5f3fccefb26a488087d09ef68295b8fb.md.
