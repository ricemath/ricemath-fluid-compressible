# Worker notes: COMPRESSIBLE-PYPI-LINUX-WHEELS-BUILD-ON-GITHUB

- Plan: in .github/workflows/wheels.yml, remove the `cd ..` from before-script-linux.
- Use `cargo build --manifest-path ../Cargo.toml` and `cp ../target/...` so maturin's working directory (python/) stays put.
- Validate with actionlint (-shellcheck= -pyflakes=), then run tools/gate.sh.
- Docker proof attempted if the manylinux image is available offline; otherwise reported as not run.
- 2026-12-08T23:15:42Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-1b15cf28917a486aabf7b88bd495adf4.md.
- 2026-12-08T23:16:42Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-1b15cf28917a486aabf7b88bd495adf4.md.
- 2026-12-08T23:17:42Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-1b15cf28917a486aabf7b88bd495adf4.md.
