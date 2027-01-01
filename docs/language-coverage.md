# Language coverage

The language packages expose the flow functions with names that fit each language. The table explains names that differ from the C header and interfaces that use a type or a namespace instead of a suffix. Functions still to be added are listed by language in `tools/language_gaps.txt`; that list can only shrink. The language checks also compare every C header with the names exported by the C shared library.

| language | function | reason |
|---|---|---|
| ada | nozzle_mass_flow_parameter | the name is `Mass_Flow_Parameter` in `Ricemath_Nozzle_Pipeline`. |
| ada | nozzle_choked_flow_parameter | the name is `Choked_Flow_Parameter` in `Ricemath_Nozzle_Pipeline`. |
| ada | nozzle_mass_flow | the name is `Mass_Flow` in `Ricemath_Nozzle_Pipeline`. |
| ada | nozzle_choked_mass_flow | the name is `Choked_Mass_Flow` in `Ricemath_Nozzle_Pipeline`. |
| ada | nozzle_throat_area_for_mass_flow | the name is `Throat_Area_For_Mass_Flow` in `Ricemath_Nozzle_Pipeline`. |
| ada | nozzle_critical_pressure_ratio | the name is `Critical_Pressure_Ratio` in `Ricemath_Nozzle_Pipeline`. |
| ada | nozzle_discharge_mass_flow | the name is `Discharge_Mass_Flow` in `Ricemath_Nozzle_Pipeline`. |
| ada | nozzle_thrust_coefficient | the name is `Thrust_Coefficient` in `Ricemath_Nozzle_Pipeline`. |
| ada | nozzle_thrust | the name is `Thrust` in `Ricemath_Nozzle_Pipeline`. |
| ada | nozzle_characteristic_velocity | the name is `Characteristic_Velocity` in `Ricemath_Nozzle_Pipeline`. |
| ada | nozzle_specific_impulse | the name is `Specific_Impulse` in `Ricemath_Nozzle_Pipeline`. |
| wasm | nozzle_mass_flow_parameter | the name is `massFlowParameter` in `nozzle.f64 (also nozzle.f32 for single precision)`. |
| wasm | nozzle_choked_flow_parameter | the name is `chokedFlowParameter` in `nozzle.f64 (also nozzle.f32 for single precision)`. |
| wasm | nozzle_mass_flow | the name is `massFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. |
| wasm | nozzle_choked_mass_flow | the name is `chokedMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. |
| wasm | nozzle_throat_area_for_mass_flow | the name is `throatAreaForMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. |
| wasm | nozzle_critical_pressure_ratio | the name is `criticalPressureRatio` in `nozzle.f64 (also nozzle.f32 for single precision)`. |
| wasm | nozzle_discharge_mass_flow | the name is `dischargeMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. |
| wasm | nozzle_thrust_coefficient | the name is `thrustCoefficient` in `nozzle.f64 (also nozzle.f32 for single precision)`. |
| wasm | nozzle_thrust | the name is `thrust` in `nozzle.f64 (also nozzle.f32 for single precision)`. |
| wasm | nozzle_characteristic_velocity | the name is `characteristicVelocity` in `nozzle.f64 (also nozzle.f32 for single precision)`. |
| wasm | nozzle_specific_impulse | the name is `specificImpulse` in `nozzle.f64 (also nozzle.f32 for single precision)`. |
| wasm | pipeline_flow_all | the name is `pipeline.f64.flowAll` (also `pipeline.f32.flowAll`). |
| excel-xll | version | The XLL registers numeric worksheet computations through `xlAutoOpen`; C library version metadata is not registered as a worksheet function. |
| ada | *_f32 | the name is the unsuffixed function in a generic package instantiated with `Float`, as in `Ricemath_Fluid_Compressible.Float_32`; the type selects single precision. |
| ada | *_u | the name is the unsuffixed function overloaded on `Measured` inputs in the generic package; `Float` selects the `_f32_u` form. |
| ada | *_propagate | the name is the unsuffixed function overloaded on `Measured` inputs with a `Correlation` argument in the generic package; `Float` selects the `_f32_propagate` form. |
| go | *_f32 | the name is the unsuffixed generic function instantiated with `[float32]`; the type argument selects single precision. |
| wasm | nozzle_mass_flow_parameter_f32 | the name is `massFlowParameter` in `nozzle.f64 (also nozzle.f32 for single precision)`. The explicit ending is `F32`. |
| wasm | nozzle_mass_flow_parameter_ratio | the name is `massFlowParameter` in `nozzle.f64 (also nozzle.f32 for single precision)`. The ratio ending is `Ratio`. |
| wasm | nozzle_mass_flow_parameter_i64 | the name is `massFlowParameter` in `nozzle.f64 (also nozzle.f32 for single precision)`. The `Ratio` ending accepts bigint integers. |
| wasm | nozzle_choked_flow_parameter_f32 | the name is `chokedFlowParameter` in `nozzle.f64 (also nozzle.f32 for single precision)`. The explicit ending is `F32`. |
| wasm | nozzle_choked_flow_parameter_ratio | the name is `chokedFlowParameter` in `nozzle.f64 (also nozzle.f32 for single precision)`. The ratio ending is `Ratio`. |
| wasm | nozzle_choked_flow_parameter_i64 | the name is `chokedFlowParameter` in `nozzle.f64 (also nozzle.f32 for single precision)`. The `Ratio` ending accepts bigint integers. |
| wasm | nozzle_mass_flow_f32 | the name is `massFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The explicit ending is `F32`. |
| wasm | nozzle_mass_flow_ratio | the name is `massFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The ratio ending is `Ratio`. |
| wasm | nozzle_mass_flow_i64 | the name is `massFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The `Ratio` ending accepts bigint integers. |
| wasm | nozzle_choked_mass_flow_f32 | the name is `chokedMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The explicit ending is `F32`. |
| wasm | nozzle_choked_mass_flow_ratio | the name is `chokedMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The ratio ending is `Ratio`. |
| wasm | nozzle_choked_mass_flow_i64 | the name is `chokedMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The `Ratio` ending accepts bigint integers. |
| wasm | nozzle_throat_area_for_mass_flow_f32 | the name is `throatAreaForMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The explicit ending is `F32`. |
| wasm | nozzle_throat_area_for_mass_flow_ratio | the name is `throatAreaForMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The ratio ending is `Ratio`. |
| wasm | nozzle_throat_area_for_mass_flow_i64 | the name is `throatAreaForMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The `Ratio` ending accepts bigint integers. |
| wasm | nozzle_critical_pressure_ratio_f32 | the name is `criticalPressureRatio` in `nozzle.f64 (also nozzle.f32 for single precision)`. The explicit ending is `F32`. |
| wasm | nozzle_critical_pressure_ratio_ratio | the name is `criticalPressureRatio` in `nozzle.f64 (also nozzle.f32 for single precision)`. The ratio ending is `Ratio`. |
| wasm | nozzle_critical_pressure_ratio_i64 | the name is `criticalPressureRatio` in `nozzle.f64 (also nozzle.f32 for single precision)`. The `Ratio` ending accepts bigint integers. |
| wasm | nozzle_discharge_mass_flow_f32 | the name is `dischargeMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The explicit ending is `F32`. |
| wasm | nozzle_discharge_mass_flow_ratio | the name is `dischargeMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The ratio ending is `Ratio`. |
| wasm | nozzle_discharge_mass_flow_i64 | the name is `dischargeMassFlow` in `nozzle.f64 (also nozzle.f32 for single precision)`. The `Ratio` ending accepts bigint integers. |
| wasm | nozzle_thrust_coefficient_f32 | the name is `thrustCoefficient` in `nozzle.f64 (also nozzle.f32 for single precision)`. The explicit ending is `F32`. |
| wasm | nozzle_thrust_coefficient_ratio | the name is `thrustCoefficient` in `nozzle.f64 (also nozzle.f32 for single precision)`. The ratio ending is `Ratio`. |
| wasm | nozzle_thrust_coefficient_i64 | the name is `thrustCoefficient` in `nozzle.f64 (also nozzle.f32 for single precision)`. The `Ratio` ending accepts bigint integers. |
| wasm | nozzle_thrust_f32 | the name is `thrust` in `nozzle.f64 (also nozzle.f32 for single precision)`. The explicit ending is `F32`. |
| wasm | nozzle_thrust_ratio | the name is `thrust` in `nozzle.f64 (also nozzle.f32 for single precision)`. The ratio ending is `Ratio`. |
| wasm | nozzle_thrust_i64 | the name is `thrust` in `nozzle.f64 (also nozzle.f32 for single precision)`. The `Ratio` ending accepts bigint integers. |
| wasm | nozzle_characteristic_velocity_f32 | the name is `characteristicVelocity` in `nozzle.f64 (also nozzle.f32 for single precision)`. The explicit ending is `F32`. |
| wasm | nozzle_characteristic_velocity_ratio | the name is `characteristicVelocity` in `nozzle.f64 (also nozzle.f32 for single precision)`. The ratio ending is `Ratio`. |
| wasm | nozzle_characteristic_velocity_i64 | the name is `characteristicVelocity` in `nozzle.f64 (also nozzle.f32 for single precision)`. The `Ratio` ending accepts bigint integers. |
| wasm | nozzle_specific_impulse_f32 | the name is `specificImpulse` in `nozzle.f64 (also nozzle.f32 for single precision)`. The explicit ending is `F32`. |
| wasm | nozzle_specific_impulse_ratio | the name is `specificImpulse` in `nozzle.f64 (also nozzle.f32 for single precision)`. The ratio ending is `Ratio`. |
| wasm | nozzle_specific_impulse_i64 | the name is `specificImpulse` in `nozzle.f64 (also nozzle.f32 for single precision)`. The `Ratio` ending accepts bigint integers. |
| wasm | pipeline_flow_all_f32 | the name is `pipeline.f64.flowAllF32` (also `pipeline.f32.flowAllF32`). The explicit ending is `F32`. |
| wasm | *_i64 | The corresponding `Ratio` function accepts bigint integers and preserves the exact or checked rounded result. |
