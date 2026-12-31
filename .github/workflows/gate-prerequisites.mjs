import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  chmodSync,
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import test from "node:test";

const gate = readFileSync(
  new URL("../../tools/gate.sh", import.meta.url),
  "utf8",
);
const tools =
  "aarch64-linux-gnu-gcc bash c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc git gfortran gnatcheck gnatformat gnatprove go gofmt gofumpt goimports golangci-lint gprbuild gprls java javac dotnet kotlinc php swift maturin nm pkg-config pyright qemu-aarch64 mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc awk basename cat cmp cp diff dirname env find grep head make mkdir mktemp nice rm sed sort tail tar timeout touch uname xargs rustc".split(
    " ",
  );
const targets = [
  "aarch64-unknown-linux-gnu",
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu",
];

function sandbox(run) {
  const root = mkdtempSync(join(tmpdir(), "gate-prerequisites-"));
  try {
    run(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function runGate({
  missingTool,
  missingTools = [],
  missingTarget,
  rustupFails,
  missingModule,
  missingComponent,
  missingJs,
  missingPython,
  missingR,
  missingAunit = false,
  missingPhpFfi = false,
  gnatcheckInOwnFolder = false,
} = {}) {
  let result;
  sandbox((root) => {
    const bin = join(root, "bin");
    mkdirSync(bin);
    mkdirSync(join(root, "tools"));
    copyFileSync(
      new URL("../../tools/gate.sh", import.meta.url),
      join(root, "tools/gate.sh"),
    );
    const js = join(root, "js");
    for (const name of ["@types/node", "typescript-eslint"]) {
      if (name !== missingJs)
        mkdirSync(join(js, "node_modules", name), { recursive: true });
    }
    for (const tool of [...tools, "eslint", "prettier"]) {
      if (
        tool === missingTool ||
        missingTools.includes(tool) ||
        tool === missingJs
      )
        continue;
      let body = "exit 0";
      if (tool === "dirname") body = '/usr/bin/dirname "$@"';
      if (tool === "cargo")
        body = `if [[ "$2" == --version ]]; then
  [[ "$1" != '${missingComponent}' ]]; exit $?
fi
echo 'unexpected cargo invocation' >&2
exit 73`;
      if (tool === "rustup")
        body = rustupFails
          ? "exit 9"
          : `printf '%s\\n' ${targets.filter((t) => t !== missingTarget).join(" ")}`;
      if (tool === "python3") body = `[[ "$2" != 'import ${missingPython}' ]]`;
      if (tool === "Rscript") body = `[[ "$2" != 'library(${missingR})' ]]`;
      if (tool === "gprls") body = missingAunit ? "exit 1" : "exit 0";
      if (tool === "php") body = missingPhpFfi ? "exit 1" : "exit 0";
      if (tool === "perl") body = `[[ "$1" != '-M${missingModule}' ]]`;
      const folder =
        tool === "gnatcheck" && gnatcheckInOwnFolder
          ? join(root, ".local/opt/gnatcheck/gate-bin")
          : bin;
      mkdirSync(folder, { recursive: true });
      writeFileSync(join(folder, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(folder, tool), 0o755);
    }
    result = spawnSync("/bin/bash", ["tools/gate.sh"], {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: js },
    });
  });
  return result;
}

function failsEarly(options, message) {
  const result = runGate(options);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}

for (const tool of tools)
  test(`missing tool ${tool}`, () => {
    failsEarly({ missingTool: tool }, `MISSING TOOL: ${tool}`);
  });
for (const target of targets)
  test(`missing target ${target}`, () => {
    failsEarly(
      { missingTarget: target },
      `MISSING TOOL: Rust target ${target}`,
    );
  });
test("rustup failure", () =>
  failsEarly({ rustupFails: true }, "cannot list installed Rust targets"));
for (const name of ["FFI::Platypus", "Test2::V0"])
  test(`missing Perl module ${name}`, () => {
    failsEarly({ missingModule: name }, `MISSING TOOL: Perl module ${name}`);
  });
for (const [command, component] of [
  ["fmt", "rustfmt"],
  ["clippy", "clippy"],
])
  test(`missing ${component}`, () => {
    failsEarly(
      { missingComponent: command },
      `MISSING TOOL: Rust component ${component}`,
    );
  });
for (const name of ["@types/node", "typescript-eslint", "eslint", "prettier"])
  test(`missing Office.js prerequisite ${name}`, () => {
    failsEarly(
      { missingJs: name },
      name.startsWith("@") || name === "typescript-eslint"
        ? `MISSING TOOL: Office.js package ${name}`
        : `MISSING TOOL: ${name}`,
    );
  });

for (const name of ["pip", "pytest", "pytest_bdd", "venv"])
  test(`missing Python module ${name}`, () => {
    failsEarly({ missingPython: name }, `MISSING TOOL: Python module ${name}`);
  });
for (const name of ["testthat", "codetools"])
  test(`missing R package ${name}`, () => {
    failsEarly({ missingR: name }, `MISSING TOOL: R package ${name}`);
  });
test("missing AUnit", () =>
  failsEarly({ missingAunit: true }, "MISSING TOOL: AUnit"));
test("gnatcheck is found in its own folder before preflight", () => {
  const result = runGate({ gnatcheckInOwnFolder: true });
  assert.equal(result.status, 73, result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
});
test("missing prerequisites of several kinds are reported together", () => {
  const result = runGate({
    missingTool: "cc",
    missingPython: "pytest",
    missingR: "testthat",
    missingTarget: targets[0],
    missingModule: "Test2::V0",
    missingComponent: "fmt",
    missingAunit: true,
    missingJs: "@types/node",
  });
  assert.equal(result.status, 1, result.stderr);
  for (const name of [
    "cc",
    "Python module pytest",
    "R package testthat",
    `Rust target ${targets[0]}`,
    "Perl module Test2::V0",
    "Rust component rustfmt",
    "AUnit",
    "Office.js package @types/node",
  ])
    assert.ok(result.stderr.includes(`MISSING TOOL: ${name}`), result.stderr);
});

test("missing PHP FFI extension", () =>
  failsEarly({ missingPhpFfi: true }, "MISSING TOOL: PHP extension ffi"));

for (const [folder, tool] of [
  ["kotlin", "kotlinc"],
  ["php", "php"],
  ["swift", "swift"],
  ["vb", "dotnet"],
])
  test(`standalone ${folder} gate fails without ${tool}`, () => {
    const result = spawnSync("/bin/bash", [`${folder}/gate.sh`], {
      cwd: new URL("../..", import.meta.url),
      encoding: "utf8",
      timeout: 1000,
      env: { PATH: "/nonexistent" },
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}`), result.stderr);
  });

const setup = readFileSync(new URL("./gate-setup.sh", import.meta.url), "utf8");
// The shared gate image has every tool: the setup installs none of them.
test("setup installs no tool", () => {
  for (const pattern of [
    /\bapt(-get)?\b/,
    /\bsudo\b/,
    /\bnpm\s+(install|i|ci)\b/,
    /\bpip3?\s+install\b/,
    /\bgo\s+install\b/,
    /\brustup\b/,
    /\bcargo\s+install\b/,
    /\bcurl\b/,
    /\bwget\b/,
  ])
    assert.doesNotMatch(setup, pattern);
});
test("setup fetches every Cargo.lock of the repository", () => {
  const result = spawnSync("git", ["ls-files", "Cargo.lock", "*/Cargo.lock"], {
    cwd: new URL("../..", import.meta.url),
    encoding: "utf8",
  });
  assert.equal(result.error, undefined, "MISSING TOOL: git");
  assert.equal(result.status, 0, result.stderr);
  const locks = result.stdout.split("\n").filter(Boolean);
  assert.ok(locks.includes("python/pyo3/Cargo.lock"), "pyo3 lock is missing");
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path/);
});

test("complete prerequisites reach the build", () => {
  const result = runGate();
  assert.equal(result.status, 73);
  assert.match(result.stderr, /unexpected cargo invocation/);
});

function checkPins(lines) {
  let result;
  sandbox((root) => {
    if (lines !== null) {
      mkdirSync(join(root, ".github/workflows"), { recursive: true });
      writeFileSync(join(root, ".github/workflows/test.yml"), lines);
    }
    const start = gate.indexOf(
      'step "workflow actions are pinned by full commit hash"',
    );
    assert.notEqual(start, -1);
    const end = gate.indexOf("\nstep ", start + 1);
    const block = gate.slice(start, end === -1 ? undefined : end);
    result = spawnSync(
      "/bin/bash",
      ["-c", `set -euo pipefail\nstep() { :; }\n${block}`],
      {
        cwd: root,
        encoding: "utf8",
        timeout: 5000,
        env: {
          ...process.env,
          PATH: `${resolve(process.execPath, "..")}:${process.env.PATH}`,
        },
      },
    );
  });
  return result;
}
for (const [name, lines, status] of [
  ["unpinned action", "      - uses: actions/checkout@v4\n", 1],
  [
    "pinned action",
    "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n",
    0,
  ],
  [
    "pinned action subpath",
    "        uses: owner/repo/path@11bd71901bbe5b1630ceea73d27597364c9af683 # v1\n",
    0,
  ],
  ["short hash", "      - uses: actions/checkout@11bd719 # v4.2.2\n", 1],
  [
    "missing tag comment",
    "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683\n",
    1,
  ],
  ["no workflows", null, 0],
])
  test(name, () => assert.equal(checkPins(lines).status, status));

test("gate has no missing-tool skips", () => {
  const root = new URL("../..", import.meta.url);
  const scripts = [
    "tools/gate.sh",
    "tools/lint.sh",
    "kotlin/gate.sh",
    "php/gate.sh",
    "swift/gate.sh",
    "vb/gate.sh",
    ...readdirSync(new URL("tools/gate.d/", root))
      .filter((file) => file.endsWith(".sh"))
      .map((file) => `tools/gate.d/${file}`),
  ];
  for (const script of scripts)
    assert.doesNotMatch(
      readFileSync(new URL(script, root), "utf8"),
      /SKIPPED|ada_skip|source package check is skipped/,
      script,
    );
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|xll_ready/);
});

test("all missing programs are reported together", () => {
  const result = runGate({ missingTools: ["cc", "maturin", "gnatcheck"] });
  assert.equal(result.status, 1);
  for (const name of ["cc", "maturin", "gnatcheck"])
    assert.ok(result.stderr.includes(`MISSING TOOL: ${name}`), result.stderr);
  assert.doesNotMatch(result.stdout, /GATE GREEN|==/);
});

test("repository workflows pass the gate pin check", () => {
  for (const name of ["release-ci.yml", "wheels.yml", "c-release.yml"]) {
    const text = readFileSync(new URL(`./${name}`, import.meta.url), "utf8");
    assert.equal(checkPins(text).status, 0, name);
  }
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /run: bash \.github\/workflows\/gate-setup\.sh\s+- run: node --test \.github\/workflows\/gate-prerequisites\.mjs\s+- run: nice -n 10 tools\/gate\.sh/,
  );
});

function pythonTest(name, run) {
  test(name, () => {
    const result = spawnSync("python3", ["--version"], { encoding: "utf8" });
    assert.equal(result.error, undefined, "MISSING TOOL: python3");
    assert.equal(result.status, 0, result.stderr);
    run();
  });
}

function checkRelease(citation, zenodo) {
  let result;
  sandbox((root) => {
    writeFileSync(join(root, "CITATION.cff"), citation);
    writeFileSync(join(root, ".zenodo.json"), zenodo);
    const start = gate.indexOf(
      'step "release files: CITATION.cff and .zenodo.json"',
    );
    assert.notEqual(start, -1, "release metadata gate step must exist");
    const end = gate.indexOf("\nstep ", start + 1);
    result = spawnSync(
      "/bin/bash",
      [
        "-c",
        `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end === -1 ? undefined : end)}`,
      ],
      {
        cwd: root,
        encoding: "utf8",
        timeout: 5000,
      },
    );
  });
  assert.equal(result.error, undefined);
  return result;
}

pythonTest(
  "release files: real metadata passes with empty owner fields",
  () => {
    const citation = readFileSync(
      new URL("../../CITATION.cff", import.meta.url),
      "utf8",
    );
    const zenodo = readFileSync(
      new URL("../../.zenodo.json", import.meta.url),
      "utf8",
    );
    const result = checkRelease(citation, zenodo);
    assert.equal(result.status, 0, result.stdout + result.stderr);
  },
);

for (const field of ["doi", "orcid", "date-released"])
  for (const value of ['"filled"', "", "''", "null"])
    pythonTest(`release files: citation rejects ${field}: ${value}`, () => {
      const citation = readFileSync(
        new URL("../../CITATION.cff", import.meta.url),
        "utf8",
      );
      const zenodo = readFileSync(
        new URL("../../.zenodo.json", import.meta.url),
        "utf8",
      );
      assert.equal(
        checkRelease(`${citation}\n${field}: ${value}\n`, zenodo).status,
        1,
      );
    });

for (const field of ["doi", "publication_date", "orcid", "title", "license"])
  pythonTest(`release files: Zenodo rejects changed ${field}`, () => {
    const citation = readFileSync(
      new URL("../../CITATION.cff", import.meta.url),
      "utf8",
    );
    const zenodo = JSON.parse(
      readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8"),
    );
    if (field === "orcid")
      zenodo.creators.push({ name: "Rice, Kevin J.", orcid: "filled" });
    else zenodo[field] = "filled";
    assert.equal(checkRelease(citation, JSON.stringify(zenodo)).status, 1);
  });

pythonTest("release files: explicit empty citation fields pass", () => {
  const citation = readFileSync(
    new URL("../../CITATION.cff", import.meta.url),
    "utf8",
  );
  const zenodo = readFileSync(
    new URL("../../.zenodo.json", import.meta.url),
    "utf8",
  );
  const emptyOwnerFields = citation.replace(
    '    given-names: "Kevin J."',
    '    given-names: "Kevin J."\n    orcid: ""',
  );
  assert.equal(
    checkRelease(`${emptyOwnerFields}\ndoi: ""\ndate-released: ""\n`, zenodo)
      .status,
    0,
  );
});

for (const field of ["cff-version", "title", "license"])
  pythonTest(`release files: citation requires ${field}`, () => {
    const citation = readFileSync(
      new URL("../../CITATION.cff", import.meta.url),
      "utf8",
    );
    const zenodo = readFileSync(
      new URL("../../.zenodo.json", import.meta.url),
      "utf8",
    );
    assert.equal(
      checkRelease(
        citation.replace(new RegExp(`^${field}:.*\\n`, "m"), ""),
        zenodo,
      ).status,
      1,
    );
  });

pythonTest("release files: malformed JSON fails", () => {
  const citation = readFileSync(
    new URL("../../CITATION.cff", import.meta.url),
    "utf8",
  );
  assert.equal(checkRelease(citation, "{").status, 1);
});

test("push and pull request workflow runs the full gate", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.equal(checkPins(workflow).status, 0);
  assert.match(workflow, /^name: gate$/m);
  assert.match(
    workflow,
    /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:$/m,
  );
  assert.match(workflow, /permissions:\s+contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.doesNotMatch(
    workflow,
    /setup-node|setup-go|rustup|apt-get|npm install/,
  );
  assert.match(
    workflow,
    /run: bash \.github\/workflows\/gate-setup\.sh\s+- run: node --test \.github\/workflows\/gate-prerequisites\.mjs\s+- run: nice -n 10 tools\/gate\.sh/,
  );
});

test("gate job runs in the shared image by its sha256 digest", () => {
  // Given ci.yml, when read, then the gate job uses the ricemath-gate image pinned by digest.
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /^ {4}container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}$/m,
  );
  assert.match(
    workflow,
    /^ {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9$/m,
  );
});

test("gate job checkout keeps full history", () => {
  // Given ci.yml, when read, then the checkout step fetches every commit.
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /- uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n {8}with:\n {10}fetch-depth: 0\n/,
  );
});

test("gate job marks the workspace as a safe directory", () => {
  // Given ci.yml, when read, then git trusts the container workspace before the gate runs.
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/,
  );
});

function checkPackage(list, status = 0) {
  let result;
  sandbox((root) => {
    const bin = join(root, "bin");
    mkdirSync(bin);
    writeFileSync(join(root, "list.txt"), list);
    writeFileSync(
      join(bin, "cargo"),
      `#!/bin/sh\ncat "${join(root, "list.txt")}"\nexit ${status}\n`,
    );
    chmodSync(join(bin, "cargo"), 0o755);
    const start = gate.indexOf('step "crates.io package: file list and size"');
    assert.notEqual(start, -1, "crates.io package gate step must exist");
    const end = gate.indexOf("\nstep ", start + 1);
    result = spawnSync(
      "/bin/bash",
      [
        "-c",
        `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end === -1 ? undefined : end)}`,
      ],
      {
        cwd: root,
        encoding: "utf8",
        env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
        timeout: 5000,
      },
    );
  });
  assert.equal(result.error, undefined);
  return result;
}

const repositoryPackage = spawnSync(
  "cargo",
  ["package", "--list", "--allow-dirty", "--offline"],
  { cwd: new URL("../..", import.meta.url), encoding: "utf8", timeout: 30000 },
);

pythonTest("crates.io package: list of this repository passes", () => {
  assert.equal(repositoryPackage.status, 0, repositoryPackage.stderr);
  const result = checkPackage(repositoryPackage.stdout);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(
    result.stdout,
    /^crates\.io package: \d+ files, archive \d+ bytes$/m,
  );
});

pythonTest("crates.io package: an extra path fails and is named", () => {
  const result = checkPackage(`${repositoryPackage.stdout}tools/gate.sh\n`);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /not allowed.*tools\/gate\.sh/);
});

