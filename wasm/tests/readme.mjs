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
const SECTIONS = ["# @ricemath/fluid-compressible", "## Install", "## Example (Node)", "## Example (browser)",
  "## Functions", "## Errors", "## Numbers and accuracy", "## Documentation", "## Licence"];

/** @param {string} text */
function checkText(text) {
  const lines = text.split("\n");
  lines.forEach((line, i) => {
    assert.ok(!line.includes(OLD_REPOSITORY), `README line ${i + 1} names ${OLD_REPOSITORY}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith("https://"), `README line ${i + 1} has a link that does not start with https://: ${m[1]}`);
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

test("the first Node example prints the output of its comments", () => {
  const text = readFileSync(README, "utf8");
  const start = text.indexOf("## Example (Node)");
  const block = text.slice(start).match(/```js\n([\s\S]*?)```/);
  assert.ok(block, "no js block in the Node example section");
  const code = block[1];
  const expected = code.split("\n").filter((l) => l.startsWith("// ")).map((l) => l.slice(3));
  assert.ok(expected.length > 0, "the example has no output comments");
  const wasm = [join(ROOT, "wasm", "js", "compressible.wasm"),
    join(ROOT, "target", "wasm", "ricemath_fluid_compressible_wasm.wasm")].find((p) => existsSync(p));
  assert.ok(wasm, "the .wasm file is not built");
  const dir = mkdtempSync(join(tmpdir(), "ricemath-readme-"));
  try {
    copyFileSync(join(ROOT, "wasm", "js", "compressible.js"), join(dir, "compressible.js"));
    copyFileSync(wasm, join(dir, "compressible.wasm"));
    writeFileSync(join(dir, "package.json"), "{\"type\":\"module\"}\n");
    const url = pathToFileURL(join(dir, "compressible.js")).href;
    writeFileSync(join(dir, "example.mjs"), code.replace("\"@ricemath/fluid-compressible\"", JSON.stringify(url)));
    const out = execFileSync("node", [join(dir, "example.mjs")], { encoding: "utf8" });
    assert.deepEqual(out.trim().split("\n"), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
