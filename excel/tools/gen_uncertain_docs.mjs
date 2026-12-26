// Writes the "Uncertainty" section of docs/excel.md from excel/generated/functions.json and the
// plain sections of the guide. Usage: node --experimental-strip-types excel/tools/gen_uncertain_docs.mjs <module.wasm>
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/compressible.js";
import { setEngine } from "../src/engine.ts";
import * as uncertain from "../src/uncertain.ts";

const root = fileURLToPath(new URL("../..", import.meta.url));
const guidePath = resolve(root, "docs/excel.md");
let guide = readFileSync(guidePath, "utf8");
setEngine(await load(readFileSync(process.argv[2])));
const meta = JSON.parse(readFileSync(resolve(root, "excel/generated/functions.json"), "utf8"));
const start = "<!-- uncertain:start -->\n";
const end = "<!-- uncertain:end -->\n";
const body = (id) => {
  const s = guide.indexOf(`\n### \`${id}\`\n`);
  if (s < 0) throw new Error(`no plain section for ${id}`);
  const e = guide.indexOf("\n### `", s + 1);
  return guide.slice(s, e);
};
const cell = (x) => (typeof x === "number" ? x.toPrecision(12) : x);
let sections = "";
let index = "";
const ids = meta.functions.filter((f) => f.id.endsWith("_U")).map((f) => f.id);
for (const f of meta.functions.filter((f) => f.id.endsWith("_U"))) {
  const plainId = f.id.slice(0, -2);
  const plain = body(plainId);
  const page = readFileSync(resolve(root, "docs/pages/functions.md"), "utf8");
  const at = page.indexOf(`\n### ${f.id.toLowerCase()}\n`);
  // The paragraph is the one of docs/pages/functions.md, word for word.
  const words = /\*\*In plain words:\*\* (.*)/.exec(page.slice(at))[1];
  const rows = [...plain.matchAll(/^ {2}\| `(\w+)` \|.*$/gm)].map((m) => m[0]);
  const names = rows.map((r) => /`(\w+)`/.exec(r)[1]);
  const example = /=COMPRESSIBLE\.\w+\(([^)]*)\)/.exec(
    plain.slice(plain.indexOf("**Example:**")),
  )[1];
  const args = example.split(",").map(Number);
  const disc = names.filter((n) => n === "regime" || n === "branch");
  const inputs = names.filter((n) => !disc.includes(n));
  const stds = args
    .slice(0, inputs.length)
    .map((a) => Number((0.001 * (Math.abs(a) || 1)).toPrecision(1)));
  const call = [...args.slice(0, inputs.length), ...stds, ...args.slice(inputs.length)];
  const result = uncertain[f.id.toLowerCase()](...call);
  const shown = (result[0] ?? [])
    .map(cell)
    .filter((x) => x !== "")
    .join(", ");
  const callNames = [...inputs, ...inputs.map((n) => `${n}_std_dev`), ...disc].join(", ");
  index += `| [\`${f.id}\`](#${f.id.toLowerCase()}) | ${plainId} with the standard deviation of each input. |\n`;
  const table = [
    ...rows.filter((r) => inputs.includes(/`(\w+)`/.exec(r)[1])),
    ...inputs.map(
      (n) =>
        `  | \`${n}_std_dev\` | number | same as \`${n}\` | The standard deviation of \`${n}\`. An empty cell counts as 0. | finite and at least 0. |`,
    ),
    ...rows.filter((r) => disc.includes(/`(\w+)`/.exec(r)[1])),
  ];
  sections += `
### \`${f.id}\`

**In plain words:** ${words}

- **Call:** \`=COMPRESSIBLE.${f.id}(${callNames})\`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
${table.join("\n")}

- **Result:** One row of three cells: the value (the same number as \`${plainId}\`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says \`near_limit: <input>\` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are \`#N/A\` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell \`#NUM!\`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell \`#NUM!\`). The text names std_dev.
- **Example:**

  \`\`\`text
  =COMPRESSIBLE.${f.id}(${call.join(",")}) = ${shown}
  \`\`\`

- **Method:** First-order propagation of the standard deviations with the partial derivatives of \`${plainId}\`.
`;
}
const section = `${start}## Uncertainty

A cell holds one number, so the name of a plain function cannot also take a standard deviation. Beside each function that has an uncertain form, the guide lists a function with the same name and the suffix \`_U\`. The arguments are the inputs in the same order, then one standard deviation for each input in the same order. A discrete input (\`regime\` or \`branch\`) has no standard deviation and stays last. An empty standard deviation cell counts as 0. The result is one row: value, std_dev and a note. Existing formulas do not change.

Plain and uncertain call side by side:

\`\`\`text
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2)
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO_U(1.4,2,0.002,0.02)
\`\`\`

The functions without an uncertain form in this add-in (the conical shock, shock polar, reflection and vibrating gas functions of the X28 group) are in the list at the end of the section "Accuracy".

| Function | Meaning |
| --- | --- |
${index}${sections}
${end}`;
if (guide.includes(start))
  guide =
    guide.slice(0, guide.indexOf(start)) + section + guide.slice(guide.indexOf(end) + end.length);
else guide = guide.replace("\n## Errors\n", `\n${section}\n## Errors\n`);
writeFileSync(guidePath, guide);
console.log(`${ids.length} sections`);
