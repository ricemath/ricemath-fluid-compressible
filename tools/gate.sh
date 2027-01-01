#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker \
  prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
# Release CI pins 1.100.1. That install can hold the targets when the active one does not.
listed=$(rustup +1.100.1 target list --installed 2>/dev/null || true)
case $'\n'"$listed"$'\n' in
  *$'\n'x86_64-pc-windows-gnu$'\n'*)
    listed=$(rustup target list --installed 2>/dev/null || true)
    case $'\n'"$listed"$'\n' in
      *$'\n'x86_64-pc-windows-gnu$'\n'*) ;;
      *) export RUSTUP_TOOLCHAIN=1.100.1 ;;
    esac
    ;;
esac
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
for tool in eslint prettier; do require_tool "$tool"; done
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required Office.js package $package is missing"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JS_PINS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
let bad = false;
for (const file of existsSync(folder) ? readdirSync(folder).filter((f) => f.endsWith('.yml')) : []) {
  const lines = readFileSync(`${folder}/${file}`, 'utf8').split('\n');
  lines.forEach((line, index) => {
    if (/^\s*(?:-\s*)?uses:/.test(line) &&
        !/^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
      console.error(`${folder}/${file}:${index + 1}: action must use a full commit hash and tag comment`);
      bad = true;
    }
  });
}
if (bad) process.exit(1);
JS_PINS

step "workflow runners: no retired macOS runner in .github/workflows (standard-library check)"
python3 -I <<'PY_RUNNERS'
import re
import sys
from pathlib import Path

# GitHub retired macos-13 and macos-14: a job on them never starts or stops at once.
RETIRED = re.compile(r"\bmacos-1[34]\b")


def retired_runner_errors(name, text):
    errors = []
    for number, line in enumerate(text.split("\n"), 1):
        for match in RETIRED.finditer(line):
            errors.append(f"{name}:{number}: retired runner {match[0]}; use macos-15-intel or macos-15")
    return errors


def runner_self_test():
    if retired_runner_errors("good.yml", "  - os: macos-15-intel\n  - os: macos-15\n"):
        raise AssertionError("current macOS runners rejected")
    for runner in ("macos-13", "macos-14"):
        if not retired_runner_errors("bad.yml", f"  - os: {runner}\n"):
            raise AssertionError(f"{runner} accepted")


runner_self_test()
errors = []
for path in sorted(p for p in Path(".github/workflows").rglob("*") if p.is_file()):
    errors += retired_runner_errors(str(path), path.read_text(encoding="utf-8"))
if errors:
    sys.exit("workflow runners: " + "; ".join(errors))
print("workflow runners: no retired macOS runner")
PY_RUNNERS

step "workflow lines: valid one-line run/name values and no uses+run/shell steps"
python3 -I tools/check_workflow_lines.py

step "Python wheels workflow: py-v* publish job with trusted publishing (standard-library check)"
python3 -I <<'PY_WHEELS'
import re
import sys
from pathlib import Path

PIN = re.compile(r"^\s*(?:-\s*)?uses: [\w.-]+/[\w.-]+(?:/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$")


def wheels_errors(text):
    errors = []
    lines = text.split("\n")
    # Triggers: py-v* and workflow_dispatch only; no v* tag trigger.
    if not re.search(r'^\s*-\s*"py-v\*"\s*$', text, re.MULTILINE):
        errors.append('the trigger must be the tag "py-v*"')
    if re.search(r'^\s*-\s*["\']?v\*["\']?\s*$', text, re.MULTILINE):
        errors.append('a "v*" tag trigger must not start the wheels workflow')
    if not re.search(r"^  workflow_dispatch:", text, re.MULTILINE):
        errors.append("workflow_dispatch must stay")
    # Every uses line is pinned to a full commit hash with a version comment.
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s*(?:-\s*)?uses:", line) and not PIN.match(line):
            errors.append(f"line {number}: action must use a full commit hash and version comment")
    parts = re.split(r"^  publish:\s*$", text, maxsplit=1, flags=re.MULTILINE)
    if len(parts) != 2:
        return errors + ["the job publish is missing"]
    top, publish = parts
    publish = re.split(r"^  \S[^\n]*:\s*$", publish, maxsplit=1, flags=re.MULTILINE)[0]
    if not re.search(r"^    needs: .*\bwheels\b", publish, re.MULTILINE):
        errors.append("publish must need the build job")
    if not re.search(r"^    if: startsWith\(github\.ref, 'refs/tags/py-v'\)", publish, re.MULTILINE):
        errors.append("publish must run only for refs/tags/py-v")
    if not re.search(r"^      name: pypi\s*$", publish, re.MULTILINE):
        errors.append("publish must use environment pypi")
    if not re.search(r"^      url: https://pypi\.org/p/pyrmathfluidcompressible\s*$", publish, re.MULTILINE):
        errors.append("the environment url must name pyrmathfluidcompressible")
    if not re.search(r"^      id-token: write\s*$", publish, re.MULTILINE):
        errors.append("publish needs id-token: write")
    if len(re.findall(r"id-token: write", text)) != 1:
        errors.append("only the publish job may set id-token: write")
    if "id-token: write" in top:
        errors.append("id-token: write must not be in the top-level permissions")
    if "pyproject.toml" not in publish or "py-v" not in publish:
        errors.append("publish must check the version against the tag")
    if not re.search(r"^\s*-?\s*uses: pypa/gh-action-pypi-publish@[0-9a-f]{40} # v", publish, re.MULTILINE):
        errors.append("publish must publish with pinned pypa/gh-action-pypi-publish")
    if "packages-dir: dist" not in publish:
        errors.append("publish must set packages-dir: dist")
    return errors


def wheels_self_test(good):
    if wheels_errors(good):
        raise AssertionError(f"valid wheels.yml rejected: {wheels_errors(good)}")
    without_publish = good.split("\n  publish:", 1)[0] + "\n"
    if not wheels_errors(without_publish):
        raise AssertionError("wheels.yml without publish accepted")
    unpinned = good.replace("pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086", "pypa/gh-action-pypi-publish@v1.14.3", 1)
    if not wheels_errors(unpinned):
        raise AssertionError("unpinned action accepted")


