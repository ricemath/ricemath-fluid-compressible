#!/usr/bin/env bash
# Kotlin package: generated files, build, tests and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in java javac python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: Kotlin: $tool is not installed"; exit 1; }
done
KOTLINC="$(readlink -f "$(command -v kotlinc)")"
STDLIB="$(dirname "$KOTLINC")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "ERROR: Kotlin: kotlin-stdlib.jar is not in $(dirname "$KOTLINC")/../lib"; exit 1; }
STDLIB="$(readlink -f "$STDLIB")"

echo "Kotlin: generated files are current"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-compressible-capi
LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
[ -f "$LIB" ] || { echo "ERROR: Kotlin: $LIB is missing"; exit 1; }

OUT=target/kotlin
rm -rf "$OUT/java" "$OUT/classes" "$OUT/test" "$OUT/example"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/test" "$OUT/example"
echo "Kotlin: compile Java and Kotlin"
javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/fluidcompressible/*.java
# shellcheck disable=SC2046
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" $(find kotlin/src/main/kotlin -name '*.kt')
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/test" kotlin/src/test/kotlin/TestMain.kt

run() {
  timeout 120 java --enable-native-access=ALL-UNNAMED \
    -Dricemath.fluid-compressible.lib="$LIB" "$@"
}
for name in coverage replay errors page; do
  echo "Kotlin: test $name"
  run -cp "$OUT/java:$OUT/classes:$OUT/test:$STDLIB" TestMainKt "$name"
done

echo "Kotlin: example of the page"
python3 -I - "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path("kotlin/README.md").read_text()
code = re.search(r"```kotlin\n(.*?)```", text, re.DOTALL)
output = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.DOTALL)
if not code or not output:
    sys.exit("ERROR: Kotlin: the page has no example or no output")
Path(sys.argv[1], "Example.kt").write_text(code.group(1))
Path(sys.argv[1], "expected.txt").write_text(output.group(1))
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/example" "$OUT/example/Example.kt"
run -cp "$OUT/java:$OUT/classes:$OUT/example:$STDLIB" ExampleKt > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt" || { echo "ERROR: Kotlin: the output of the example differs from the page"; exit 1; }
echo "Kotlin: gate ok"
