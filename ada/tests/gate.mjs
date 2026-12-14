import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";

const gate = readFileSync("tools/gate.sh", "utf8");
const start = gate.indexOf('step "Ada: build with warnings as errors"');
const end = gate.indexOf("\nperl_files()", start);
assert.ok(start > 0 && end > start, "Ada steps follow Go");
const block = gate.slice(start, end);
const tools = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "AUnit"];

function run({ missing = [], fail = "", installed = true } = {}) {
  // Shell functions model optional tools without a compiler or temporary files.
  const script = `
set -euo pipefail
step() { :; }
ada_skip() { printf '%s: %s\\n' SKIPPED "$1"; }
export ADA_BUILD_DIR="$PWD/target/ada"
command() {
  if [[ "$1" == -v ]]; then
    case " $MISSING " in *" $2 "*) return 1 ;; esac
    [[ "$INSTALLED" == yes ]]
  else builtin command "$@"; fi
}
nice() {
  shift 2
  printf 'CALL %s\\n' "$*"
  [[ "$1" != "$FAIL" ]]
}
gprls() { [[ "$*" == "-P ada/tests/tests.gpr --closure" && "$AUNIT" == yes ]]; }
timeout() { printf 'RUN %s\\n' "$*"; [[ "$FAIL" != AUnit ]]; }
${block}
printf 'GATE GREEN\\n'
`;
  return spawnSync("/bin/bash", ["-c", script], {
    encoding: "utf8",
    timeout: 900,
    env: {
      ...process.env,
      PATH: "/nonexistent",
      MISSING: missing.join(" "),
      FAIL: fail,
      INSTALLED: installed ? "yes" : "no",
      AUNIT: missing.includes("AUnit") ? "no" : "yes",
    },
  });
}

test("Given no gprbuild, when Ada steps run, then every step skips", () => {
  const result = run({ missing: ["gprbuild"] });
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.trim().split("\n"), [
    ...tools.map((tool) => `SKIPPED: ${tool}`),
    "GATE GREEN",
  ]);
});

test("Given no Ada tools, when steps run, then the gate stays green", () => {
  const result = run({ installed: false });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.match(/SKIPPED:/g).length, 5);
  assert.ok(result.stdout.endsWith("GATE GREEN\n"));
});

for (const tool of tools.slice(1)) {
  test(`Given missing ${tool}, when Ada steps run, then only it skips`, () => {
    const result = run({ missing: [tool] });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.match(/SKIPPED: .*/g), [`SKIPPED: ${tool}`]);
  });
}

test("Given all tools, when steps run, then strict checks and AUnit run", () => {
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
  assert.match(result.stdout, /gnatformat --check/);
  assert.match(result.stdout, /gnatcheck .*-rules -from=ada\/gnatcheck.rules/);
  assert.match(result.stdout, /gnatprove .*--level=2 --mode=silver/);
  assert.match(result.stdout, /--checks-as-errors=on --warnings=error/);
  assert.match(result.stdout, /RUN 60 .*target\/ada\/bin\/run_tests/);
});

for (const tool of tools) {
  test(`Given failing ${tool}, when steps run, then the gate fails`, () => {
    const result = run({ fail: tool });
    assert.equal(result.status, 1, result.stderr);
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
  });
}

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
    "-gnatVF", "-ffp-contract=off", "-gnaty", "-O1"]) {
    assert.ok(project.includes(`"${flag}"`), flag);
  }
  const files = readdirSync("ada", { recursive: true });
  assert.deepEqual(files.filter((name) => /\.(?:o|ali|a|lexch|bexch)$/.test(name)), []);
  assert.ok(files.every((name) => !resolve("ada", name).includes("/ada/obj/")));
});
