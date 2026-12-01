# COMPRESSIBLE-RAYLEIGH-FLOW-INVERSE

Continue the existing inverse implementation. Review says `tools/gate.sh` exits 101 because replay tests fail (`pressure_replay_f64`, `total_pressure_replay_f64`, `total_pressure_replay_f32`, and one more).

Plan: read `src/rayleigh.rs`, `src/solve.rs`, and a working inverse (`fanno_inverse` or `isentropic_inverse`). Run `cargo test --offline --test rayleigh_inverse` to see which rows miss the fixture bound. Fix only `src/rayleigh_inverse.rs` (and tests if the route P cases are wrong). Do not touch fixtures, tools, or other modules.

Why: the stub method and the spec are already coded; the retained finding is numerical or range handling that the replay helper rejects.