pythonTest("crates.io package: a missing LICENSE-MIT fails", () => {
  const list = repositoryPackage.stdout
    .split("\n")
    .filter((line) => line !== "LICENSE-MIT")
    .join("\n");
  const result = checkPackage(list);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /missing.*LICENSE-MIT/);
});

pythonTest("crates.io package: a failing cargo fails", () => {
  const result = checkPackage(repositoryPackage.stdout, 1);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.equal(checkPins(workflow).status, 0);
  assert.match(workflow, /^name: release$/m);
  assert.match(
    workflow,
    /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\n/m,
  );
  assert.doesNotMatch(workflow, /pull_request|branches:/);
  assert.match(workflow, /^permissions:\n {2}contents: read$/m);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.equal(workflow.match(/CARGO_REGISTRY_TOKEN/g)?.length, 1);
  assert.equal(workflow.match(/id-token: write/g)?.length, 1);
  assert.equal(workflow.match(/crates-io-auth-action/g)?.length, 1);
  const [top, rest] = workflow.split(/^ {2}publish-crate:$/m);
  assert.ok(rest, "job publish-crate must exist");
  assert.doesNotMatch(top, /id-token|environment:|tools\/gate\.sh/);
  assert.match(top, /cargo test --workspace --locked --release/);
  assert.match(top, /run: cargo package --locked/);
  assert.match(top, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  const [publish] = rest.split(/^ {2}\S[^\n]*:.*$/m);
  assert.match(publish, /needs: check/);
  assert.match(publish, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /^ {6}id-token: write$/m);
  assert.match(publish, /id: exists/);
  const publishSteps = publish.split(/^ {6}- /m).slice(1);
  const cargoPublish = publishSteps.filter((step) =>
    /^run: cargo publish --locked$/m.test(step),
  );
  assert.equal(cargoPublish.length, 1, "exactly one cargo publish step");
  assert.match(
    cargoPublish[0],
    /^run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/,
  );
  for (const line of workflow.split("\n").filter((l) => /uses:/.test(l))) {
    assert.match(line, /@[0-9a-f]{40} # \S/);
  }
}

const releaseWorkflow = readFileSync(
  new URL("./release.yml", import.meta.url),
  "utf8",
);

test("release workflow publishes by trusted publishing only from a tag", () => {
  checkReleaseWorkflow(releaseWorkflow);
});

const releaseMutations = [
  [
    "stored token at job level",
    (text) =>
      text.replace(
        "  publish-crate:\n",
        "  publish-crate:\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n",
      ),
  ],
  [
    "stored token in a second step",
    (text) =>
      text.replace(
        "      - name: Is this version on crates.io\n",
        "      - run: echo misplaced\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n      - name: Is this version on crates.io\n",
      ),
  ],
  [
    "id-token moved to the check job",
    (text) =>
      text
        .replace("      id-token: write\n", "")
        .replace(
          "  check:\n    runs-on: ubuntu-24.04\n",
          "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n",
        ),
  ],
  [
    "environment removed",
    (text) => text.replace("    environment: crates-io\n", ""),
  ],
  [
    "gate run in the check job",
    (text) =>
      text.replace(
        "      - run: cargo package --locked\n",
        "      - run: nice -n 10 tools/gate.sh\n      - run: cargo package --locked\n",
      ),
  ],
];

for (const [name, mutate] of releaseMutations)
  test(`release workflow rejects mutation: ${name}`, () => {
    const misplaced = mutate(releaseWorkflow);
    assert.notEqual(misplaced, releaseWorkflow, "mutation must change text");
    assert.throws(() => checkReleaseWorkflow(misplaced), assert.AssertionError);
  });

test("platform template documents this library's values", () => {
  // Given the supplied template, when adapted, then the document names this library.
  const doc = readFileSync(
    new URL("../../docs/ci-template.md", import.meta.url),
    "utf8",
  );
  for (const value of [
    "ricemath-fluid-compressible",
    "ricemath-fluid-compressible-capi",
    "ricemath_fluid_compressible_capi",
    "ricemath_fluid_compressible.h",
    "ricemath-fluid-compressible-wasm",
    "pyrmathfluidcompressible",
  ])
    assert.ok(doc.includes(`\`${value}\``), value);
  assert.doesNotMatch(doc, /LIB_REPLAY_EXAMPLE|ricemath-roots/);
});

test("platform workflows use local jobs and portable runners", () => {
  // Given all workflows, when checked, then no retired runner or host CPU option remains.
  for (const name of readdirSync(new URL("./", import.meta.url)).filter(
    (name) => name.endsWith(".yml"),
  )) {
    const text = readFileSync(new URL(`./${name}`, import.meta.url), "utf8");
    assert.doesNotMatch(text, /uses:\s*[^\n]*\.github\/workflows\//, name);
    assert.doesNotMatch(
      text,
      /macos-1[34]\b|-march=native|target-cpu=native/,
      name,
    );
  }
});

test("platform workflows retain the template matrices and library replay", () => {
  // Given the pinned templates, when adapted, then platform builds and local replay remain.
  for (const name of ["release-ci.yml", "wheels.yml", "c-release.yml"]) {
    const text = readFileSync(new URL(`./${name}`, import.meta.url), "utf8");
    const template = readFileSync(
      new URL(`../../docs/sources/ci-template/${name}`, import.meta.url),
      "utf8",
    );
    const matrix = (source) =>
      source.match(/^      matrix:\n[\s\S]*?(?=^    [a-z])/gm);
    // c-release.yml adds a level to each entry and 5 entries (D214); the rest must match the template.
    const own = (source) => {
      // wheels.yml adds a free-threaded job with its own matrix; the first matrix is the template build matrix.
      if (name === "wheels.yml") return matrix(source).slice(0, 1);
      if (name !== "c-release.yml") return matrix(source);
      const parts = matrix(source)[0]
        .replace(/^            level: .*\n/gm, "")
        .split(/(?=^          - target:)/m);
      const kept = parts.filter(
        (part, i) => template.includes(part) && parts.indexOf(part) === i,
      );
      assert.equal(parts.length - kept.length, 5, "added matrix entries");
      return [kept.join("")];
    };
    assert.deepEqual(own(text), matrix(template), name);
    assert.doesNotMatch(text, /ricemath-roots|pyrmathroots|catalog/);
    assert.match(text, /GIT_CONFIG_VALUE_0: ['"]false['"]/);
    assert.match(text, /GIT_CONFIG_VALUE_1: lf/);
  }
  const release = readFileSync(
    new URL("./release-ci.yml", import.meta.url),
    "utf8",
  );
  for (const job of ["native", "musl", "emulated"])
    assert.ok(release.includes(`  ${job}:`));
  assert.match(release, /tags: \['v\*'\]/);
  assert.match(release, /  workflow_dispatch:/);
  const wheels = readFileSync(new URL("./wheels.yml", import.meta.url), "utf8");
  assert.equal(
    (wheels.match(/--example fixture_results > fixture_results.tsv/g) ?? [])
      .length,
    4,
  );
  assert.equal(
    (wheels.match(/python\/tests\/test_replay.py/g) ?? []).length,
    3,
  );
  assert.equal(
    (
      wheels.match(
        /PYRMATHFLUIDCOMPRESSIBLE_REQUIRE_PYO3=1 RICEMATH_FLUID_COMPRESSIBLE_RESULTS=/g,
      ) ?? []
    ).length,
    3,
  );
  assert.match(wheels, /name: publish to PyPI \(trusted publishing\)/);
  assert.match(
    wheels,
    /name: pypi\n      url: https:\/\/pypi.org\/p\/pyrmathfluidcompressible/,
  );
});

test("nuget workflow only builds: no push step, no key, artifact nuget-package, pinned actions", () => {
  // Given nuget.yml, when it is read, then it uploads nuget-package, replays on each platform, and publishes nothing.
  const text = readFileSync(new URL("./nuget.yml", import.meta.url), "utf8");
  assert.match(text, /tags: \['v\*'\]/);
  assert.match(text, /^permissions:\n {2}contents: read$/m);
  assert.match(text, /name: nuget-package\n/);
  assert.doesNotMatch(text, /nuget push/);
  assert.doesNotMatch(text, /NUGET_API_KEY/);
  assert.doesNotMatch(text, /secrets\./);
  assert.doesNotMatch(text, /environment:/);
  assert.doesNotMatch(text, /^ {2}publish:/m);
  assert.doesNotMatch(text, /: write\b/);
  assert.doesNotMatch(text, /uses:\s*ricemath\//);
  const packageJob = text.split(/^ {2}package:/m)[1] ?? "";
  assert.match(packageJob, /bash csharp\/pack\.sh/);
  for (const os of [
    "ubuntu-24.04",
    "ubuntu-24.04-arm",
    "macos-15-intel",
    "macos-15",
    "windows-2025",
  ])
    assert.match(packageJob, new RegExp(os.replaceAll(".", "\\.")));
  for (const line of text
    .split("\n")
    .filter((l) => /^\s*(?:-\s*)?uses:/.test(l)))
    assert.match(line, /@[a-f0-9]{40} # \S/, line);
});

test("gate retains the standalone Python wheel builder check", () => {
  const start = gate.indexOf('step "Python: wheel ');
  const end = gate.indexOf('\nstep ', start + 1);
  assert.notEqual(start, -1);
  const block = gate.slice(start, end);
  assert.match(
    block,
    /cargo build[^\n]*--manifest-path python\/pyo3\/Cargo\.toml[^\n]*--target-dir "\$WHEEL_TARGET"/,
  );
  assert.match(
    block,
    /python3 -I tools\/python\/build_wheel\.py "\$WHEEL_TARGET\/release\/lib_native_pyo3\.so" target\/release\/libricemath_fluid_compressible_capi\.so target\/wheels\/standalone/,
  );
  assert.ok(
    block.indexOf("tools/python/build_wheel.py") <
      block.indexOf("tools/python/check_wheel_licences.py"),
  );
  assert.match(block, /maturin build --offline --release --locked/);
});
