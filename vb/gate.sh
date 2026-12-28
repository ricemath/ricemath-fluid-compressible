#!/usr/bin/env bash
# Visual Basic package: build with warnings as errors, tests, and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
command -v cargo >/dev/null 2>&1 || { echo "ERROR: Visual Basic: cargo is not installed"; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "ERROR: Visual Basic: python3 is not installed"; exit 1; }

echo "Visual Basic: the function table of the page is current"
python3 -I tools/gen_vb_page.py --check

echo "Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-compressible-capi
LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
[ -f "$LIB" ] || { echo "ERROR: Visual Basic: $LIB is missing"; exit 1; }

OUT=target/vb
rm -rf "$OUT/nosrc" "$OUT/example"
mkdir -p "$OUT/nosrc" "$OUT/example"
# The replay data is tests/fixtures/values.tsv and values_f32.tsv, the files that the C# test reads.
for f in tests/fixtures/values.tsv tests/fixtures/values_f32.tsv; do
  [ -f "$f" ] || { echo "ERROR: Visual Basic: $f is missing"; exit 1; }
done

echo "Visual Basic: example of the page"
python3 -I - "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path("vb/README.md").read_text()
code = re.search(r"```vb\n(.*?)```", text, re.DOTALL)
output = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.DOTALL)
if not code or not output:
    sys.exit("ERROR: Visual Basic: the page has no example or no output")
if code.group(1) != Path("vb/example/Program.vb").read_text():
    sys.exit("ERROR: Visual Basic: the example of the page differs from vb/example/Program.vb")
Path(sys.argv[1], "expected.txt").write_text(output.group(1))
PY

SRC="-p:RestoreSources=$PWD/$OUT/nosrc"
for project in vb/tests/RiceMath.FluidCompressible.Vb.Tests.vbproj vb/example/Example.vbproj; do
  echo "Visual Basic: restore and build $project"
  dotnet restore "$project" --nologo -v q "$SRC"
  dotnet build "$project" -c Release --no-restore --nologo -v q -warnaserror
done

export RICEMATH_FLUID_COMPRESSIBLE_LIB="$LIB"
echo "Visual Basic: tests"
timeout 120 dotnet "$OUT/bin/RiceMath.FluidCompressible.Vb.Tests/Release/net10.0/RiceMath.FluidCompressible.Vb.Tests.dll"
echo "Visual Basic: run the example"
timeout 60 dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt" || { echo "ERROR: Visual Basic: the output of the example differs from the page"; exit 1; }
echo "Visual Basic: gate ok"
