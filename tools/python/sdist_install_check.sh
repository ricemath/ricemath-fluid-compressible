#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Install the Python source package with no built C library and replay the fixtures on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail
if [ "$#" -ne 2 ]; then
  echo "usage: sdist_install_check.sh <folder with the .tar.gz> <results file>" >&2
  exit 2
fi
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
folder="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
shopt -s nullglob
archives=("$folder"/*.tar.gz)
if [ "${#archives[@]}" -ne 1 ]; then
  echo "sdist check: expected one .tar.gz in $folder, found ${#archives[@]}" >&2
  exit 1
fi
archive="${archives[0]}"
unset RICEMATH_FLUID_COMPRESSIBLE_LIB PYTHONPATH
work="$(mktemp -d)"
cleanup() { python3 -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$work"; }
trap cleanup EXIT
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
if [ -x "$work/venv/Scripts/python.exe" ]; then py="$work/venv/Scripts/python.exe"; fi
if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  # maturin is a program and no Python module: build the wheel from the unpacked archive.
  mkdir "$work/src" "$work/wheel"
  tar xzf "$archive" -C "$work/src"
  # The package leaves out vendor/ (the patch of ricemath-core points into it until version 0.1.3
  # is published), so the checked copy is put back into the unpacked tree for this offline build.
  for tree in "$work/src"/*; do
    mkdir -p "$tree/vendor/generated"
    cp -R "$here/vendor/generated/num-core" "$tree/vendor/generated/num-core"
  done
  (cd "$work/src"/* && maturin build --release --offline -o "$work/wheel")
  "$py" -m pip install --quiet --no-deps --no-index "$work/wheel"/*.whl
fi
site="$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
if [ -e "$site/pyrmathfluidcompressible/_lib" ]; then
  echo "sdist check: _lib/ exists in the install" >&2
  exit 1
fi
mkdir "$work/run"
cd "$work/run"
"$py" - <<'PY'
import importlib.util
import pathlib
import pyrmathfluidcompressible as p
from pyrmathfluidcompressible import _native
spec = importlib.util.find_spec("pyrmathfluidcompressible._native_pyo3")
assert spec is not None and spec.origin, "no module file"
# The other places of the loader hold no library, so the module file must serve.
assert not _native._bundled_path().is_file()
assert not _native._default_path().is_file()
_native.load()
print("ctypes layer loaded", pathlib.Path(spec.origin).name, "backend", p._backend)
PY
RICEMATH_FLUID_COMPRESSIBLE_RESULTS="$results" PYRMATHFLUIDCOMPRESSIBLE_REQUIRE_PYO3=1 \
  "$py" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. \
  "$here/python/tests/test_replay.py"
