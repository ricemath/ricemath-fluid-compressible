// Checks wasm/js/README.md: the first Node example runs and prints what its comments give, the
// sections are in order, every link starts with https:// and no line names the old repository.
// Usage: node --test wasm/tests/readme.mjs (after the build of wasm/js/compressible.wasm or target/wasm/)
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const ROOT = fileURLToPath(new URL("../..", import.meta.url));
const README = join(ROOT, "wasm", "js", "README.md");
const OLD_REPOSITORY = "ricemath-fluid-compressible-rust";
const SECTIONS = ["# @ricemath/fluid-compressible, for JavaScript and TypeScript", "## Install", "## Quick start",
  "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"];

/** @param {string} text */
function checkText(text) {
  const lines = text.split("\n");
  lines.forEach((line, i) => {
    assert.ok(!line.includes(OLD_REPOSITORY), `README line ${i + 1} names ${OLD_REPOSITORY}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith("https://") || m[1].startsWith("#"), `README line ${i + 1} has a link that is not https:// or a # link: ${m[1]}`);
    }
  });
  let fence = false;
  /** @type {string[]} */
  const heads = [];
  for (const line of lines) {
    if (line.startsWith("```")) fence = !fence;
    else if (!fence && line.startsWith("#")) heads.push(line);
  }
  let at = -1;
  for (const s of SECTIONS) {
    const next = heads.indexOf(s, at + 1);
    assert.ok(next > at, `README section "${s}" is missing or out of order`);
    at = next;
  }
}

test("sections are in order, links are https, no line names the old repository", () => {
  checkText(readFileSync(README, "utf8"));
});

test("the check fails and names a line with the old repository", () => {
  assert.throws(() => checkText(`# x\nsee ${OLD_REPOSITORY}\n`), /line 2 names/);
});

/** Make a temporary directory that holds the wrapper and the .wasm file; return it with a runner. */
function workDir() {
  const wasm = [join(ROOT, "wasm", "js", "compressible.wasm"),
    join(ROOT, "target", "wasm", "ricemath_fluid_compressible_wasm.wasm")].find((p) => existsSync(p));
  assert.ok(wasm, "the .wasm file is not built");
  const dir = mkdtempSync(join(tmpdir(), "ricemath-readme-"));
  copyFileSync(join(ROOT, "wasm", "js", "compressible.js"), join(dir, "compressible.js"));
  copyFileSync(wasm, join(dir, "compressible.wasm"));
  writeFileSync(join(dir, "package.json"), "{\"type\":\"module\"}\n");
  const url = pathToFileURL(join(dir, "compressible.js")).href;
  /** @param {string} code */
  const run = (code) => {
    writeFileSync(join(dir, "example.mjs"), code.replace("\"@ricemath/fluid-compressible\"", JSON.stringify(url)));
    return execFileSync("node", [join(dir, "example.mjs")], { encoding: "utf8" });
  };
  return { dir, run, wasm };
}

const PRELUDE = "import { load } from \"@ricemath/fluid-compressible\";\nconst flow = await load();\n";

test("each js example that has a text block after it prints the text of that block", () => {
  const text = readFileSync(README, "utf8");
  const pairs = [...text.matchAll(/```js\n([^`]*)```\n\n```text\n([^`]*)```/g)];
  assert.ok(pairs.length >= 2 + 50, `only ${pairs.length} examples with output`);
  const { dir, run } = workDir();
  try {
    for (const [, code, expected] of pairs) {
      const program = code.includes("import ") ? code : PRELUDE + code;
      assert.equal(run(program), expected, `example:\n${code}`);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("the browser example loads the module from bytes", () => {
  const text = readFileSync(README, "utf8");
  const block = text.match(/```js\n(import[^`]*fetch\([^`]*)```/);
  assert.ok(block, "no browser example");
  const { dir, run, wasm } = workDir();
  try {
    const code = block[1].replace(/await \(await fetch\([^)]*\)\)\.arrayBuffer\(\)/,
      `readFileSync(${JSON.stringify(wasm)})`);
    assert.notEqual(code, block[1], "the fetch line was not found");
    assert.match(run(`import { readFileSync } from "node:fs";\n${code}`).trim(), /^\S+$/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("each function of the type declarations has a section with the required parts", () => {
  const text = readFileSync(README, "utf8");
  const dts = readFileSync(join(ROOT, "wasm", "js", "compressible.d.ts"), "utf8");
  const core = dts.split("export interface Functions {\n")[1].split("\n}")[0];
  const plain = core.split("// @generated number forms Functions")[0];
  const names = [...plain.matchAll(/^ {2}(\w+)\(.*\): number;/gm)].map((m) => m[1]).filter((n) => n !== "call");
  assert.equal(names.length, 50);
  for (const name of names) {
    const part = text.split(`\n### \`${name}\`\n`)[1]?.split("\n### ")[0].split("\n## ")[0];
    assert.ok(part, `no section for ${name}`);
    for (const label of ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"]) {
      assert.ok(part.includes(`**${label}:**`), `${name} has no ${label}`);
    }
    assert.ok(text.includes(`(#${name.toLowerCase()})`), `${name} is not in the index`);
  }
});
