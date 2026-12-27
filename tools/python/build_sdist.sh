#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Build the Python source package: tools/python/build_sdist.sh <output folder>
#
# maturin adds the licence files of the root crate at the top of the archive, and the licence copies
# in python/ would be a second file with the same name. They are put aside during the build and put
# back at the end (also when the build fails).
set -euo pipefail
mkdir -p "$1"
out="$(cd "$1" && pwd)"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
aside="$(mktemp -d)"
restore() {
  for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
    if [ -f "$aside/$name" ]; then mv "$aside/$name" "$here/python/$name"; fi
  done
  rmdir "$aside"
}
trap restore EXIT
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -f "$here/python/$name" ]; then mv "$here/python/$name" "$aside/$name"; fi
done
if python3 -m maturin --version >/dev/null 2>&1; then
  (cd "$here/python" && python3 -m maturin sdist --out "$out")
else
  (cd "$here/python" && maturin sdist --out "$out")
fi
