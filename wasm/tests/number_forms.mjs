// @generated number-form regions: tools/wasm/gen_number_forms.py; other code is maintained by hand.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load, CompressibleError } from "../js/compressible.js";

const flow = await load(readFileSync(process.argv[2]));
assert.equal(typeof flow.f64.isentropicTemperatureRatioF32, "function");
assert.equal(typeof flow.f64.isentropicTemperatureRatioRatio, "function");
assert.throws(() => flow.f64.isentropicTemperatureRatioRatio(9007199254740993n, 2n), CompressibleError);



/** @param {any} value @returns {any} */
function single(value) {
  if (typeof value === "number") return Math.fround(value);
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, single(v)]));
  return value;
}

// @generated number forms examples
const examples = [
  ["", "fannoTemperatureRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "fannoPressureRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "fannoDensityRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "fannoVelocityRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "fannoTotalPressureRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "fannoFrictionParameter", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "fannoMachFromFrictionParameter", [7/5, 0/1, 0], [{num: 7n, den: 5n}, {num: 0n, den: 1n}, 0], [0, 1], "rounded", null],
  ["", "fannoMachFromTotalPressureRatio", [7/5, 27/16, 1], [{num: 7n, den: 5n}, {num: 27n, den: 16n}, 1], [0, 1], "rounded", null],
  ["", "fannoMachFromTemperatureRatio", [7/5, 2/3], [{num: 7n, den: 5n}, {num: 2n, den: 3n}], [0, 1], "rounded", null],
  ["", "fannoMachFromPressureRatio", [3/1, 1/1], [{num: 3n, den: 1n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["", "isentropicTemperatureRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "isentropicPressureRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "isentropicDensityRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "isentropicAreaRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "isentropicMachFromTemperatureRatio", [7/5, 9/5], [{num: 7n, den: 5n}, {num: 9n, den: 5n}], [0, 1], "rounded", null],
  ["", "isentropicMachFromPressureRatio", [7/5, 1/1], [{num: 7n, den: 5n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["", "isentropicMachFromDensityRatio", [7/5, 1/1], [{num: 7n, den: 5n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["", "isentropicMachFromAreaRatio", [7/5, 27/16, 1], [{num: 7n, den: 5n}, {num: 27n, den: 16n}, 1], [0, 1], "-", null],
  ["", "normalShockMach", [7/5, 1/1], [{num: 7n, den: 5n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["", "normalShockPressureRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "normalShockDensityRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "normalShockTemperatureRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "normalShockTotalPressureRatio", [7/5, 1/1], [{num: 7n, den: 5n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["", "normalShockPitotRatio", [3/1, 1/1], [{num: 3n, den: 1n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["", "normalShockMachFromPressureRatio", [2/1, 5/1], [{num: 2n, den: 1n}, {num: 5n, den: 1n}], [0, 1], "rounded", null],
  ["", "normalShockMachFromDensityRatio", [2/1, 2/1], [{num: 2n, den: 1n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "normalShockMachFromTemperatureRatio", [2/1, 5/2], [{num: 2n, den: 1n}, {num: 5n, den: 2n}], [0, 1], "rounded", null],
  ["", "normalShockMachFromDownstreamMach", [2/1, 3/4], [{num: 2n, den: 1n}, {num: 3n, den: 4n}], [0, 1], "rounded", null],
  ["", "normalShockMachFromTotalPressureRatio", [7/5, 1/1], [{num: 7n, den: 5n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["", "obliqueShockDeflection", [7/5, 2/1, 4/5], [{num: 7n, den: 5n}, {num: 2n, den: 1n}, {num: 4n, den: 5n}], [0, 1, 2], "rounded", null],
  ["", "obliqueShockDownstreamMach", [7/5, 2/1, 4/5], [{num: 7n, den: 5n}, {num: 2n, den: 1n}, {num: 4n, den: 5n}], [0, 1, 2], "rounded", null],
  ["", "obliqueShockMaxDeflection", [7/5, 1/1], [{num: 7n, den: 5n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["", "obliqueShockMaxDeflectionWaveAngle", [7/5, 1/1], [{num: 7n, den: 5n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["", "obliqueShockSonicWaveAngle", [7/5, 1/1], [{num: 7n, den: 5n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["", "obliqueShockSonicDeflection", [7/5, 1/1], [{num: 7n, den: 5n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["", "obliqueShockWaveAngle", [7/5, 2/1, 0/1, 0], [{num: 7n, den: 5n}, {num: 2n, den: 1n}, {num: 0n, den: 1n}, 0], [0, 1, 2], "-", null],
  ["", "prandtlMeyerAngle", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "prandtlMeyerMaxAngle", [7/5], [{num: 7n, den: 5n}], [0], "rounded", null],
  ["", "prandtlMeyerMach", [7/5, 1/2], [{num: 7n, den: 5n}, {num: 1n, den: 2n}], [0, 1], "rounded", null],
  ["", "expansionFanMach", [7/5, 2/1, 1/10], [{num: 7n, den: 5n}, {num: 2n, den: 1n}, {num: 1n, den: 10n}], [0, 1, 2], "rounded", null],
  ["", "machAngle", [2/1], [{num: 2n, den: 1n}], [0], "rounded", null],
  ["", "rayleighPressureRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "rayleighTemperatureRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "rayleighDensityRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "rayleighVelocityRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "rayleighTotalTemperatureRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "rayleighTotalPressureRatio", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["", "rayleighMachFromTotalTemperatureRatio", [7/5, 9/10, 0], [{num: 7n, den: 5n}, {num: 9n, den: 10n}, 0], [0, 1], "rounded", null],
  ["", "rayleighMachFromTotalPressureRatio", [7/5, 11/10, 1], [{num: 7n, den: 5n}, {num: 11n, den: 10n}, 1], [0, 1], "rounded", null],
  ["", "rayleighMachFromPressureRatio", [7/5, 4/11], [{num: 7n, den: 5n}, {num: 4n, den: 11n}], [0, 1], "rounded", null],
  ["highSpeed", "conicalShockFlowTaylorMaccoll", [7/5, 2/1, 7/10], [{num: 7n, den: 5n}, {num: 2n, den: 1n}, {num: 7n, den: 10n}], [0, 1, 2], "rounded", null],
  ["highSpeed", "conicalShockMaxConeAngleTaylorMaccoll", [7/5, 2/1], [{num: 7n, den: 5n}, {num: 2n, den: 1n}], [0, 1], "rounded", null],
  ["highSpeed", "conicalShockWaveAngleTaylorMaccoll", [7/5, 2/1, 1/5, 0], [{num: 7n, den: 5n}, {num: 2n, den: 1n}, {num: 1n, den: 5n}, 0], [0, 1, 2], "-", null],
  ["highSpeed", "obliqueShockRegularReflection", [7/5, 3/1, 1/2, 0], [{num: 7n, den: 5n}, {num: 3n, den: 1n}, {num: 1n, den: 2n}, 0], [0, 1, 2], "rounded", null],
  ["highSpeed", "endWallReflectedShockPressureRatio", [7/5, 1/1], [{num: 7n, den: 5n}, {num: 1n, den: 1n}], [0, 1], "rounded", null],
  ["highSpeed", "shockPolarVelocity", [7/5, 2/1, 4/5], [{num: 7n, den: 5n}, {num: 2n, den: 1n}, {num: 4n, den: 5n}], [0, 1, 2], "rounded", null],
  ["highSpeed", "shockPolarPressure", [7/5, 2/1, 4/5], [{num: 7n, den: 5n}, {num: 2n, den: 1n}, {num: 4n, den: 5n}], [0, 1, 2], "rounded", null],
  ["highSpeed", "vibrationalGamma", [7/5, 3055/1, 1500/1], [{num: 7n, den: 5n}, {num: 3055n, den: 1n}, {num: 1500n, den: 1n}], [0, 1, 2], "rounded", null],
  ["highSpeed", "vibrationalIsentropicMach", [7/5, 3055/1, 1000/1, 300/1], [{num: 7n, den: 5n}, {num: 3055n, den: 1n}, {num: 1000n, den: 1n}, {num: 300n, den: 1n}], [0, 1, 2, 3], "rounded", null],
  ["highSpeed", "vibrationalIsentropicPressureRatio", [7/5, 3055/1, 500/1, 500/1], [{num: 7n, den: 5n}, {num: 3055n, den: 1n}, {num: 500n, den: 1n}, {num: 500n, den: 1n}], [0, 1, 2, 3], "rounded", null],
  ["highSpeed", "vibrationalNormalShock", [7/5, 3055/1, 5/1, 300/1], [{num: 7n, den: 5n}, {num: 3055n, den: 1n}, {num: 5n, den: 1n}, {num: 300n, den: 1n}], [0, 1, 2, 3], "rounded", null],
  ["pipeFlow", "isothermalChokePressureRatio", [0/1], [{num: 0n, den: 1n}], [0], "rounded", null],
  ["pipeFlow", "isothermalMassFlux", [500000/1, 450000/1, 300/1, 5741/20, 1/50, 100/1, 1/20], [{num: 500000n, den: 1n}, {num: 450000n, den: 1n}, {num: 300n, den: 1n}, {num: 5741n, den: 20n}, {num: 1n, den: 50n}, {num: 100n, den: 1n}, {num: 1n, den: 20n}], [0, 1, 2, 3, 4, 5, 6], "rounded", null],
  ["pipeFlow", "isothermalOutletPressure", [500000/1, 2928/25, 300/1, 5741/20, 1/50, 100/1, 1/20], [{num: 500000n, den: 1n}, {num: 2928n, den: 25n}, {num: 300n, den: 1n}, {num: 5741n, den: 20n}, {num: 1n, den: 50n}, {num: 100n, den: 1n}, {num: 1n, den: 20n}], [0, 1, 2, 3, 4, 5, 6], "rounded", null],
  ["pipeFlow", "isothermalInletPressure", [450000/1, 2928/25, 300/1, 5741/20, 1/50, 100/1, 1/20], [{num: 450000n, den: 1n}, {num: 2928n, den: 25n}, {num: 300n, den: 1n}, {num: 5741n, den: 20n}, {num: 1n, den: 50n}, {num: 100n, den: 1n}, {num: 1n, den: 20n}], [0, 1, 2, 3, 4, 5, 6], "rounded", null],
  ["pipeFlow", "adiabaticMassFlux", [7/5, 300000/1, 300/1, 250000/1, 5741/20, 16/1], [{num: 7n, den: 5n}, {num: 300000n, den: 1n}, {num: 300n, den: 1n}, {num: 250000n, den: 1n}, {num: 5741n, den: 20n}, {num: 16n, den: 1n}], [0, 1, 2, 3, 4, 5], "rounded", null],
  ["pipeFlow", "volumetricFlowAtReference", [1/1, 5741/20, 101325/1, 5463/20], [{num: 1n, den: 1n}, {num: 5741n, den: 20n}, {num: 101325n, den: 1n}, {num: 5463n, den: 20n}], [0, 1, 2, 3], "exact", {num: 10454361n, den: 13510000n}],
  ["nozzle", "massFlowParameter", [1/1, 7/5], [{num: 1n, den: 1n}, {num: 7n, den: 5n}], [0, 1], "rounded", null],
  ["nozzle", "chokedFlowParameter", [7/5], [{num: 7n, den: 5n}], [0], "rounded", null],
  ["nozzle", "massFlow", [1/1000, 1/1, 1000000/1, 300/1, 7/5, 5741/20], [{num: 1n, den: 1000n}, {num: 1n, den: 1n}, {num: 1000000n, den: 1n}, {num: 300n, den: 1n}, {num: 7n, den: 5n}, {num: 5741n, den: 20n}], [0, 1, 2, 3, 4, 5], "rounded", null],
  ["nozzle", "chokedMassFlow", [1/1000, 1000000/1, 300/1, 7/5, 5741/20], [{num: 1n, den: 1000n}, {num: 1000000n, den: 1n}, {num: 300n, den: 1n}, {num: 7n, den: 5n}, {num: 5741n, den: 20n}], [0, 1, 2, 3, 4], "rounded", null],
  ["nozzle", "throatAreaForMassFlow", [466671063102127/200000000000000, 1000000/1, 300/1, 7/5, 5741/20], [{num: 466671063102127n, den: 200000000000000n}, {num: 1000000n, den: 1n}, {num: 300n, den: 1n}, {num: 7n, den: 5n}, {num: 5741n, den: 20n}], [0, 1, 2, 3, 4], "rounded", null],
  ["nozzle", "criticalPressureRatio", [7/5], [{num: 7n, den: 5n}], [0], "rounded", null],
  ["nozzle", "dischargeMassFlow", [1/1000, 1000000/1, 300/1, 800000/1, 7/5, 5741/20, 1/1], [{num: 1n, den: 1000n}, {num: 1000000n, den: 1n}, {num: 300n, den: 1n}, {num: 800000n, den: 1n}, {num: 7n, den: 5n}, {num: 5741n, den: 20n}, {num: 1n, den: 1n}], [0, 1, 2, 3, 4, 5, 6], "rounded", null],
  ["nozzle", "pressureRatios", [2/1, 7/5], [{num: 2n, den: 1n}, {num: 7n, den: 5n}], [0, 1], "rounded", null],
  ["nozzle", "regime", [2/1, 7/10, 7/5], [{num: 2n, den: 1n}, {num: 7n, den: 10n}, {num: 7n, den: 5n}], [0, 1, 2], "rounded", null],
  ["nozzle", "shockLocation", [2/1, 7/10, 7/5], [{num: 2n, den: 1n}, {num: 7n, den: 10n}, {num: 7n, den: 5n}], [0, 1, 2], "rounded", null],
  ["nozzle", "thrustCoefficient", [2/1, 0/1, 7/5], [{num: 2n, den: 1n}, {num: 0n, den: 1n}, {num: 7n, den: 5n}], [0, 1, 2], "rounded", null],
  ["nozzle", "thrust", [1/1000, 1000000/1, 3/2], [{num: 1n, den: 1000n}, {num: 1000000n, den: 1n}, {num: 3n, den: 2n}], [0, 1, 2], "rounded", null],
  ["nozzle", "characteristicVelocity", [3000/1, 6/5, 400/1], [{num: 3000n, den: 1n}, {num: 6n, den: 5n}, {num: 400n, den: 1n}], [0, 1, 2], "rounded", null],
  ["nozzle", "specificImpulse", [3/2, 1500/1], [{num: 3n, den: 2n}, {num: 1500n, den: 1n}], [0, 1], "rounded", null],
  ["compression", "isothermalWorkCompression", [100000/1, 1000000/1, 300/1, 1/1], [{num: 100000n, den: 1n}, {num: 1000000n, den: 1n}, {num: 300n, den: 1n}, {num: 1n, den: 1n}], [0, 1, 2, 3], "rounded", null],
  ["compression", "isentropicWorkCompression", [300/1, 7/5, 100000/1, 1000000/1, 1/1, 39/50], [{num: 300n, den: 1n}, {num: 7n, den: 5n}, {num: 100000n, den: 1n}, {num: 1000000n, den: 1n}, {num: 1n, den: 1n}, {num: 39n, den: 50n}], [0, 1, 2, 3, 4, 5], "rounded", null],
  ["compression", "isentropicTRiseCompression", [1434/5, 54050/1, 432400/1, 7/5, 1/1], [{num: 1434n, den: 5n}, {num: 54050n, den: 1n}, {num: 432400n, den: 1n}, {num: 7n, den: 5n}, {num: 1n, den: 1n}], [0, 1, 2, 3, 4], "rounded", null],
  ["compression", "polytropicExponent", [7/5, 39/50], [{num: 7n, den: 5n}, {num: 39n, den: 50n}], [0, 1], "rounded", null],
  ["compression", "polytropicEfficiencyFromExponent", [7/5, 7890173410404623/5000000000000000], [{num: 7n, den: 5n}, {num: 7890173410404623n, den: 5000000000000000n}], [0, 1], "rounded", null],
  ["compression", "isentropicEfficiencyFromPolytropic", [10/1, 7/5, 39/50], [{num: 10n, den: 1n}, {num: 7n, den: 5n}, {num: 39n, den: 50n}], [0, 1, 2], "rounded", null],
  ["compression", "polytropicEfficiencyFromIsentropic", [10/1, 7/5, 39/50], [{num: 10n, den: 1n}, {num: 7n, den: 5n}, {num: 39n, den: 50n}], [0, 1, 2], "rounded", null],
  ["compression", "compressionPower", [1000/1, 2/1], [{num: 1000n, den: 1n}, {num: 2n, den: 1n}], [0, 1], "exact", {num: 2000n, den: 1n}],
  ["compression", "compressionPowerMass", [1000/1, 1/2, 2/1], [{num: 1000n, den: 1n}, {num: 1n, den: 2n}, {num: 2n, den: 1n}], [0, 1, 2], "exact", {num: 4000n, den: 1n}],
];
// end number forms examples

let calls = 0;
for (const [group, name, args, ratios, indices, ratio, exact] of examples) {
  const base = group ? flow[group] : flow;
  for (const precision of ["f64", "f32"]) {
    assert.equal(typeof base[precision][name + "F32"], "function", name);
    assert.deepEqual(base[precision][name + "F32"](...args), single(base.f32[name](...args.map(single))), name + "F32");
    calls++;
    if (ratio === "-") {
      assert.equal(base[precision][name + "Ratio"], undefined, name);
      continue;
    }
    const numbers = ratios.map((v, i) => indices.includes(i) ? Number(v.num) / Number(v.den) : v);
    assert.deepEqual(base[precision][name + "Ratio"](...ratios), exact ?? base.f64[name](...numbers), name + "Ratio");
    const integers = ratios.map((v, i) => indices.includes(i) ? v.num / v.den : v);
    const integerNumbers = integers.map((v) => typeof v === "bigint" ? Number(v) : v);
    // Truncated table examples may leave the physical domain; both routes must agree on the error.
    let expected;
    try { expected = base.f64[name](...integerNumbers); } catch (error) {
      assert.throws(() => base[precision][name + "Ratio"](...integers), (e) => e instanceof CompressibleError && e.status === error.status);
    }
    if (expected !== undefined) {
      const got = base[precision][name + "Ratio"](...integers);
      if (!exact) assert.deepEqual(got, expected, name + " integer");
      else assert.equal(Number(got.num) / Number(got.den), expected);
    }
    const bad = [...ratios];
    bad[indices[0]] = 9007199254740993n;
    if (!exact) assert.throws(() => base[precision][name + "Ratio"](...bad), /losing an integer/, name);
    bad[indices[0]] = { num: 1n, den: 0n };
    assert.throws(() => base[precision][name + "Ratio"](...bad), /denominator/, name);
    bad[indices[0]] = 1n << 63n;
    assert.throws(() => base[precision][name + "Ratio"](...bad), /64-bit/, name);
    calls += 4;
  }
}

// Read the authoritative table independently: a missing generated case or binding is a failure.
const table = readFileSync(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8").trim().split("\n");
const header = table.shift().split("\t");
const page = readFileSync(new URL("../js/README.md", import.meta.url), "utf8");
const compact = (s) => s.replaceAll("_", "").toLowerCase();
for (const line of table) {
  const row = Object.fromEntries(line.split("\t").map((v, i) => [header[i], v]));
  const matching = examples.find(([group, name]) => compact(name) === compact(row.function)
    || (group === "nozzle" && compact("nozzle_" + name) === compact(row.function)));
  if (matching) assert.equal(matching[5], row.ratio, row.function + " ratio table flag");
  if (!matching) assert.ok(page.includes("`" + row.function + "`"), "undocumented omission: " + row.function);
}
const pipelineInput = { sg: 0.6, tAvg: 288.7, length: 1000, diameter: 0.3, p1: 1e6, p2: 9e5 };
for (const name of ["flow", "flowAll", "inletPressure", "outletPressure", "length", "diameter"]) {
  const args = name === "flowAll" ? [pipelineInput] : name === "flow" ? ["weymouth", pipelineInput] : ["weymouth", pipelineInput, 1];
  assert.deepEqual(flow.pipeline.f64[name + "F32"](...args), single(flow.pipeline.f32[name](...args.map(single))));
  assert.equal(flow.pipeline.f64[name + "Ratio"], undefined);
}
assert.throws(() => flow.f64.isentropicTemperatureRatioF32(1.4, Number.MAX_VALUE), CompressibleError);
assert.deepEqual(flow.compression.f64.compressionPowerRatio(9007199254740993n, 1n), { num: 9007199254740993n, den: 1n });
assert.deepEqual(flow.compression.f64.compressionPowerRatio({num: -6n, den: -4n}, 2n), {num: 3n, den: 1n});
assert.equal(flow.f64.isentropicTemperatureRatioRatio({num: 14n, den: 10n}, 2n), flow.f64.isentropicTemperatureRatio(1.4, 2));
assert.throws(() => flow.f64.isentropicTemperatureRatioRatio(1.4, 2n), CompressibleError);
assert.throws(() => flow.f64.isentropicTemperatureRatioRatio(7n, 2n, 1n), /argument count/);
console.log(`wasm number forms: ${calls} example and edge calls; table coverage good`);
