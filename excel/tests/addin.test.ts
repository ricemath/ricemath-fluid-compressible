import assert from "node:assert/strict";
import { cpSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

function sandbox(check: (root: string) => void): void {
  const root = mkdtempSync(join(tmpdir(), "compressible-addin-"));
  try {
    cpSync(new URL("..", import.meta.url), join(root, "excel"), { recursive: true });
    check(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
function run(root: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(root, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
    timeout: 10000,
  });
}
<<<<<<< HEAD
await test("Given metadata, when checked, then all 117 functions match", (): void => {
=======
await test("Given metadata, when checked, then all 96 functions match", (): void => {
>>>>>>> f72bf4ee8d9bf7b93834a44ec3622fe26a603b39
  sandbox((root): void => {
    assert.equal(run(root, "functions-json", "--check").status, 0);
    const metadata = JSON.parse(
      readFileSync(join(root, "excel/generated/functions.json"), "utf8"),
    ) as {
      functions: { id: string }[];
    };
<<<<<<< HEAD
    assert.equal(metadata.functions.length, 117);
=======
    assert.equal(metadata.functions.length, 96);
>>>>>>> f72bf4ee8d9bf7b93834a44ec3622fe26a603b39
  });
});
await test("Given changed param text, when checked, then the function and line are named", (): void => {
  sandbox((root): void => {
    const path = join(root, "excel/src/functions.ts");
    const source = readFileSync(path, "utf8");
    writeFileSync(path, source.replace("@param gamma Ratio", "@param gamma Changed ratio"));
    const result = run(root, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /ISENTROPIC_TEMPERATURE_RATIO.*line/);
    for (const replacement of ["@param gamma", ""]) {
      writeFileSync(path, source.replace(/@param gamma[^\n]*/, replacement));
      assert.notEqual(run(root, "functions-json").status, 0);
    }
    writeFileSync(
      path,
      source.replace("Stagnation temperature ratio T0/T in isentropic flow.", ""),
    );
    assert.match(String(run(root, "functions-json").stderr), /ISENTROPIC_TEMPERATURE_RATIO/);
  });
});
await test("Given a manifest, when checked, then bad namespace, resources and XML fail", (): void => {
  sandbox((root): void => {
    const path = join(root, "excel/manifest.xml");
    const xml = readFileSync(path, "utf8");
    assert.equal(run(root, "check-manifest").status, 0);
    for (const bad of [
      xml.replace("COMPRESSIBLE", "WRONG"),
      xml.replace("https://localhost", "http://localhost"),
      xml.replace('Namespace resid="Functions.Namespace"', 'Namespace resid="Functions.Page"'),
      xml.replace("functions.html", "missing.html"),
      xml.replace("</OfficeApp>", "</Wrong>"),
      xml.replace("0.1.2.0", "9.9.9.9"),
    ]) {
      writeFileSync(path, bad);
      assert.notEqual(run(root, "check-manifest").status, 0);
    }
  });
});
await test("Given registration, when readied in Node, then exactly the metadata ids associate", async (): Promise<void> => {
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  const { registrations } = await import("../src/register.ts");
  assert.deepEqual(
    Object.keys(registrations).sort(),
    metadata.functions.map((f): string => f.id).sort(),
  );
});

await test("Given a ready host, when registered, then wasm loads before every association", async (): Promise<void> => {
  const path = process.env.RICEMATH_FLUID_COMPRESSIBLE_WASM;
  assert.ok(path, "RICEMATH_FLUID_COMPRESSIBLE_WASM must name the wasm module");
  const associated = new Map<string, (...args: number[]) => number>();
  const host = globalThis as typeof globalThis & { CustomFunctions?: unknown };
  const originalFetch = globalThis.fetch;
  const originalFunctions = host.CustomFunctions;
  host.CustomFunctions = {
    associate: (id: string, fn: (...args: number[]) => number): void => {
      associated.set(id, fn);
    },
    Error,
    ErrorCode: { invalidNumber: "#NUM!", notAvailable: "#N/A", invalidValue: "#VALUE!" },
  };
  globalThis.fetch = (): Promise<Response> => Promise.resolve(new Response(readFileSync(path)));
  try {
    const { register } = await import("../src/register.ts");
    await register();
<<<<<<< HEAD
    assert.equal(associated.size, 117);
=======
    assert.equal(associated.size, 96);
>>>>>>> f72bf4ee8d9bf7b93834a44ec3622fe26a603b39
    const fn = associated.get("ISENTROPIC_TEMPERATURE_RATIO");
    assert.ok(fn);
    assert.equal(fn(1.4, 0), 1);
    assert.throws((): number => fn(0, 1), /#NUM!/);
  } finally {
    globalThis.fetch = originalFetch;
    host.CustomFunctions = originalFunctions;
  }
});
await test("Given build inputs, when built, then compiled sources and resources exist", (): void => {
  sandbox((root): void => {
    cpSync(new URL("../../wasm/js", import.meta.url), join(root, "wasm/js"), { recursive: true });
    const out = join(root, "dist");
    const result = run(root, "build", out);
    assert.equal(result.status, 0, String(result.stderr));
    for (const file of [
      "excel/src/register.js",
      "excel/src/functions.js",
      "excel/src/engine.js",
      "wasm/js/compressible.js",
      "excel/src/functions.html",
      "excel/generated/functions.json",
      "manifest.xml",
    ])
      assert.ok(existsSync(join(out, file)), file);
    assert.match(String(result.stdout), /SKIPPED: wasm module is not built/);
  });
});
