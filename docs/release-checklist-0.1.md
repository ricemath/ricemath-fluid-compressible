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

PACKAGE_LIST_PENDING

## Open validation points

These points from PLAN.md, "Not measured or not done in the seed", remain open:

- Inverse tolerances (`k = 256`) have no float mirror of the solver; their scales account for root
  conditioning. The crate now passes the oracle fixtures, but this mirror measurement remains absent.
- No comparison with NACA Report 1135 tables or another gas-dynamics package has been made.
- The embedded `no_std` target check depends on `thumbv7em-none-eabihf` being installed. The gate
  reports a skip when absent; host tests with `--no-default-features` cover host `no_std` mode.
- MSRV 1.85 is declared and checked by clippy's compatibility lint, without a 1.85 toolchain build.
- There is no CI workflow file; adding one remains an owner step.
- Speed has not been measured.

The seed's missing implementations and unmet stub tolerances are resolved: all 50 functions now
have crate implementations and the gate checks their fixtures and the committed validation report.
