#!/usr/bin/env bash
# Copy the licence files of the repository root into python/ before `maturin build`.
# Each wheel carries them through `license-files`; maturin does not fail when one is missing,
# so this script stops first. Run it from the repository root.
set -euo pipefail
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$f" ]; then
    echo "stage_licences: $f is missing in the repository root" >&2
    exit 1
  fi
done
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
