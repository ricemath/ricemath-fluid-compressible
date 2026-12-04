// Example for docs/excel.md.
// Usage: node --experimental-strip-types excel/examples/example.ts <wasm module>
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/compressible.js";
import { setEngine } from "../src/engine.ts";
import * as flow from "../src/functions.ts";

function wasmPath(): string {
  const path = process.argv[2];
  if (path === undefined || path.length === 0) {
    throw new Error(
      "usage: node --experimental-strip-types excel/examples/example.ts <wasm module>",
    );
  }
  return path;
}

function show(formula: string, value: () => number): void {
  try {
    console.log(`${formula} = ${value().toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} = ${error.message}`);
  }
}

setEngine(await load(readFileSync(wasmPath())));

show("=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2)", (): number =>
  flow.isentropic_pressure_ratio(1.4, 2),
);
show("=COMPRESSIBLE.NORMAL_SHOCK_MACH(1.4,2)", (): number => flow.normal_shock_mach(1.4, 2));
show("=COMPRESSIBLE.FANNO_FRICTION_PARAMETER(1.4,2)", (): number =>
  flow.fanno_friction_parameter(1.4, 2),
);
show("=COMPRESSIBLE.PRANDTL_MEYER_ANGLE(1.4,2)", (): number => flow.prandtl_meyer_angle(1.4, 2));
show("=COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO(1.4,2)", (): number =>
  flow.rayleigh_temperature_ratio(1.4, 2),
);
show("=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1,2)", (): number =>
  flow.isentropic_pressure_ratio(1, 2),
);
show("=COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE(1.4,2,0.2,2)", (): number =>
  flow.oblique_shock_wave_angle(1.4, 2, 0.2, 2),
);
