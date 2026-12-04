import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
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
await test("Given metadata, when checked, then all 50 functions match", (): void => {
  sandbox((root): void => {
    assert.equal(run(root, "functions-json", "--check").status, 0);
    const metadata = JSON.parse(
      readFileSync(join(root, "excel/generated/functions.json"), "utf8"),
    ) as {
      functions: { id: string }[];
    };
    assert.equal(metadata.functions.length, 50);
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
      xml.replace("functions.html", "missing.html"),
      xml.replace("</OfficeApp>", "</Wrong>"),
      xml.replace("0.1.0.0", "9.9.9.9"),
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
