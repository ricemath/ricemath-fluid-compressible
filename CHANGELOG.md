# Changelog

## Unreleased

- Repository seeded from the ricemath-cosmo seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, the branch enums
  `Regime` and `ShockBranch`, and the crate-internal bracketing solver of the inverse functions (no
  allocation).
- `isentropic_temperature_ratio`, `isentropic_pressure_ratio`, `isentropic_density_ratio` and
  `isentropic_area_ratio`, with unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 46 functions; fixtures for all of them with an mpmath oracle,
  an independent mpmath route and numpy or scipy values; fixture and spec checks in the gate.
