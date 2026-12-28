#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, XCTest tests, and the example of the page.
set -euo pipefail
here=${BASH_SOURCE[0]%/*}
[ "$here" != "${BASH_SOURCE[0]}" ] || here=.
cd "$here/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

fail() { echo "swift gate: $*" >&2; exit 1; }

echo "== Swift: the generated files equal the generator output"
python3 -I tools/gen_swift.py --check

echo "== Swift: the manifest has no unsafe flag"
if grep -q 'unsafeFlags' swift/Package.swift; then fail "swift/Package.swift uses unsafeFlags"; fi

echo "== Swift: C library, release build"
cargo build --release --offline --locked -p ricemath-fluid-compressible-capi
test -f target/release/libricemath_fluid_compressible_capi.so || fail "the C library was not built"

# The replay data is the set of files that the Java tests read: tests/fixtures/values.tsv,
# tests/fixtures/values_f32.tsv and tests/data/nozzle_reference.tsv. No command writes them.
mkdir -p target/swift
flags=(--package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")

echo "== Swift: XCTest tests"
swift test "${flags[@]}" 2>&1 | tee target/swift/test.log
count=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with .*/\1/p' target/swift/test.log | tail -n 1)
[ -n "$count" ] && [ "$count" -gt 0 ] || fail "no test was executed"
if grep -E 'warning:|error:|skipped|with [1-9][0-9]* failures' target/swift/test.log; then
  fail "the test log has a warning, an error, a skipped test or a failure"
fi
echo "Swift tests executed: $count"

echo "== Swift: the example of the page"
swift build "${flags[@]}" --product RiceMathFluidCompressibleExample
bin=$(swift build "${flags[@]}" --show-bin-path)
example=swift/Sources/RiceMathFluidCompressibleExample/main.swift
block() {
  awk -v marker="$1" '$0 == marker { on = 1; next }
    on && /^```/ { if (inside) exit; inside = 1; next }
    on && inside { print }' swift/README.md
}
block '<!-- example: source -->' > target/swift/example.page.swift
block '<!-- example: output -->' > target/swift/example.expected
test -s target/swift/example.page.swift || fail "the page has no example"
test -s target/swift/example.expected || fail "the page has no example output"
diff -u target/swift/example.page.swift "$example" || fail "the example of the page differs from the program"
"$bin/RiceMathFluidCompressibleExample" > target/swift/example.actual
diff -u target/swift/example.expected target/swift/example.actual || fail "the example output differs from the page"
echo "Swift gate: ok"
