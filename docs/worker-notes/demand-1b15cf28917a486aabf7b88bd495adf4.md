# Worker notes: COMPRESSIBLE-PYPI-LINUX-WHEELS-BUILD-ON-GITHUB

- Plan: in .github/workflows/wheels.yml, remove the `cd ..` from before-script-linux.
- Use `cargo build --manifest-path ../Cargo.toml` and `cp ../target/...` so maturin's working directory (python/) stays put.
- Validate with actionlint (-shellcheck= -pyflakes=), then run tools/gate.sh.
- Docker proof attempted if the manylinux image is available offline; otherwise reported as not run.
