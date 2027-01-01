import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load, CompressibleError } from "../js/compressible.js";

const flow = await load(readFileSync(process.argv[2]));
assert.equal(typeof flow.f64.isentropicTemperatureRatioF32, "function");
assert.equal(typeof flow.f64.isentropicTemperatureRatioRatio, "function");
assert.throws(() => flow.f64.isentropicTemperatureRatioRatio(9007199254740993n, 2n), CompressibleError);
