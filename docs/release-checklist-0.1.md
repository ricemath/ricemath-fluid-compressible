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

## crates.io package

The gate step `crates.io package: file list and size` printed:

    crates.io package: 48 files, archive 445738 bytes

Extra paths in the `include` list of `Cargo.toml` (tuple `EXTRA` of the gate step): none.

Files left out of the package by `!` entries at the end of `include` (they test the repository, not
the functions of the crate, and do not pass in the packed copy):

- `tests/doc_examples.rs`: reads the guide pages under `docs/` and the link targets of `README.md`
  (`capi/`, `wasm/`, `spec/`, `PLAN.md`), which are not in the package.
- `tests/oracle_density.rs`: runs `python3` on `tools/oracle/`, which is not in the package.
- `tests/sverif.rs`: reads `Cargo.toml` as written in the repository; cargo rewrites `Cargo.toml` in
  the package, so `manifest_has_only_libm` fails. It also reads repository documents.
- `tests/sverif/**`: data that only `tests/sverif.rs` reads.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io: crate settings of `ricemath-fluid-compressible`, Trusted Publishing: add GitHub
   repository `ricemath/ricemath-fluid-compressible-rust`, workflow `release.yml`, environment
   `crates-io`.
2. GitHub: repository settings, Environments: add environment `crates-io` with required reviewers.
3. Later versions: set `version` in `Cargo.toml`, merge, and push the tag `v<version>`. The workflow
   `.github/workflows/release.yml` runs the gate, checks the tag, and publishes only a version that is
   not on crates.io.

Proof, run once (2026-12-07):

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s``
- `cargo test --offline --no-fail-fast` in a copy of `package/ricemath-fluid-compressible-0.1.0/`
  in a new temporary folder outside the repository: exit status 0, last line
  ``all doctests ran in 0.65s; merged doctests compilation took 0.59s``. No test failed.
- The temporary folder was removed after the run.
