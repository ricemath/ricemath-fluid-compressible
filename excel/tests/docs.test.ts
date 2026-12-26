import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const marker = "<!-- expected output of excel/examples/example.ts -->";
const guidePath = new URL("../../docs/excel.md", import.meta.url);

function guide(): string {
  return readFileSync(guidePath, "utf8");
}

function block(document: string, language: string): string {
  const start = document.indexOf(`\n\`\`\`${language}\n`, document.indexOf(marker));
  assert.ok(start >= 0, `Missing ${language} block after ${marker}`);
  const content = start + language.length + 5;
  const end = document.indexOf("\n```", content);
  assert.ok(end >= 0, `Unclosed ${language} block`);
  return document.slice(content, end);
}

function checkOutput(document: string, actual: string): void {
  const expected = block(document, "text").split("\n");
  const lines = actual.trimEnd().split("\n");
  const offset = document.slice(0, document.indexOf(block(document, "text"))).split("\n").length;
  for (let index = 0; index < Math.max(expected.length, lines.length); index++) {
    assert.equal(lines[index], expected[index], `docs/excel.md line ${String(offset + index)}`);
  }
}

await test("Given the guide, when the example runs, then every output line matches", (): void => {
  const document = guide();
  const module = process.env.RICEMATH_FLUID_COMPRESSIBLE_WASM;
  assert.ok(module, "RICEMATH_FLUID_COMPRESSIBLE_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      fileURLToPath(new URL("../examples/example.ts", import.meta.url)),
      module,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  checkOutput(document, result.stdout);
});

await test("Given a changed output line, when compared, then the failure names its line", (): void => {
  const document = guide();
  const original = block(document, "text");
  const changed = document.replace(
    original,
    `changed output\n${original.split("\n").slice(1).join("\n")}`,
  );
  const offset = document.slice(0, document.indexOf(original)).split("\n").length;
  assert.throws(
    (): void => {
      checkOutput(changed, original);
    },
    { message: new RegExp(`docs/excel\\.md line ${String(offset)}`) },
  );
  assert.throws((): void => {
    checkOutput(document, `${original}\nextra line`);
  }, /docs\/excel\.md line/);
  assert.throws((): void => {
    checkOutput(document, original.split("\n").slice(0, -1).join("\n"));
  }, /docs\/excel\.md line/);
});

await test("Given the example source, when documented, then its TypeScript block is exact", (): void => {
  const source = readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8");
  assert.equal(block(guide(), "ts"), source.trimEnd());
});

await test("Given metadata, when the guide is read, then every id and argument is documented", (): void => {
  const document = guide();
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string; parameters: { name: string; description: string }[] }[] };
  for (const fn of metadata.functions) {
    const start = document.indexOf(`\n### \`${fn.id}\`\n`);
    assert.ok(start >= 0, fn.id);
    const ends = [document.indexOf("\n## ", start + 1), document.indexOf("\n### `", start + 1)];
    const section = document.slice(start, Math.min(...ends.filter((n): boolean => n > 0)));
    for (const label of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ]) {
      assert.ok(section.includes(`**${label}:**`), `${fn.id}: ${label}`);
    }
    assert.ok(section.includes(`\`=COMPRESSIBLE.${fn.id}(`), fn.id);
    assert.ok(document.includes(`(#${fn.id.toLowerCase()})`), `${fn.id}: index link`);
    for (const param of fn.parameters) {
      const row = section
        .split("\n")
        .find((line): boolean => line.includes(`| \`${param.name}\` |`));
      assert.ok(row, `${fn.id}: ${param.name}`);
      const limit = /^.*? \([^)]*\)(?:, |: )(.*)$/.exec(param.description)?.[1];
      assert.ok(limit !== undefined && row.includes(limit), `${fn.id}: ${param.name} limits`);
    }
  }
});

await test("Given the guide, when each example is replayed, then the shown result is the same", async (): Promise<void> => {
  const module = process.env.RICEMATH_FLUID_COMPRESSIBLE_WASM;
  assert.ok(module, "RICEMATH_FLUID_COMPRESSIBLE_WASM must name the wasm module");
  const { load } = await import("../../wasm/js/compressible.js");
  const { setEngine } = await import("../src/engine.ts");
  const flow = {
    ...((await import("../src/functions.ts")) as unknown as Record<
      string,
      (...args: number[]) => number | number[][]
    >),
    ...((await import("../src/uncertain.ts")) as unknown as Record<
      string,
      (...args: number[]) => (number | string)[][]
    >),
    ...((await import("../src/high_speed.ts")) as unknown as Record<
      string,
      (...args: number[]) => number | number[][]
    >),
    ...((await import("../src/nozzle_pipeline.ts")) as unknown as Record<
      string,
      (...args: number[]) => number | number[][]
    >),
  };
  setEngine(await load(readFileSync(module)));
  const document = guide().split("\n## Technical notes\n")[0] ?? "";
  const shown = new Set<string>();
  for (const line of document.split("\n")) {
    const match = /^\s*(=COMPRESSIBLE\.(\w+)\(([^)]*)\)) = (.*)$/.exec(line);
    if (match === null) continue;
    const [, formula = "", id = "", args = "", expected = ""] = match;
    const fn = flow[id.toLowerCase()];
    assert.ok(fn, `${id} is not a function`);
    let actual: string;
    try {
      // A text argument is in double quotes.
      const out = fn(
        ...args
          .split(",")
          .map((x): number =>
            x.startsWith('"') ? (x.slice(1, -1) as unknown as number) : Number(x),
          ),
      );
      // A function that returns one row is shown as its numbers, separated by a comma and a space.
      actual = Array.isArray(out)
        ? (out[0] ?? [])
            .map((x): string => (typeof x === "number" ? x.toPrecision(12) : x))
            .filter((x): boolean => x !== "")
            .join(", ")
        : out.toPrecision(12);
    } catch (error: unknown) {
      if (!(error instanceof Error)) throw error;
      actual = error.message;
    }
    assert.equal(actual, expected, `docs/excel.md example ${formula}`);
    shown.add(id);
  }
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const fn of metadata.functions) {
    assert.ok(shown.has(fn.id), `${fn.id} has no example`);
  }
});

await test("Given the guide, when read, then required sections and owner steps are present", (): void => {
  const document = guide();
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`\n## ${section}\n`), section);
  }
  for (const section of [
    "Status",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(document.includes(`\n### ${section}\n`), section);
  }
  assert.ok(document.includes("<!-- user-page -->"));
  assert.match(document, /These are owner steps; the gate does not run them/);
  assert.ok(!document.includes("TODO"));
  const readme = readFileSync(new URL("../../README.md", import.meta.url), "utf8");
  assert.ok(
    readme.includes(
      "[Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md)",
    ),
  );
});
