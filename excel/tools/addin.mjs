import {
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  copyFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = fileURLToPath(new URL("../..", import.meta.url));
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  if (type.trim() === "(number | string)[][]") return { type: "any", dimensionality: "matrix" };
  const match = /^(number|string|boolean)((?:\[\]){0,2})$/.exec(type.trim());
  if (!match || match[2] === "[]") fail(`Unsupported metadata type: ${type}`);
  return { type: match[1], dimensionality: match[2] ? "matrix" : "scalar" };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const block of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\)\s*:\s*([^\{]+)\{/g,
    )) {
      const doc = block[1].replace(/^\s*\* ?/gm, "").trim();
      if (!doc.includes("@customfunction")) continue;
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      if (!id || !description) fail(`${id ?? block[2]}: missing description`);
      const parameters = block[3]
        .split(",")
        .filter((p) => p.trim())
        .map((param) => {
          const [name, type] = param.trim().split(/\s*:\s*/);
          const text = new RegExp(`@param\\s+${name}(?:[ \\t]+([^@]*))?(?=@|$)`)
            .exec(doc)?.[1]
            ?.trim();
          if (!text) fail(`${id}: missing @param text for ${name}`);
          return { name, description: text.replace(/\s+/g, " "), ...shape(type) };
        });
      functions.push({ id, name: id, description, parameters, result: shape(block[4]) });
    }
  }
  functions.sort((a, b) => a.id.localeCompare(b.id, "en"));
  if (!functions.length || new Set(functions.map((f) => f.id)).size !== functions.length)
    fail("Missing or duplicate function ids");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const expected = JSON.stringify(data, null, 2) + "\n";
  if (check) {
    const actual = read("excel/generated/functions.json").split("\n");
    const lines = expected.split("\n");
    const index = lines.findIndex((line, i) => line !== actual[i]);
    if (index !== -1 || lines.length !== actual.length) {
      const line = index === -1 ? lines.length : index;
      const id = lines
        .slice(0, line + 1)
        .join("\n")
        .match(/"id": "([^"]+)"/g)
        ?.at(-1);
      fail(`${id ?? "functions.json"}: differs at line ${line + 1}`);
    }
  } else {
    mkdirSync(resolve(root, "excel/generated"), { recursive: true });
    writeFileSync(resolve(root, "excel/generated/functions.json"), expected);
  }
}
function checkManifest() {
  const xml = read("excel/manifest.xml");
  const stack = [];
  // Accept the manifest's XML subset; declarations and external entities are forbidden.
  const clean = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/^<\?xml[^?]*\?>/, "");
  let end = 0;
  let roots = 0;
  for (const token of clean.matchAll(/<([^<>]+)>/g)) {
    const between = clean.slice(end, token.index);
    if (/[<>]/.test(between) || (!stack.length && between.trim())) fail("Malformed XML text");
    const tag = token[1];
    const name = /^\/?([\w:.-]+)/.exec(tag)?.[1];
    if (!name) fail("Malformed XML tag");
    if (tag.startsWith("/")) {
      if (tag !== `/${name}` || stack.pop() !== name) fail("Mismatched XML tag");
    } else {
      const attributes = tag.slice(name.length).replace(/\/$/, "");
      const attr = /\s+([\w:.-]+)\s*=\s*(?:"[^"<]*"|'[^'<]*')/g;
      if (attributes.replace(attr, "").trim()) fail("Malformed XML attribute");
      const names = [...attributes.matchAll(attr)].map((m) => m[1]);
      if (new Set(names).size !== names.length) fail("Duplicate XML attribute");
      if (!stack.length) roots++;
      if (!tag.endsWith("/")) stack.push(name);
    }
    end = token.index + token[0].length;
  }
  if (
    stack.length ||
    roots !== 1 ||
    clean.slice(end).trim() ||
    /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(clean)
  )
    fail("Malformed XML");
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml)) fail("Invalid manifest Id");
  if (!/<Namespace resid="Functions.Namespace"\s*\/>/.test(xml))
    fail("Invalid namespace reference");
  if (!/<bt:String\s+id="Functions.Namespace"\s+DefaultValue="COMPRESSIBLE"\s*\/>/.test(xml))
    fail("Invalid namespace");
  const version = JSON.parse(read("excel/package.json")).version + ".0";
  if (!xml.includes(`<Version>${version}</Version>`)) fail("Invalid manifest Version");
  const resources = [
    ...xml.matchAll(/<(?:bt:Url|SourceLocation)\b[^>]*\b(?:DefaultValue|DefaultUrl)="([^"]+)"/g),
  ].map((m) => m[1]);
  if (resources.length < 3) fail("Missing manifest URLs");
  const files = new Set(["excel/src/functions.html", "excel/generated/functions.json"]);
  for (const resource of resources) {
    const url = new URL(resource);
    const path = url.pathname.slice(1);
    if (
      url.origin !== "https://localhost:3000" ||
      !files.has(path) ||
      !existsSync(resolve(root, path))
    )
      fail(`Missing manifest resource: ${resource}`);
  }
  const ids = new Set([...xml.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]));
  for (const ref of xml.matchAll(/\bresid="([^"]+)"/g))
    if (!ids.has(ref[1])) fail(`Missing resource id: ${ref[1]}`);
}
function build(out) {
  checkManifest();
  functionsJson(true);
  execFileSync("tsc", ["-p", "excel/tsconfig.json", "--rootDir", ".", "--outDir", out], {
    cwd: root,
    stdio: "inherit",
  });
  const copy = (source, target = source) => {
    const dest = resolve(out, target);
    mkdirSync(dirname(dest), { recursive: true });
    copyFileSync(resolve(root, source), dest);
  };
  for (const file of [
    "wasm/js/compressible.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
  ])
    copy(file);
  copy("excel/manifest.xml", "manifest.xml");
  const wasm = "target/wasm/ricemath_fluid_compressible_wasm.wasm";
  if (existsSync(resolve(root, wasm)))
    copy(wasm, "excel/src/ricemath_fluid_compressible_wasm.wasm");
  else console.log("SKIPPED: wasm module is not built; build the wasm target before sideloading");
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) checkManifest();
  else if (command === "build" && argument) build(resolve(argument));
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
