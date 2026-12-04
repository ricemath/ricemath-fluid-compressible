import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export function fromBits(bits: string): number | undefined {
  if (bits === "-") return undefined;
  assert.match(bits, /^[0-9a-f]{16}$/i);
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${bits}`));
  return view.getFloat64(0);
}

export function toBits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

export async function fixtures(name: string): Promise<Record<string, string>[]> {
  const text = await readFile(new URL(`../../../tests/fixtures/${name}`, import.meta.url), "utf8");
  const lines = text
    .trim()
    .split(/\r?\n/)
    .filter((line): boolean => !line.startsWith("#"));
  const header = lines.shift()?.split("\t");
  assert.ok(header);
  return lines.map((line): Record<string, string> => {
    const fields = line.split("\t");
    assert.equal(fields.length, header.length);
    return Object.fromEntries(header.map((key, i): [string, string] => [key, fields[i] ?? ""]));
  });
}

export async function results(): Promise<{ rows: string[][]; total: number }> {
  const path = process.env.RICEMATH_FLUID_COMPRESSIBLE_RESULTS;
  assert.ok(path, "RICEMATH_FLUID_COMPRESSIBLE_RESULTS must name the native results file");
  const lines = (await readFile(path, "utf8")).trim().split(/\r?\n/);
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`);
  const rows = lines.map((line): string[] => {
    const fields = line.split("\t");
    assert.equal(fields.length, 8);
    assert.equal(fields[0], "R");
    assert.ok(fields[1] === "f64" || fields[1] === "f32");
    return fields;
  });
  return { rows: rows.filter((row): boolean => row[1] === "f64"), total: rows.length };
}
