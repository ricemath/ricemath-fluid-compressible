# Release 0.1.0: owner checklist

Release 0.1.0 is prepared but not published. The owner performs the first publish.
The repository still has `publish = false`; no publish command or tag was run for this release row.

1. Remove `publish = false` from `Cargo.toml` when ready to publish.
2. Run `tools/gate.sh` and require its last line to be `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and review the package contents.
4. Run `cargo publish --dry-run` and review its result.
5. Run `cargo publish`.
6. Tag the published release `v0.1.0`.

## Package contents observed before publication

The list below is the stdout of `cargo package --offline --locked --list --allow-dirty`.
Recheck it after any owner changes to the package contents.

- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-d14830cabbb14fbbb9d52e08b765692a.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/fanno.yaml`
- `spec/fanno_inverse.yaml`
- `spec/isentropic.yaml`
- `spec/isentropic_inverse.yaml`
- `spec/normal_shock.yaml`
- `spec/normal_shock_inverse.yaml`
- `spec/oblique_shock.yaml`
- `spec/oblique_wave_angle.yaml`
- `spec/prandtl_meyer.yaml`
- `spec/rayleigh.yaml`
- `spec/rayleigh_inverse.yaml`
- `src/error.rs`
- `src/fanno.rs`
- `src/fanno_inverse.rs`
- `src/float.rs`
- `src/isentropic.rs`
- `src/isentropic_inverse.rs`
- `src/lib.rs`
- `src/normal_shock.rs`
- `src/normal_shock_inverse.rs`
- `src/oblique.rs`
- `src/oblique_wave.rs`
- `src/prandtl_meyer.rs`
- `src/rayleigh.rs`
- `src/rayleigh_inverse.rs`
- `src/regime.rs`
- `src/solve.rs`
- `tests/common/mod.rs`
- `tests/fanno.rs`
- `tests/fanno_inverse.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/isentropic.rs`
- `tests/isentropic_inverse.rs`
- `tests/normal_shock.rs`
- `tests/normal_shock_inverse.rs`
- `tests/oblique.rs`
- `tests/oblique_wave.rs`
- `tests/prandtl_meyer.rs`
- `tests/rayleigh.rs`
- `tests/rayleigh_inverse.rs`
- `tests/replay_guard.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

`tests/fixtures/` is included; `tools/` is included, as shown above.
The fixture directory occupies 1,862,515 bytes (about 1.9 MB) in this checkout.
The task estimate was about 0.7 MB; the owner decides whether to retain fixtures in the package.

## Open validation points

These points from PLAN.md, "Not measured or not done in the seed", remain open:

- Inverse tolerances (`k = 256`) have no float mirror of the solver; their scales account for root
  conditioning. The crate now passes the oracle fixtures, but this mirror measurement remains absent.
- No comparison with NACA Report 1135 tables or another gas-dynamics package has been made.
- MSRV 1.85 is declared and checked by clippy's compatibility lint, without a 1.85 toolchain build.
- There is no CI workflow file; adding one remains an owner step.
- Speed has not been measured.

The seed's missing implementations and unmet stub tolerances are resolved: all 50 functions now
have crate implementations and the gate checks their fixtures and the committed validation report.

For this release check, the gate passed host tests with `--no-default-features` and built the installed
`thumbv7em-none-eabihf` target. The seed's skipped target check is therefore resolved for this run.
Future runs can still skip it when the target is absent; the wider platform matrix remains later work.
