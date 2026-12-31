// Copyright (c) 2026 Kevin J. Rice
// Given assistant data, when checked through Python, then coverage, examples and search hold.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";

const python = process.env.ASSISTANT_PYTHON || "python3";
for (const mode of ["--self-test", ""]) {
  const result = spawnSync(python, ["tools/check_assistant.py", "pyrmathfluidcompressible", ...mode ? [mode] : []], { encoding: "utf8", timeout: 10000 });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /assistant: good, 50 functions, \d+ questions/);
}
// Given an installed package, when opened as a resource, then its bytes equal the source.
const result = spawnSync(python, ["-c", `
from importlib.resources import files
from pathlib import Path
assert files("pyrmathfluidcompressible").joinpath("assistant.json").read_bytes() == Path("docs/assistant/functions.json").read_bytes()
print("assistant resource matches documentation")
`], { encoding: "utf8", timeout: 10000 });
assert.equal(result.status, 0, result.stdout + result.stderr);
console.log("assistant scenarios: coverage, search, examples and package resource pass");
