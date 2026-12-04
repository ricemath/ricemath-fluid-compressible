#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "each public function has Usage, Examples, See also (and Errors) rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py --self-test
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test

step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi

step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
elif have node; then
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi

step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi

step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-fluid-compressible-capi
mkdir -p target/capi

step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi

step "C library: header is valid C++11"
if command -v c++ >/dev/null 2>&1; then
  printf '#include "ricemath_fluid_compressible.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -
else
  echo "SKIPPED: c++ is not installed; C library header check"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_fluid_compressible_capi -lm -o target/capi/example-shared
  awk '
    $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.actual
  diff -u target/capi/example.expected target/capi/example.actual
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
  diff -u target/capi/example.expected target/capi/example-shared.actual
else
  echo "SKIPPED: cc is not installed; C library example"
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly checks"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly checks"
else
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-fluid-compressible-wasm
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_fluid_compressible_wasm.wasm target/wasm/ricemath_fluid_compressible_wasm.wasm
  node wasm/tests/check-types.mjs target/wasm/ricemath_fluid_compressible_wasm.wasm
  cargo run --offline --locked $J --quiet -p ricemath-fluid-compressible-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs target/wasm/ricemath_fluid_compressible_wasm.wasm < target/wasm/fixture_results.tsv
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly example"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly example"
else
  node wasm/js/example.mjs target/wasm/ricemath_fluid_compressible_wasm.wasm > target/wasm/example.actual
  awk '
    $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $*"; return 1; }
}

step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || exit 1
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt and goimports"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "race tests and benchmarks"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    os=${pair%/*}; arch=${pair#*/}
    (cd go && CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go build ./...)
    if [ "$pair" = linux/s390x ]; then
      (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
    fi
  done
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort; }

step "Perl: perl -c and podchecker (perl/)"
if ! command -v perl >/dev/null 2>&1; then
  echo "SKIPPED: perl is not installed; perl -c and podchecker"
else
  for f in $(perl_files); do
    if [[ "$f" == *.t ]] && ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
      echo "SKIPPED: Perl module Test2::V0 is not installed; perl -c $f"
    elif [[ "$f" != *Makefile.PL ]] && ! perl -MFFI::Platypus -e1 >/dev/null 2>&1; then
      echo "SKIPPED: Perl module FFI::Platypus is not installed; perl -c $f"
    else
      perl -Iperl/lib -c "$f"
    fi
  done
  if command -v podchecker >/dev/null 2>&1; then
    for f in $(perl_files | grep '\.pm$'); do
      out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
      case "$out" in *WARNING*|*ERROR*) printf '%s\n' "$out"; exit 1 ;; esac
    done
  else
    echo "SKIPPED: podchecker is not installed; podchecker"
  fi
fi

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if command -v perl >/dev/null 2>&1; then
  # A lint exception names a policy and a reason, in every case.
  if find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0 |
    xargs -0 -r grep -nE '##[[:space:]]*no[[:space:]]+critic' |
    grep -vE '##[[:space:]]*no[[:space:]]+critic[[:space:]]*\([A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]'; then
    echo "a '## no critic' line needs a named policy and ' -- ' reason"
    exit 1
  fi
fi
if have perlcritic; then
  perlcritic --profile perl/.perlcriticrc $(perl_files)
else
  echo "SKIPPED: perlcritic is not installed; perlcritic"
fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $(perl_files); do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
else
  echo "SKIPPED: perltidy is not installed; perltidy"
fi

step "Perl: tests under prove"
if ! command -v perl >/dev/null 2>&1; then
  echo "SKIPPED: perl is not installed; prove"
elif ! perl -MFFI::Platypus=2.00 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: Perl module FFI::Platypus 2.00 is not installed; prove"
elif ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: Perl module Test2::V0 is not installed; prove"
else
  cargo build --offline --locked $J --release -p ricemath-fluid-compressible-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-fluid-compressible-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so" RICEMATH_FLUID_COMPRESSIBLE_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
M_BAD=$( { grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^ ]' || true
  grep -rn 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\(mh_metric, "[^"]+", "[^"]+"\);' || true; } )
if [ -n "$M_BAD" ]; then echo "lint exception without a reason:"; echo "$M_BAD"; exit 1; fi
for t in mh_style mh_lint mh_metric; do
  if have "$t"; then
    if [ "$t" = mh_metric ]; then "$t" --ci matlab; else "$t" matlab; fi
  fi
done

step "MATLAB: MEX gateway C lint"
if ! have mkoctfile; then :
else
  M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  M_SYS="$(mkoctfile -p OCTINCLUDEDIR)"
  W="-Wall -Wextra -Wpedantic -Werror"
  gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$M_SYS"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -U__cplusplus $M_INC -I"$M_SYS" matlab/src/mex_core.c; fi
fi

step "MATLAB: mkoctfile --mex build and Octave tests"
if ! have octave || ! have mkoctfile; then :
else
  cargo build --offline --locked $J --release -p ricemath-fluid-compressible-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidcompressible_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-fluid-compressible-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_FLUID_COMPRESSIBLE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi


JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then
  echo "SKIPPED: excel/tools/addin.mjs is not present; functions-json"
elif have node; then
  node excel/tools/addin.mjs functions-json --check
fi

step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else
    echo "SKIPPED: @types/node is not installed; Excel test types"
  fi
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PY_EXCEL'
from pathlib import Path
import re
import sys

bad = False
for path in sorted(Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if re.search(r"\beslint-disable\b", line) and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+ -- \S.*", line
        ):
            print(f"{path}:{number}: lint exception needs a rule and ' -- <reason>'")
            bad = True
sys.exit(1 if bad else 0)
PY_EXCEL
if [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  echo "SKIPPED: typescript-eslint is not installed; Excel eslint"
elif have eslint; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
fi
if have prettier; then prettier --config excel/package.json --check excel; fi

step "Excel: manifest check"
if [ ! -f excel/manifest.xml ]; then
  echo "SKIPPED: excel/manifest.xml is not present; manifest check"
elif have node; then
  node excel/tools/addin.mjs check-manifest
fi

step "Excel: custom functions under Node over the wasm module"
if ! have node; then :
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; Excel tests"
else
  RICEMATH_FLUID_COMPRESSIBLE_WASM="$PWD/target/wasm/ricemath_fluid_compressible_wasm.wasm" RICEMATH_FLUID_COMPRESSIBLE_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
fi

step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then
  echo "SKIPPED: excel/tools/addin.mjs is not present; add-in build"
elif have node && have tsc; then
  node excel/tools/addin.mjs build target/excel/dist
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then
    echo "SKIPPED: $XLL_CC is not installed; XLL"; return 1
  elif ! rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET"; then
    echo "SKIPPED: Rust target $XLL_TARGET is not installed; XLL"; return 1
  fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_fluid_compressible_capi.a"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-compressible-capi
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-compressible-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  $XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_fluidcompressible.xll
  $XLL_CC $XLL_FLAGS -Wl,--export-all-symbols excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  XLL_SYS=$($XLL_CC -print-sysroot)
  XLL_SYS=${XLL_SYS:-/usr/x86_64-w64-mingw32}
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYS/include"
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi
step "XLL: UDF harness under wine"
if xll_ready && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-fluid-compressible-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidcompressible.xll target/xll/fixture_results.tsv tests/fixtures
fi

printf '\nGATE GREEN\n'
