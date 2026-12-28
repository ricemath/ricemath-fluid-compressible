#!/usr/bin/env bash
# PHP package gate: header declarations, syntax, tests and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

if ! php -r 'exit(version_compare(PHP_VERSION, "8.2.0", ">=") ? 0 : 1);'; then
  echo "PHP: version $(php -r 'echo PHP_VERSION;') is older than 8.2" >&2
  exit 1
fi
if ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
  echo 'PHP: extension_loaded("ffi") is false' >&2
  exit 1
fi

python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-fluid-compressible-capi
LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
mkdir -p target/php

# The replay files are tests/fixtures/values.tsv and values_f32.tsv, the same files as the
# Java step. No command of that step writes them, so nothing runs before the replay.
for file in $(find php/src php/tests -name '*.php' | sort); do
  php -l "$file" >/dev/null
done

for test in coverage errors loader replay page; do
  RICEMATH_FLUID_COMPRESSIBLE_LIB="$LIB" timeout 120 php -d ffi.enable=1 -d error_reporting=-1 \
    "php/tests/$test.php"
done
echo "PHP: gate passed"
