# Platforms

## Release CI: how to run

The `release-ci` workflow runs only on a pushed version tag matching `v*` or a
manual start. To start it by hand, use the Actions page or run:

```sh
gh workflow run release-ci.yml --ref <branch>
```

It does not run on branch pushes or pull requests. The local `tools/gate.sh`
remains the check for every change.

- `gate` runs `tools/gate.sh` on `ubuntu-latest` with stable Rust, clippy,
  rustfmt, the thumbv7em and wasm32 targets, and Node.js 22. It checks that the
  final output line is `GATE GREEN`. Optional tools retain the gate’s own
  `SKIPPED` paths; the workflow installs no additional gate tools.
- `native` runs release workspace tests on `macos-latest` (Apple arm64),
  `windows-latest` (x86_64 MSVC), and `ubuntu-24.04-arm` (Linux aarch64).
  When `capi/tests/smoke.c` exists, it also builds the C static library and runs
  the C smoke test with the native C compiler on each runner. These steps skip
  until the C API is present.
- `emulated` uses cross-rs with QEMU user emulation inside its Docker images on
  `ubuntu-latest` for `s390x-unknown-linux-gnu` (big-endian) and
  `riscv64gc-unknown-linux-gnu`. It runs the root crate’s release tests,
  including the full fixture replay with the spec tolerances.

Runner minutes for macOS, Windows, and arm runners count against the account in
a private repository. No job publishes a package or creates a release.

The result table of each run is added to this page by hand after the run.
