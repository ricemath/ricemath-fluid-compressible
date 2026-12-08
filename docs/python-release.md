# Release of the Python package pyrmathfluidcompressible

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v*` is pushed. It uses PyPI trusted publishing: there is no token and no secret.

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its
tag is `py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).

## Trusted publisher (once, before the first release)

On PyPI, add a trusted publisher to the project `pyrmathfluidcompressible` with these fields:

- PyPI project: `pyrmathfluidcompressible`
- Owner: `ricemath`
- Repository: `ricemath-fluid-compressible`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` (the tag must match it).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1` for version `0.1.1`.
4. The workflow builds the wheels, checks that the version equals the tag, and publishes the files in
   `dist` to PyPI. A tag `v*` (the Rust release) does not start this workflow.