try:
    good = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
    wheels_self_test(good)
    errors = wheels_errors(good)
    if errors:
        sys.exit("wheels workflow: " + "; ".join(errors))
except (OSError, AssertionError) as error:
    sys.exit(f"wheels workflow: {error}")
print("wheels workflow: py-v* trigger, publish job, pinned actions")
PY_WHEELS

step "npm workflow: publish only on npm-v tags from environment npm, manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "Ada uncertainty coverage check: self-test on temporary inputs"
python3 -I tools/check_ada_uncertain_coverage.py --self-test

step "Ada uncertainty coverage check: every C function with a _u or _propagate form has an Ada form"
python3 -I tools/check_ada_uncertain_coverage.py

step "Nozzle coverage check: every nozzle function of the C header is in ada/ and in wasm/js/"
python3 -I tools/check_nozzle_coverage.py --self-test
python3 -I tools/check_nozzle_coverage.py

step "scope page: each In scope function has a C _u or _propagate form"
python3 -I tools/check_scope_c_forms.py

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "action pins: no bad pypi pin, every uses sha is 40 hex"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "release files: CITATION.cff and .zenodo.json"
python3 -I <<'PY_RELEASE'
import json
import re
import sys
from pathlib import Path


def require(condition, message):
    if not condition:
        raise ValueError(message)


def citation_value(text, key):
    # The repository uses one-line YAML scalars for these required fields.
    values = re.findall(rf"^{re.escape(key)}:[ \t]*(.*)$", text, re.MULTILINE)
    require(len(values) == 1, f"CITATION.cff must contain exactly one {key}")
    value = values[0].strip()
    if value.startswith('"'):
        value = json.loads(value)
    require(isinstance(value, str) and bool(value), f"CITATION.cff needs a nonempty {key}")
    return value


try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    require(citation_value(citation, "cff-version") == "1.2.0", "invalid cff-version")
    title = citation_value(citation, "title")
    require(citation_value(citation, "license") == "MIT OR Apache-2.0", "invalid citation license")
    for match in re.finditer(
        r'^\s*(?:-\s*)?(orcid|doi|date-released):[ \t]*(.*)$', citation, re.MULTILINE
    ):
        require(match[2].strip() == '""', f"CITATION.cff {match[1]} must be absent or an empty string")
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    require(zenodo["title"] == title, "release titles must match")
    require(zenodo["license"] == "MIT OR Apache-2.0", "invalid Zenodo license")
    for key in ("doi", "publication_date"):
        require(zenodo[key] == "", f".zenodo.json {key} must be an empty string")
    require(isinstance(zenodo["creators"], list) and bool(zenodo["creators"]), "Zenodo needs creators")
    for creator in zenodo["creators"]:
        require(creator["orcid"] == "", "creator orcid must be an empty string")
except (OSError, ValueError, KeyError, TypeError) as error:
    sys.exit(f"release files: {error}")
PY_RELEASE

step "crates.io package: file list and size"
python3 -I <<'PY_PACKAGE'
import os
import subprocess
import sys
import tarfile
import tempfile

FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# Extra paths of the Cargo.toml include list that tests read; a path ending in "/" is a folder.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def allowed(path):
    if path in FILES or path.startswith(FOLDERS):
        return True
    return any(path.startswith(e) if e.endswith("/") else path == e for e in EXTRA)


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    sys.exit(f"crates.io package: cargo package --list failed:\n{run.stderr}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        sys.exit(f"crates.io package: path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        sys.exit(f"crates.io package: required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    sys.exit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY_PACKAGE

step "crates.io package: unpack it and run its tests as a user gets them"
python3 -I - "$PWD" <<'PY_PACKAGE_TEST'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = sys.argv[1]
name = "ricemath-fluid-compressible"
# ricemath-core 0.1.3 is not on crates.io yet: cargo ignores the manifest [patch] when it packages
# and when it tests the unpacked folder, so give the checked copy as a config patch to both.
patch = ["--config", f'patch.crates-io.ricemath-core.path="{os.path.join(repo, "vendor", "generated", "num-core")}"']
run = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline", *patch],
    capture_output=True, text=True, check=False, cwd=repo,
)
if run.returncode != 0:
    sys.exit(f"package test: cargo package failed:\n{run.stderr}")
crates = glob.glob(os.path.join(repo, "target", "package", f"{name}-*.crate"))
if len(crates) != 1:
    sys.exit(f"package test: expected exactly one .crate file, found {len(crates)}")
work = tempfile.mkdtemp(prefix="package-test-")
try:
    real = {}
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found is None:
            if tool in ("cargo", "rustc", "cc"):
                sys.exit(f"package test: {tool} is missing")
            continue
        real[tool] = found
    bin_dir = os.path.join(work, "bin")
    os.mkdir(bin_dir)
    for tool, found in real.items():
        os.symlink(found, os.path.join(bin_dir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bin_dir, tool)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(f'#!/bin/sh\necho "{tool}: not available in the package test" >&2\nexit 127\n')
        os.chmod(path, 0o755)
    unpack = os.path.join(work, "unpacked")
    os.mkdir(unpack)
    with tarfile.open(crates[0]) as tar:
        tar.extractall(unpack, filter="data")
    folders = os.listdir(unpack)
    if len(folders) != 1:
        sys.exit("package test: the package has not exactly one top folder")
    env = dict(os.environ)
    env["PATH"] = bin_dir
    env["CARGO_TARGET_DIR"] = os.path.join(repo, "target", "package-test")
    # Each run unpacks into a new folder, and the test binaries keep the path of that folder
    # (CARGO_MANIFEST_DIR). A binary of an older run would read files of a folder that is gone.
    shutil.rmtree(env["CARGO_TARGET_DIR"], ignore_errors=True)
    result = subprocess.run(
        ["cargo", "test", "--offline", *patch], cwd=os.path.join(unpack, folders[0]),
        env=env, capture_output=True, text=True, check=False,
    )
    output = result.stdout + result.stderr
    if result.returncode != 0:
        print(output)
        sys.exit("package test: cargo test failed in the unpacked package")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", output))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        sys.exit("package test: no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY_PACKAGE_TEST

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "compiled package licence texts match Cargo dependencies"
python3 -I tools/third_party_notices.py --check
python3 -I tools/check_notice_copies.py

step "user pages: plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "source register (bibliography)"
python3 -I tests/bibliography/test_check.py
python3 -I tools/bibliography.py --check

step "user text: no plan row, no task name in user pages, citations or doc comments (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "each public function has Usage, Examples, See also (and Errors) rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py --self-test
python3 -I tools/lint/check_fn_docs.py

step "checked copy of the shared number crate matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test

step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi

step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi

step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)

step "Python: every public name has a complete type (pyright --verifytypes)"
if ! command -v pyright >/dev/null 2>&1; then
  fail "pyright is not installed; the type completeness step of the Python package cannot run"
fi
PYTHONPATH=python pyright --verifytypes pyrmathfluidcompressible --ignoreexternal

step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "batch benchmark document and README checks"
cargo test --offline --locked $J --bench batch

step "AVX2 feature lint and tests, detected and forced scalar"
cargo clippy --offline --locked $J --workspace --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --workspace --features simd
RICEMATH_COMPRESSIBLE_FORCE_SCALAR=1 cargo test --offline --locked $J --test batch --features simd
cargo test --offline --locked $J --no-default-features --features simd

step "NEON feature lint and batch tests under qemu-aarch64"
A64=aarch64-unknown-linux-gnu
if command -v qemu-aarch64 >/dev/null 2>&1 && command -v aarch64-linux-gnu-gcc >/dev/null 2>&1 \
  && rustup target list --installed 2>/dev/null | grep -qx "$A64"; then
  cargo clippy --offline --locked $J --target "$A64" --lib --features simd -- -D warnings
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
    cargo test --offline --locked $J --target "$A64" --test batch --features simd
else
  echo "SKIPPED: qemu-aarch64, aarch64-linux-gnu-gcc or target $A64 is missing; NEON steps"
fi

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "guide numbers-with-an-uncertainty.md: run each example, output as on the page"
mkdir -p target/guide
cargo build --offline --locked $J --release -p ricemath-fluid-compressible-capi
cargo run --offline --locked $J --example uncertain_guide > target/guide/rust.actual
awk '
  $0 == "<!-- expected output of examples/uncertain_guide.rs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/guide/numbers-with-an-uncertainty.md > target/guide/rust.expected
test -s target/guide/rust.expected
diff -u target/guide/rust.expected target/guide/rust.actual
awk '$0 == "```rust" { block = 1; next } block && $0 == "```" { exit } block { print }' \
  docs/guide/numbers-with-an-uncertainty.md | diff -u <(sed '1,2d' examples/uncertain_guide.rs) -
awk '$0 == "```python" { block = 1; next } block && $0 == "```" { exit } block { print }' \
  docs/guide/numbers-with-an-uncertainty.md > target/guide/python_example.py
RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  PYTHONPATH=python python3 target/guide/python_example.py > target/guide/python.actual
awk '
  $0 == "<!-- expected output of the Python example of numbers-with-an-uncertainty.md -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/guide/numbers-with-an-uncertainty.md > target/guide/python.expected
test -s target/guide/python.expected
diff -u target/guide/python.expected target/guide/python.actual

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-fluid-compressible-capi
mkdir -p target/capi

step "C library: header equals exports"
python3 -I tools/check_c_exports.py target/release/libricemath_fluid_compressible_capi.a capi/include/ricemath_fluid_compressible.h capi/include/ricemath_fluid_compressible_uncertain.h capi/include/ricemath_fluid_compressible_uncertain_calls.h capi/include/ricemath_fluid_compressible_x28.h capi/include/ricemath_fluid_compressible_pipe_flow.h capi/include/ricemath_fluid_compressible_uncertain_x28.h capi/include/ricemath_fluid_compressible_nozzle_pipeline.h
python3 -I tools/test_check_c_exports.py

step "Java: release 22, lint, header coverage, fixture replay, threads and user example"
for tool in java javac javadoc jar; do require_tool "$tool"; done
mkdir -p target/java/classes target/java/javadoc
javac --release 22 -Xlint:all -Werror -d target/java/classes \
  java/src/main/java/com/ricemath/fluidcompressible/*.java \
  java/src/test/java/com/ricemath/fluidcompressible/*.java
javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java/javadoc \
  java/src/main/java/com/ricemath/fluidcompressible/*.java
timeout 60 java --enable-native-access=ALL-UNNAMED \
  -Dricemath.fluid-compressible.lib="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  -cp target/java/classes com.ricemath.fluidcompressible.BindingTest
timeout 60 java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
  -Dricemath.fluid-compressible.lib="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  -cp target/java/classes com.ricemath.fluidcompressible.LoaderTest

timeout 60 java --enable-native-access=ALL-UNNAMED \
  -Dricemath.fluid-compressible.lib="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  -cp target/java/classes com.ricemath.fluidcompressible.PipeFlowX28Test
timeout 60 java --enable-native-access=ALL-UNNAMED \
  -Dricemath.fluid-compressible.lib="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  -cp target/java/classes com.ricemath.fluidcompressible.NozzlePipelineTest
timeout 60 java --enable-native-access=ALL-UNNAMED \
  -Dricemath.fluid-compressible.lib="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  -cp target/java/classes com.ricemath.fluidcompressible.UncertainX28Test

step "Java: Maven metadata, release policy and CI helper regression tests"
java -cp target/java/classes com.ricemath.fluidcompressible.PackagingTest
java -cp target/java/classes com.ricemath.fluidcompressible.MeasuredTest
timeout 60 java --enable-native-access=ALL-UNNAMED \
  -Dricemath.fluid-compressible.lib="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  -cp target/java/classes com.ricemath.fluidcompressible.UncertainTest 2>/dev/null
timeout 60 java --enable-native-access=ALL-UNNAMED \
  -Dricemath.fluid-compressible.lib="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  -cp target/java/classes com.ricemath.fluidcompressible.CompatibilityTest
node --test java/ci.test.mjs

step "Java: jar with host native library, replay with no loader override"
case "$(uname -m)" in
  x86_64|amd64) java_arch=x86_64 ;;
  aarch64|arm64) java_arch=aarch64 ;;
  *) fail "unsupported Java jar architecture" ;;
esac
java_native="target/java/resources/native/linux-$java_arch"
mkdir -p "$java_native" target/java/resources/META-INF target/java/library target/java/tests
cp target/release/libricemath_fluid_compressible_capi.so "$java_native/"
cp LICENSE-MIT LICENSE-APACHE NOTICE target/java/resources/META-INF/
javac --release 22 -Xlint:all -Werror -d target/java/library \
  java/src/main/java/com/ricemath/fluidcompressible/*.java
javac --release 22 -Xlint:all -Werror -cp target/java/library -d target/java/tests \
  java/src/test/java/com/ricemath/fluidcompressible/*.java
jar --create --file target/java/ricemath-fluid-compressible.jar \
  -C target/java/library . -C target/java/resources .
env -u RICEMATH_FLUID_COMPRESSIBLE_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  timeout 60 java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp target/java/ricemath-fluid-compressible.jar:target/java/tests \
  com.ricemath.fluidcompressible.BindingTest
env -u RICEMATH_FLUID_COMPRESSIBLE_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  timeout 10 java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Dos.arch=unsupported-test \
  -cp target/java/ricemath-fluid-compressible.jar:target/java/tests \
  com.ricemath.fluidcompressible.LoaderTest failure

step "C#: build with warnings as errors, format check, header coverage, fixture replay, threads"
require_tool dotnet
dotnet restore csharp/tests/RiceMath.FluidCompressible.Tests.csproj --nologo -v q
dotnet build csharp/tests/RiceMath.FluidCompressible.Tests.csproj --no-restore --nologo -v q -warnaserror
dotnet format csharp/src/RiceMath.FluidCompressible.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.FluidCompressible.Tests.csproj --verify-no-changes --no-restore
RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  timeout 60 dotnet target/csharp/bin/RiceMath.FluidCompressible.Tests/Debug/net10.0/RiceMath.FluidCompressible.Tests.dll

step "C#: pack the NuGet package, check its metadata, replay from the local package"
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rm -rf target/csharp/native target/nuget target/csharp/replay-packages
mkdir -p target/csharp/native/runtimes/linux-x64/native target/nuget
cp target/release/libricemath_fluid_compressible_capi.so target/csharp/native/runtimes/linux-x64/native/
dotnet pack csharp/src/RiceMath.FluidCompressible.csproj -c Release --nologo -v q -o target/nuget
package="target/nuget/RiceMath.FluidCompressible.$version.nupkg"
[ -f "$package" ] || fail "the package version is not the version of Cargo.toml ($version)"
python3 -I - "$package" "$version" <<'PY_NUGET'
import re
import sys
import zipfile

archive = zipfile.ZipFile(sys.argv[1])
names = archive.namelist()
nuspec = archive.read(next(n for n in names if n.endswith(".nuspec"))).decode()
for field in ("<id>RiceMath.FluidCompressible</id>", f"<version>{sys.argv[2]}</version>",
              "<readme>README.md</readme>", 'type="git"', "https://ricemath.com"):
    if field not in nuspec:
        sys.exit(f"gate: ERROR: nuspec lacks {field}")
if not re.search(r'<license type="expression">MIT OR Apache-2.0</license>', nuspec):
    sys.exit("gate: ERROR: nuspec lacks the licence expression")
if re.search(r"<dependency\b", nuspec):
    sys.exit("gate: ERROR: the package has a dependency")
for need in ("README.md", "runtimes/linux-x64/native/libricemath_fluid_compressible_capi.so",
             "lib/net10.0/RiceMath.FluidCompressible.dll", "lib/net10.0/RiceMath.FluidCompressible.xml"):
    if need not in names:
        sys.exit(f"gate: ERROR: the package lacks {need}")
PY_NUGET
dotnet restore csharp/replay/RiceMath.FluidCompressible.Replay.csproj --nologo -v q \
  --source "$PWD/target/nuget" --packages "$PWD/target/csharp/replay-packages" -p:PackageVersionUnderTest="$version"
dotnet build csharp/replay/RiceMath.FluidCompressible.Replay.csproj --no-restore --nologo -v q -warnaserror -p:PackageVersionUnderTest="$version"
env -u RICEMATH_FLUID_COMPRESSIBLE_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  timeout 60 dotnet target/csharp/bin/RiceMath.FluidCompressible.Replay/Debug/net10.0/RiceMath.FluidCompressible.Replay.dll
bash csharp/pack.sh

step "R package: install and test"
mkdir -p target/r-lib
R CMD INSTALL --preclean --clean --library=target/r-lib r
R_LIBS="$PWD/target/r-lib" Rscript r/tests/testthat.R

step "Fortran: build with warnings as errors, replay the fixtures, example as in fortran/README.md"
cargo build --offline --locked $J --release -p ricemath-fluid-compressible-capi
(
  cd fortran
  F_FLAGS="-std=f2018 -Wall -Wextra -Werror -fimplicit-none"
  F_LINK="-L$PWD/../target/release"
  export LD_LIBRARY_PATH="$PWD/../target/release"
  fpm test --flag "$F_FLAGS" --link-flag "$F_LINK"
  mkdir -p ../target/fortran
  fpm run --example quickstart --flag "$F_FLAGS" --link-flag "$F_LINK" > ../target/fortran/example.actual
)
awk '
  $0 == "<!-- expected output of fortran/example/quickstart.f90 -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' fortran/README.md > target/fortran/example.expected
test -s target/fortran/example.expected
diff -u target/fortran/example.expected target/fortran/example.actual
awk '$0 == "```fortran" { block = 1; next } block && $0 == "```" { exit } block { print }' \
  fortran/README.md | diff -u fortran/example/quickstart.f90 -

step "COBOL: build with cobc -Wall, run every test of cobol/test, example as in cobol/README.md"
require_tool cobc
cobc --version | head -n 1 | grep -Eq 'GnuCOBOL\) ([3-9]|[1-9][0-9])\.' || fail "required cobc is GnuCOBOL 3 or later"
cargo build --offline --locked $J --release -p ricemath-fluid-compressible-capi
mkdir -p target/cobol
COBC_LIB="-L target/release -lricemath_fluid_compressible_capi"
for test_src in cobol/test/*.cob; do
  test_name=$(basename "$test_src" .cob)
  # rmcall.cob is the helper that the other tests call; it is built into each of them.
  [ "$test_name" = rmcall ] && continue
  cobc -x -Wall -free -I cobol/copy "$test_src" cobol/test/rmcall.cob -o "target/cobol/$test_name" $COBC_LIB
  LD_LIBRARY_PATH="$PWD/target/release" "target/cobol/$test_name"
done
cobc -x -Wall -free -I cobol/copy cobol/example/quickstart.cob -o target/cobol/quickstart $COBC_LIB
LD_LIBRARY_PATH="$PWD/target/release" target/cobol/quickstart > target/cobol/example.actual
awk '
  $0 == "<!-- expected output of cobol/example/quickstart.cob -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' cobol/README.md > target/cobol/example.expected
test -s target/cobol/example.expected
diff -u target/cobol/example.expected target/cobol/example.actual
awk '$0 == "```cobol" { block = 1; next } block && $0 == "```" { exit } block { print }' \
  cobol/README.md | diff -u cobol/example/quickstart.cob -

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: header is valid C++11"
printf '#include "ricemath_fluid_compressible.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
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

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-fluid-compressible-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_fluid_compressible_wasm.wasm target/wasm/ricemath_fluid_compressible_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_fluid_compressible_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-fluid-compressible-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_fluid_compressible_wasm.wasm < target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs
node wasm/tests/uncertain.mjs target/wasm/ricemath_fluid_compressible_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-fluid-compressible-wasm --example x28_results > target/wasm/x28_results.tsv
node wasm/tests/x28.mjs target/wasm/ricemath_fluid_compressible_wasm.wasm < target/wasm/x28_results.tsv
node wasm/tests/pipe.mjs target/wasm/ricemath_fluid_compressible_wasm.wasm
node wasm/tests/nozzle_pipeline.mjs target/wasm/ricemath_fluid_compressible_wasm.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_fluid_compressible_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: wheel (maturin layout: pyo3 module and ctypes layer), install and replay"
GATE_ROOT=$PWD
WHEEL_TARGET="$PWD/target/pyo3-wheel"
mkdir -p target/wheels
find target/wheels -maxdepth 1 -name 'pyrmathfluidcompressible-*.whl' -delete
cargo build --offline --locked $J --release -p ricemath-fluid-compressible-capi
if python3 -m maturin --version >/dev/null 2>&1; then
  # The build backend of python/pyproject.toml.
  bash tools/python/stage_licences.sh
  mkdir -p python/pyrmathfluidcompressible/_lib
  cp target/release/libricemath_fluid_compressible_capi.so python/pyrmathfluidcompressible/_lib/
  (cd python && python3 -m maturin build --offline --release --locked --out "$GATE_ROOT/target/wheels")
  python3 -I tools/python/check_wheel_licences.py target/wheels
else
  # maturin is not installed on the offline gate boxes: the same wheel layout from cargo.
  echo "maturin is not installed: tools/python/build_wheel.py writes the maturin layout"
  cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --target-dir "$WHEEL_TARGET"
  bash tools/python/stage_licences.sh
  python3 -I tools/python/build_wheel.py "$WHEEL_TARGET/release/lib_native_pyo3.so" \
    target/release/libricemath_fluid_compressible_capi.so target/wheels
  python3 -I tools/python/check_wheel_licences.py target/wheels
fi
mapfile -t WHEELS < <(find target/wheels -maxdepth 1 -name 'pyrmathfluidcompressible-0.1.2-cp311-abi3-*.whl' | sort)
[ "${#WHEELS[@]}" -eq 1 ] || fail "expected exactly one pyrmathfluidcompressible-0.1.2-cp311-abi3-*.whl, found ${#WHEELS[@]}"
WHEEL="$GATE_ROOT/${WHEELS[0]}"
python3 -I - "$WHEEL" <<'PY_WHEEL_LICENCES'
import sys
import zipfile
from pathlib import Path

with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = wheel.namelist()
    for source in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        candidates = [name for name in names if name.endswith("/licenses/" + source)]
        if len(candidates) != 1 or wheel.read(candidates[0]) != Path(source).read_bytes():
            sys.exit(f"wheel licence copy differs from root {source}")
print("wheel licence files match root files")
PY_WHEEL_LICENCES
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$WHEEL"
mkdir -p target/wheel-run
(
  cd target/wheel-run
  env -u RICEMATH_FLUID_COMPRESSIBLE_LIB -u PYTHONPATH \
    "$GATE_ROOT/target/wheel-venv/bin/python" -c 'import pathlib, pyrmathfluidcompressible as p; f = pathlib.Path(p._pyo3.__file__); assert p._backend == "pyo3", p._backend; assert "wheel-venv" in f.parts, f; print("wheel uses", p._pyo3.__name__, f.name)'
  env -u RICEMATH_FLUID_COMPRESSIBLE_LIB -u PYTHONPATH \
    PYRMATHFLUIDCOMPRESSIBLE_REQUIRE_PYO3=1 PYRMATHFLUIDCOMPRESSIBLE_WHEEL="$WHEEL" \
    RICEMATH_FLUID_COMPRESSIBLE_RESULTS="$GATE_ROOT/target/wasm/fixture_results.tsv" \
    timeout 60 "$GATE_ROOT/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib \
    --durations=5 --rootdir=. "$GATE_ROOT/python/tests/test_replay.py" "$GATE_ROOT/python/tests/test_bdd_pyo3_wheel.py"
)

step "Python: pyo3 package (python/pyo3, outside the root workspace): clippy, build and tests"
PYO3_TARGET="$PWD/target/pyo3"
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir "$PYO3_TARGET" -- -D warnings
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --target-dir "$PYO3_TARGET"
mkdir -p target/pyo3-site/pyrmathfluidcompressible
cp -R python/pyrmathfluidcompressible/. target/pyo3-site/pyrmathfluidcompressible/
cp "$PYO3_TARGET/release/lib_native_pyo3.so" target/pyo3-site/pyrmathfluidcompressible/_native_pyo3.abi3.so
env PYTHONPATH="$PWD/target/pyo3-site" \
  RICEMATH_FLUID_COMPRESSIBLE_X28_RESULTS="$PWD/target/wasm/x28_results.tsv" \
  RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  timeout 60 python3 -m pytest -q -p no:cacheprovider --import-mode=importlib --durations=5 --rootdir=python python/tests/test_bdd_pyo3_errors.py python/tests/test_bdd_pyo3_parity.py python/tests/test_x28.py python/tests/test_pipe_flow.py python/tests/test_examples_page.py

step "Python: keep list of the C exports, free-threaded check, source package"
python3 -I tools/gen_keep.py --check
mkdir -p target/keep-check
grep -v 'rm_comp_mach_angle_f32 as' python/pyo3/src/keep.rs > target/keep-check/keep.rs
if python3 -I tools/gen_keep.py --check --file target/keep-check/keep.rs >/dev/null; then
  fail "gen_keep.py --check accepted a keep.rs that lacks an exported C function"
fi
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir "$PYO3_TARGET" --no-default-features --features free-threaded
if command -v maturin >/dev/null 2>&1; then
  sdist_started=$SECONDS
  python3 -c "import shutil; shutil.rmtree('target/sdist-out', ignore_errors=True)"
  bash tools/python/build_sdist.sh target/sdist-out
  python3 -I - target/sdist-out <<'PY_SDIST'
import sys
import tarfile
from pathlib import Path

archives = list(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"source package: expected one archive, found {len(archives)}")
with tarfile.open(archives[0]) as archive:
    names = [name.split("/", 1)[1] for name in archive.getnames() if "/" in name]
for forbidden in (".so", ".dylib", ".dll", ".a", ".lib", ".pyd"):
    bad = [n for n in names if n.endswith(forbidden)]
    if bad:
        sys.exit(f"source package holds a built file: {bad[0]}")
for needed in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
               "Cargo.lock", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
    if needed not in names:
        sys.exit(f"source package lacks {needed}")
print("source package:", len(names), "files, Rust sources, lock files and licences, no built library")
PY_SDIST
  bash tools/python/sdist_install_check.sh target/sdist-out target/wasm/fixture_results.tsv
  [ $((SECONDS - sdist_started)) -lt 120 ] || fail "the source package check took more than 2 minutes"
else
  echo "maturin is not installed: the source package check is skipped"
fi

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  name=${copy##*/}
  cmp -s "$copy" "tests/fixtures/$name" || { echo "fixture copy differs: $copy and tests/fixtures/$name"; exit 1; }
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(export STATICCHECK_CACHE="$PWD/target/staticcheck-cache"; cd go && staticcheck -tags ricemath_capi ./...)
(export GOLANGCI_LINT_CACHE="$PWD/target/golangci-cache"; cd go && golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  os=${pair%/*}; arch=${pair#*/}
  (cd go && CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go build ./...)
  if [ "$pair" = linux/s390x ]; then
    (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
  fi
done

step "Go: the module alone (a copy of go/ outside the repository)"
go_tmp=$(mktemp -d)
git archive --format=tar HEAD go > "$go_tmp/go.tar"
tar -xf "$go_tmp/go.tar" -C "$go_tmp"
(
  cd "$go_tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/fluid-compressible
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$go_tmp"

# Ada tools are optional. All generated files stay outside ada/.
ada_skip() { printf '%s: %s\n' SKIPPED "$1"; }
# gnatcheck lives in a folder that is not on the default PATH; the GitHub runner has none (SKIPPED stays there).
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH
fi
export ADA_BUILD_DIR="$PWD/target/ada"
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
mkdir -p "$ADA_BUILD_DIR/bin" "$ADA_BUILD_DIR/tests"
step "Ada: gate contract tests"
node --input-type=module <<'JS_ADA_GATE'
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, readdirSync } from "node:fs";
import test from "node:test";
const gate = readFileSync("tools/gate.sh", "utf8");
const start = gate.indexOf('\nstep "Ada: build with warnings as errors"');
const end = gate.indexOf("\nperl_files()", start);
assert.ok(start > 0 && end > start, "Ada steps follow Go");
const tools = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "AUnit"];
function run({ missing = [], fail = "" } = {}) {
  // Shell functions model optional tools without a compiler or temporary files.
  const script = `
set -euo pipefail
step() { :; }
ada_skip() { printf '%s: %s\\n' SKIPPED "$1"; }
export ADA_BUILD_DIR="$PWD/target/ada"
command() { [[ " $MISSING " != *" $2 "* ]]; }
nice() { shift 2; printf 'CALL %s\\n' "$*"; [[ "$1" != "$FAIL" ]]; }
gprls() { [[ "$*" == "-P aunit" && "$AUNIT" == yes ]]; }
cat() { printf '%s\\n' "$(<"$1")"; }
grep() { [[ "$FAIL" != NOFAILS ]]; }
timeout() { printf 'RUN %s\\n' "$*"; if [[ "$*" == *check_measured* && "$FAIL" != NOFAILS ]]; then printf '0 failures\\n'; fi; [[ "$FAIL" != AUnit ]]; }
${gate.slice(start, end)}
printf 'GATE GREEN\\n'
`;
  return spawnSync("/bin/bash", ["-c", script], {
    encoding: "utf8", timeout: 900,
    env: { ...process.env, PATH: "/nonexistent", MISSING: missing.join(" "),
      FAIL: fail,
      AUNIT: missing.includes("AUnit") ? "no" : "yes" },
  });
}
test("Given optional tools, when steps run, then skip or fail correctly", () => {
  for (const options of [{ missing: ["gprbuild"] }, { missing: tools }]) {
    const result = run(options);
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.trim().split("\n"), [
      ...tools.map((tool) => "SKIPPED" + ": " + tool), "GATE GREEN",
    ]);
  }
  for (const tool of tools) {
    const failed = run({ fail: tool });
    assert.equal(failed.status, 1, failed.stderr);
    assert.doesNotMatch(failed.stdout, /GATE GREEN/);
    if (tool === "gprbuild") continue;
    const missing = run({ missing: [tool] });
    if (tool === "AUnit") {
      // With gprbuild present, a missing AUnit is a failure that names it, not a SKIPPED line.
      assert.equal(missing.status, 1, missing.stderr);
      assert.match(missing.stderr, /AUnit/);
      assert.doesNotMatch(missing.stdout, /SKIPPED/);
      continue;
    }
    assert.equal(missing.status, 0, missing.stderr);
    assert.deepEqual(missing.stdout.match(/SKIPPED\x3a .*/g), [`${"SKIPPED" + ": "}${tool}`]);
  }
  // A check program that prints no "0 failures" line makes the gate fail.
  const noFailures = run({ fail: "NOFAILS" });
  assert.equal(noFailures.status, 1, noFailures.stderr);
  assert.doesNotMatch(noFailures.stdout, /GATE GREEN/);
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
  for (const pattern of [/gnatformat --check/,
    /gnatcheck .*-rules -from=.*ada\/gnatcheck.rules/,
    /gnatprove .*--level=2 --mode=silver/,
    /--checks-as-errors=on --warnings=error/,
    /RUN 60 .*target\/ada\/bin\/run_tests/,
    /CALL gprbuild -p -j2 -P ada\/examples\/examples.gpr/,
    /RUN 60 .*target\/ada\/bin\/check_measured tests\/data\/uncertain_reference.tsv/,
    /RUN 60 .*target\/ada\/bin\/check_measured_more tests\/data\/uncertain_reference.tsv/,
    /RUN 60 .*target\/ada\/bin\/show_example/,
    /RUN 60 .*target\/ada\/bin\/example_measured/]) assert.match(result.stdout, pattern);
});
test("Given project paths, when built, then output stays under target/ada", () => {
  const project = readFileSync("ada/ricemath_fluid_compressible.gpr", "utf8");
  const tests = readFileSync("ada/tests/tests.gpr", "utf8");
  assert.match(gate.slice(0, start), /export ADA_BUILD_DIR="\$PWD\/target\/ada"/);
  for (const text of [project, tests]) {
    assert.match(text, /external \("ADA_BUILD_DIR", "(?:\.\.\/)+target\/ada"\)/);
    assert.match(text, /for Object_Dir use Build_Dir/);
  }
  assert.match(project, /for Library_Dir use Build_Dir/);
  assert.match(tests, /for Exec_Dir use Build_Dir/);
  for (const flag of ["-gnat2022", "-gnatwa", "-gnatwe", "-gnata", "-gnatVa",
    "-gnatVF", "-ffp-contract=off", "-gnaty", "-O1"]) assert.ok(project.includes(`"${flag}"`));
  assert.deepEqual(readdirSync("ada", { recursive: true })
    .filter((name) => /\.(?:o|ali|a|lexch|bexch)$/.test(name)), []);
});
JS_ADA_GATE
step "Ada: build with warnings as errors"
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/ricemath_fluid_compressible.gpr
  step "Ada: measured examples"
  nice -n 10 gprbuild -p -j2 -P ada/examples/examples.gpr
  for check in check_measured check_measured_more; do
    check_out="$ADA_BUILD_DIR/$check.out"
    timeout 60 "$ADA_BUILD_DIR/bin/$check" tests/data/uncertain_reference.tsv >"$check_out"
    cat "$check_out"
    grep -q '0 failures' "$check_out" || { echo "$check: no '0 failures' line" >&2; exit 1; }
  done
  timeout 60 "$ADA_BUILD_DIR/bin/show_example"
  timeout 60 "$ADA_BUILD_DIR/bin/example_measured"
