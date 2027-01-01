// Checks that the names of the hand-written wasm/js/compressible.d.ts are those that the wrapper
// exports, and the fixed fields of wasm/js/package.json. Usage: node check-types.mjs <module.wasm>
import { readFileSync } from "node:fs";

const wrapper = new URL("../js/compressible.js", import.meta.url);
const source = readFileSync(wrapper, "utf8");
const declarations = readFileSync(new URL("../js/compressible.d.ts", import.meta.url), "utf8");

/** @param {string} message @returns {never} */
function fail(message) {
  console.error(`types check failed: ${message}`);
  process.exit(1);
}
/** @param {string[]} actual @param {string[]} expected @param {string} what */
function sameNames(actual, expected, what) {
  const missing = expected.filter((name) => !actual.includes(name));
  const extra = actual.filter((name) => !expected.includes(name));
  if (missing.length || extra.length || actual.length !== expected.length) {
    fail(`${what}: missing [${missing.join(", ")}], extra [${extra.join(", ")}]`);
  }
}

// (a) The value exports of the wrapper.
const forbidden = /^export\s*(?:\{|default\b).*$/m.exec(source);
if (forbidden) fail(`compressible.js: export form not allowed: ${forbidden[0]}`);
const exported = [...source.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)]
  .map((match) => match[1]);
const namespace = await import(wrapper.href);
sameNames(exported, Object.keys(namespace), "export lines of compressible.js against its module");

// (b) The declarations.
const declared = [...declarations.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
const values = declared.filter(([, kind]) => kind !== "interface" && kind !== "type").map((match) => match[2]);
sameNames(values, exported, "value declarations of compressible.d.ts against the exports");

// (c) The members of the two interfaces.
if (!process.argv[2]) fail("no module path given");
const m = await namespace.load(readFileSync(process.argv[2]));
/** @param {string} name */
function members(name) {
  const body = new RegExp(`^export interface ${name} \\{\\n([\\s\\S]*?)^\\}`, "m").exec(declarations);
  if (!body) fail(`compressible.d.ts: no interface ${name}`);
  // An overloaded member is declared once per overload; count each name once.
  return [...new Set([...body[1].matchAll(/^\s*([A-Za-z_$][\w$]*)\s*[(:]/gm)].map((match) => match[1]))];
}
const functions = members("Functions");
sameNames(functions, Object.keys(m.f64), "interface Functions against m.f64");
sameNames(functions, Object.keys(m.f32), "interface Functions against m.f32");
for (const [group, type] of [
  ["highSpeed", "HighSpeedFunctions"], ["pipeFlow", "PipeFlowFunctions"],
  ["nozzle", "NozzleFunctions"], ["compression", "CompressionFunctions"],
  ["pipeline", "PipelineFunctions"],
]) {
  for (const precision of ["f64", "f32"]) {
    sameNames(members(type), Object.keys(m[group][precision]), `interface ${type} against ${group}.${precision}`);
  }
}
const compressible = members("Compressible");
sameNames(compressible, Object.keys(m), "interface Compressible against the loaded object");

// (d) The package file.
const pkg = JSON.parse(readFileSync(new URL("../js/package.json", import.meta.url), "utf8"));
if ("private" in pkg) fail("package.json: has private (the package is published to npm)");
if (pkg.publishConfig?.access !== "public") fail("package.json: publishConfig.access is not public");
if (pkg.name !== "@ricemath/fluid-compressible") fail("package.json: wrong name");
if (pkg.type !== "module") fail("package.json: type is not module");
if ("dependencies" in pkg) fail("package.json: has dependencies");

console.log(`types check: ${exported.length} exports, ${declared.length} declarations, ${functions.length + compressible.length} members match`);
