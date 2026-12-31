// Copyright (c) 2026 Kevin J. Rice
// Given assistant data, when checked through Python, then coverage, examples and search hold.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";

const python = process.env.ASSISTANT_PYTHON || "python3";
for (const mode of ["--self-test", ""]) {
  const result = spawnSync(
    python,
    [
      "tools/check_assistant.py",
      "pyrmathfluidcompressible",
      ...(mode ? [mode] : []),
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /assistant: good, 50 functions, \d+ questions/);
}
// Given an installed package, when opened as a resource, then its bytes equal the source.
const result = spawnSync(
  python,
  [
    "-c",
    `
from importlib.resources import files
from pathlib import Path
assert files("pyrmathfluidcompressible").joinpath("assistant.json").read_bytes() == Path("docs/assistant/functions.json").read_bytes()
print("assistant resource matches documentation")
`,
  ],
  { encoding: "utf8", timeout: 10000 },
);
assert.equal(result.status, 0, result.stdout + result.stderr);
// Given malformed entries or compiled exports, when checked, then errors stay observable.
const edges = spawnSync(
  python,
  [
    "-c",
    `
import copy
import json
import math
import runpy
from pathlib import Path
from types import ModuleType
import pyrmathfluidcompressible as package

check = runpy.run_path("tools/check_assistant.py")
data = json.loads(Path("docs/assistant/functions.json").read_text())
questions = [line.split("\\t") for line in Path("docs/assistant/questions.tsv").read_text().splitlines()]
functions = check["public"](package)
assert len(functions) == 50
fake = ModuleType("compiled_exports")
fake.__all__ = ["sin", "sin_f32"]
fake.sin = math.sin
fake.sin_f32 = math.sin
fake.helper = lambda: None
assert set(check["public"](fake)) == {"sin"}
for field, bad in [("group", "unknown"), ("summary", "Computes a value"), ("other_names", [])]:
    changed = copy.deepcopy(data)
    changed["functions"][0][field] = bad
    assert check["check"](changed, questions, functions), field
changed = copy.deepcopy(data)
changed["functions"].append(changed["functions"][0])
assert "twice" in "\\n".join(check["check"](changed, questions, functions))
for entry in data["functions"]:
    assert entry["forms"] == [entry["function"] + "_f32"]
    assert all(hasattr(package, form) for form in entry["forms"])
    assert entry["other_names"] and all(isinstance(name, str) for name in entry["other_names"])
    assert entry["outputs"][0]["unit"] in {"1", "rad"}
if "ASSISTANT_PYTHON" in __import__("os").environ:
    assert "site-packages" in Path(package.__file__).parts
print("assistant edge cases pass")
`,
  ],
  { encoding: "utf8", timeout: 10000 },
);
assert.equal(edges.status, 0, edges.stdout + edges.stderr);
console.log(
  "assistant scenarios: coverage, search, examples and package resource pass",
);