else
  ada_skip gprbuild
fi
step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  nice -n 10 gnatformat --check ada/src/*.ads ada/src/*.adb ada/tests/*.adb
else
  ada_skip gnatformat
fi
step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  gnatcheck_rc=0
  nice -n 10 gnatcheck -P ada/ricemath_fluid_compressible.gpr -U \
    -o "$ADA_BUILD_DIR/gnatcheck.out" -rules -from="$PWD/ada/gnatcheck.rules" || gnatcheck_rc=$?
  if [ "$gnatcheck_rc" -ne 0 ]; then
    echo "gnatcheck failed with exit code $gnatcheck_rc" >&2
    for f in "$ADA_BUILD_DIR/gnatcheck.out" "$ADA_BUILD_DIR/obj/gnatcheck.out"; do
      if [ -f "$f" ]; then printf "%s\n" "$(<"$f")" >&2; fi
    done
    exit "$gnatcheck_rc"
  fi
else
  ada_skip gnatcheck
fi
step "Ada: gnatprove level 2 silver"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -j2 -P ada/ricemath_fluid_compressible.gpr --level=2 --mode=silver \
    --checks-as-errors=on --warnings=error
else
  ada_skip gnatprove
fi
step "Ada: AUnit tests for Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1; then
  # Only the test library is asked for here; a fault in the test sources is shown by the build below.
  if ! gprls -P aunit >/dev/null 2>&1; then
    echo "AUnit is missing: gprls -P aunit finds no AUnit project (install AUnit; GPR_PROJECT_PATH must reach its .gpr)" >&2
    exit 1
  fi
  nice -n 10 gprbuild -p -j2 -P ada/tests/tests.gpr
  timeout 60 "$ADA_BUILD_DIR/bin/run_tests"
else
  ada_skip AUnit
fi

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort; }

step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do
  perl -Iperl/lib -c "$f"
done
for f in $(perl_files | grep '\.pm$' | grep -v '^perl/t/'); do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  case "$out" in *WARNING*|*ERROR*) printf '%s\n' "$out"; exit 1 ;; esac
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# A lint exception names a policy and a reason, in every case.
if find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0 |
  xargs -0 -r grep -nE '##[[:space:]]*no[[:space:]]+critic' |
  grep -vE '##[[:space:]]*no[[:space:]]+critic[[:space:]]*\([A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]'; then
  echo "a '## no critic' line needs a named policy and ' -- ' reason"
  exit 1
fi
perlcritic --profile perl/.perlcriticrc $(perl_files)

step "Perl: perltidy -st shows no change"
for f in $(perl_files); do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-fluid-compressible-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-fluid-compressible-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so" RICEMATH_FLUID_COMPRESSIBLE_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball builds and tests outside the repository"
perl_repo=$PWD
perl_src=$(mktemp -d)
perl_out=$(mktemp -d)
cp -R perl/. "$perl_src/"
(
  cd "$perl_src"
  perl Makefile.PL
  make distcheck
  make dist
  test -f Math-RiceMath-FluidCompressible-v0.1.2.tar.gz
  tar -xzf Math-RiceMath-FluidCompressible-v0.1.2.tar.gz -C "$perl_out"
)
(
  cd "$perl_out/Math-RiceMath-FluidCompressible-v0.1.2"
  perl Makefile.PL
  # No C library and no library variable: tests that need the library skip,
  # and the skip text names the variable and where to get the library.
  # Tests that check library-not-found (01-smoke.t) still run.
  set +e
  env -u RICEMATH_COMPRESSIBLE_LIB -u RICEMATH_FLUID_COMPRESSIBLE_LIB \
    LD_LIBRARY_PATH= DYLD_LIBRARY_PATH= \
    make test >"$perl_out/no-lib.log" 2>&1
  no_lib_status=$?
  set -e
  if [ "$no_lib_status" -ne 0 ]; then
    echo "make test failed with no C library and no library variable"
    cat "$perl_out/no-lib.log"
    exit 1
  fi
  if ! grep -F 'the ricemath-fluid-compressible-capi C library is not installed' "$perl_out/no-lib.log" \
    || ! grep -F 'RICEMATH_COMPRESSIBLE_LIB' "$perl_out/no-lib.log" \
    || ! grep -F 'https://github.com/ricemath/ricemath-fluid-compressible/releases' "$perl_out/no-lib.log"; then
    echo "no-library make test did not print the skip reason"
    cat "$perl_out/no-lib.log"
    exit 1
  fi
  if grep -E 't/01-smoke\.t[. ]+skipped' "$perl_out/no-lib.log"; then
    echo "the library-not-found test was skipped"
    cat "$perl_out/no-lib.log"
    exit 1
  fi
  echo "no-library skip reason:"
  grep -F 'the ricemath-fluid-compressible-capi C library is not installed' "$perl_out/no-lib.log"
  # With the library set, no test is skipped for that reason.
  set +e
  env -u RICEMATH_FLUID_COMPRESSIBLE_LIB \
    RICEMATH_COMPRESSIBLE_LIB="$perl_repo/target/release/libricemath_fluid_compressible_capi.so" \
    make test >"$perl_out/with-lib.log" 2>&1
  with_lib_status=$?
  set -e
  if [ "$with_lib_status" -ne 0 ]; then
    echo "make test failed with RICEMATH_COMPRESSIBLE_LIB set"
    cat "$perl_out/with-lib.log"
    exit 1
  fi
  if grep -F 'the ricemath-fluid-compressible-capi C library is not installed' "$perl_out/with-lib.log"; then
    echo "a test skipped for a missing library while RICEMATH_COMPRESSIBLE_LIB was set"
    exit 1
  fi
)
rm -rf "$perl_src" "$perl_out"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
M_BAD=$( { grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^ ]' || true
  grep -rn 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\(mh_metric, "[^"]+", "[^"]+"\);' || true; } )
if [ -n "$M_BAD" ]; then echo "lint exception without a reason:"; echo "$M_BAD"; exit 1; fi
for t in mh_style mh_lint mh_metric; do
  if [ "$t" = mh_metric ]; then "$t" --single --ci matlab; else "$t" --single matlab; fi
done

step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
M_SYS="$(mkoctfile -p OCTINCLUDEDIR)"
W="-Wall -Wextra -Wpedantic -Werror"
gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$M_SYS"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -U__cplusplus $M_INC -I"$M_SYS" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-fluid-compressible-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidcompressible_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-fluid-compressible-wasm --example fixture_results > target/matlab/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-fluid-compressible-wasm --example x28_results > target/matlab/x28_results.tsv
RICEMATH_FLUID_COMPRESSIBLE_X28_RESULTS="$PWD/target/matlab/x28_results.tsv" \
RICEMATH_FLUID_COMPRESSIBLE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then
  echo "SKIPPED: excel/tools/addin.mjs is not present; functions-json"
else
  node excel/tools/addin.mjs functions-json --check
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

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
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ ! -f excel/manifest.xml ]; then
  echo "SKIPPED: excel/manifest.xml is not present; manifest check"
else
  node excel/tools/addin.mjs check-manifest
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_FLUID_COMPRESSIBLE_WASM="$PWD/target/wasm/ricemath_fluid_compressible_wasm.wasm" RICEMATH_FLUID_COMPRESSIBLE_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then
  echo "SKIPPED: excel/tools/addin.mjs is not present; add-in build"
else
  node excel/tools/addin.mjs build target/excel/dist
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_fluid_compressible_capi.a"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-compressible-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-compressible-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_fluidcompressible.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYS=$($XLL_CC -print-sysroot)
XLL_SYS=${XLL_SYS:-/usr/x86_64-w64-mingw32}
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYS/include"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-fluid-compressible-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidcompressible.xll target/xll/fixture_results.tsv tests/fixtures

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
