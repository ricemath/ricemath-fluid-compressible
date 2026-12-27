// The npm package @ricemath/fluid-compressible: wasm/build-npm.sh output, `npm pack`, an
// offline install of the tarball in a temporary folder, load() with no argument and load(bytes)
// against one recorded result of wasm/examples/fixture_results.rs. Usage: node --test package.mjs
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const ROOT = fileURLToPath(new URL("../..", import.meta.url));
const PACKAGE = join(ROOT, "wasm", "js");
const manifest = JSON.parse(readFileSync(join(PACKAGE, "package.json"), "utf8"));
const work = mkdtempSync(join(tmpdir(), "ricemath-npm-"));
const npmEnv = { ...process.env, npm_config_cache: join(work, "cache"), npm_config_update_notifier: "false" };

/** @type {{path: string}[]} */
let packed = [];
/** @type {string} */
let installed = "";
/** @type {string[]} */
let row = [];

const view = new DataView(new ArrayBuffer(8));
/** @param {string} hex */
function fromBits(hex) {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}
/** @param {number} value */
function toBits(value) {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

before(() => {
  execFileSync("bash", [join(ROOT, "wasm", "build-npm.sh")], { cwd: ROOT, stdio: "ignore" });
  const out = execFileSync("npm", ["pack", "--json", "--pack-destination", work], { cwd: PACKAGE, env: npmEnv, encoding: "utf8" });
  const [info] = JSON.parse(out);
  packed = info.files;
  execFileSync("npm", ["install", "--offline", "--no-audit", "--no-fund", "--no-save", "--prefix", join(work, "app"), join(work, info.filename)],
    { cwd: work, env: npmEnv, stdio: "ignore" });
  installed = createRequire(join(work, "app", "index.js")).resolve(manifest.name);
  const results = execFileSync("cargo", ["run", "--quiet", "-p", "ricemath-fluid-compressible-wasm", "--example", "fixture_results"],
    { cwd: ROOT, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  const line = results.split("\n").find((l) => l.startsWith("R\tf64\t") && l.split("\t")[5] === "0");
  assert.ok(line, "no recorded f64 result with status 0");
  row = line.split("\t");
});

after(() => rmSync(work, { recursive: true, force: true }));

test("build-npm.sh puts the module and the licence files in wasm/js", () => {
  for (const file of ["compressible.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.ok(existsSync(join(PACKAGE, file)), `${file} is missing`);
  }
  for (const file of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.equal(readFileSync(join(PACKAGE, file), "utf8"), readFileSync(join(ROOT, file), "utf8"), file);
  }
});

test("package.json is publishable and its version is the crate version", () => {
  assert.equal(manifest.private, undefined);
  const crate = readFileSync(join(ROOT, "Cargo.toml"), "utf8").match(/^version = "([^"]+)"/m);
  assert.equal(manifest.version, crate?.[1]);
  assert.deepEqual([...manifest.files].sort(), ["LICENSE-APACHE", "LICENSE-MIT", "NOTICE", "README.md",
    "compressible.d.ts", "compressible.js", "compressible.wasm"]);
});

const crateToml = readFileSync(join(ROOT, "Cargo.toml"), "utf8");
const crateRepository = crateToml.match(/^repository = "([^"]+)"/m)?.[1];
const crateVersion = crateToml.match(/^version = "([^"]+)"/m)?.[1];
const OLD_REPOSITORY = "ricemath-fluid-compressible-rust";

test("package.json repository.url, directory, homepage and bugs.url name the crate repository", () => {
  assert.ok(crateRepository, "Cargo.toml has no repository field");
  assert.equal(manifest.repository?.url, `git+${crateRepository}.git`,
    "package.json field repository.url must be git+ and the Cargo.toml repository and .git");
  assert.equal(manifest.repository?.directory, "wasm/js", "package.json field repository.directory must be wasm/js");
  assert.ok(manifest.homepage?.startsWith(crateRepository),
    "package.json field homepage must start with the Cargo.toml repository");
  assert.ok(manifest.bugs?.url?.startsWith(crateRepository),
    "package.json field bugs.url must start with the Cargo.toml repository");
});

test("package.json version equals the Cargo.toml version and keywords are present", () => {
  assert.equal(manifest.version, crateVersion, "package.json field version must equal the Cargo.toml version");
  assert.ok(Array.isArray(manifest.keywords) && manifest.keywords.length > 0, "package.json field keywords is missing");
});

test("no file of the packed tarball names the old repository", () => {
  for (const file of packed) {
    const text = readFileSync(join(PACKAGE, file.path), "utf8");
    assert.ok(!text.includes(OLD_REPOSITORY), `tarball file ${file.path} names ${OLD_REPOSITORY}`);
  }
});

test("the tarball holds the .wasm file and no file outside the files list", () => {
  const paths = packed.map((f) => f.path).sort();
  assert.ok(paths.includes("compressible.wasm"));
  assert.deepEqual(paths, [...manifest.files, "package.json"].sort());
});

test("the npm tarball carries the root licence files unchanged", () => {
  for (const file of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.ok(packed.some((entry) => entry.path === file), `${file} is missing from npm pack`);
    assert.equal(readFileSync(join(PACKAGE, file), "utf8"), readFileSync(join(ROOT, file), "utf8"), file);
  }
});

test("load() with no argument and load(bytes) give the recorded result", async () => {
  const { load } = await import(pathToFileURL(installed).href);
  const [, , name, code, argBits, , result] = row;
  const args = argBits.split(",").map(fromBits);
  const branch = code === "-1" ? undefined : Number(code);
  const packaged = await load();
  assert.equal(toBits(packaged.f64.call(name, args, branch)), result);
  const bytes = readFileSync(join(installed, "..", "compressible.wasm"));
  const fromBytes = await load(bytes);
  assert.equal(toBits(fromBytes.f64.call(name, args, branch)), result);
});
