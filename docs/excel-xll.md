# Excel XLL

The main Excel page, with a section for every function, is
[Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md).
This page keeps the install and technical text of the XLL add-in.

## Status

The XLL supports **64-bit Excel for Windows only**. It is not signed and is not
published. It exposes all 50 compressible-flow functions as double-precision
worksheet functions over the Rust C library. It also has the 11 X28 functions and the
`_U` form (value, std_dev and note) of every function that has an uncertain form in the C library. No separate C-library DLL is needed.

## Which route

The Office.js add-in, where available, supports Excel on the web, Mac and Windows.
The XLL runs in Windows desktop Excel without a web server; its native calls are
the faster route for large sheets (no performance ratio is promised).
Both routes use the same `COMPRESSIBLE.<ID>` names: **load only one**.
The Office.js sources are in [excel/](../excel/).

## Functions

Arguments appear in call order. `(1)` means no unit; `(rad)` means radians.
Mach numbers, `gamma`, ratios and enum numbers are dimensionless. `gamma` must
be finite and greater than 1; all numeric inputs must be finite. The caller
chooses the branch. For domains and physical definitions, see the
[Rust function index](../README.md#function-index) and [C guide](c-api.md).
`0` denotes stagnation, `1` upstream, `2` downstream and `*` the sonic reference
state. The Fanno friction parameter is `4 f L* / D`, with Fanning factor `f`
(the Darcy factor is `4 f`). Ratios have no unit; angle results are in radians.

| Argument | Number | Meaning |
|---|---:|---|
| `regime` | 0 | Subsonic |
| `regime` | 1 | Supersonic |
| `branch` | 0 | Weak shock |
| `branch` | 1 | Strong shock |

Other enum values, including fractions, are rejected. Use numeric codes in cells.
Each C function below is its f64 entry point; the XLL supplies the output and
error-detail arguments internally. It does not expose the f32 entry points.

| Excel name | Arguments with units | C function |
|---|---|---|
| `COMPRESSIBLE.ISENTROPIC_TEMPERATURE_RATIO` | gamma (1), mach (1) | `rm_comp_isentropic_temperature_ratio` |
| `COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO` | gamma (1), mach (1) | `rm_comp_isentropic_pressure_ratio` |
| `COMPRESSIBLE.ISENTROPIC_DENSITY_RATIO` | gamma (1), mach (1) | `rm_comp_isentropic_density_ratio` |
| `COMPRESSIBLE.ISENTROPIC_AREA_RATIO` | gamma (1), mach (1) | `rm_comp_isentropic_area_ratio` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO` | gamma (1), ratio (1) | `rm_comp_isentropic_mach_from_temperature_ratio` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_PRESSURE_RATIO` | gamma (1), ratio (1) | `rm_comp_isentropic_mach_from_pressure_ratio` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_DENSITY_RATIO` | gamma (1), ratio (1) | `rm_comp_isentropic_mach_from_density_ratio` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_AREA_RATIO` | gamma (1), ratio (1), regime (1) | `rm_comp_isentropic_mach_from_area_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH` | gamma (1), mach (1) | `rm_comp_normal_shock_mach` |
| `COMPRESSIBLE.NORMAL_SHOCK_PRESSURE_RATIO` | gamma (1), mach (1) | `rm_comp_normal_shock_pressure_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_DENSITY_RATIO` | gamma (1), mach (1) | `rm_comp_normal_shock_density_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_TEMPERATURE_RATIO` | gamma (1), mach (1) | `rm_comp_normal_shock_temperature_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_TOTAL_PRESSURE_RATIO` | gamma (1), mach (1) | `rm_comp_normal_shock_total_pressure_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_PITOT_RATIO` | gamma (1), mach (1) | `rm_comp_normal_shock_pitot_ratio` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_DEFLECTION` | gamma (1), mach (1), beta (rad) | `rm_comp_oblique_shock_deflection` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_DOWNSTREAM_MACH` | gamma (1), mach (1), beta (rad) | `rm_comp_oblique_shock_downstream_mach` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION` | gamma (1), mach (1) | `rm_comp_oblique_shock_max_deflection` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE` | gamma (1), mach (1) | `rm_comp_oblique_shock_max_deflection_wave_angle` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_WAVE_ANGLE` | gamma (1), mach (1) | `rm_comp_oblique_shock_sonic_wave_angle` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_DEFLECTION` | gamma (1), mach (1) | `rm_comp_oblique_shock_sonic_deflection` |
| `COMPRESSIBLE.PRANDTL_MEYER_ANGLE` | gamma (1), mach (1) | `rm_comp_prandtl_meyer_angle` |
| `COMPRESSIBLE.PRANDTL_MEYER_MAX_ANGLE` | gamma (1) | `rm_comp_prandtl_meyer_max_angle` |
| `COMPRESSIBLE.PRANDTL_MEYER_MACH` | gamma (1), nu (rad) | `rm_comp_prandtl_meyer_mach` |
| `COMPRESSIBLE.EXPANSION_FAN_MACH` | gamma (1), mach (1), turn (rad) | `rm_comp_expansion_fan_mach` |
| `COMPRESSIBLE.MACH_ANGLE` | mach (1) | `rm_comp_mach_angle` |
| `COMPRESSIBLE.FANNO_TEMPERATURE_RATIO` | gamma (1), mach (1) | `rm_comp_fanno_temperature_ratio` |
| `COMPRESSIBLE.FANNO_PRESSURE_RATIO` | gamma (1), mach (1) | `rm_comp_fanno_pressure_ratio` |
| `COMPRESSIBLE.FANNO_DENSITY_RATIO` | gamma (1), mach (1) | `rm_comp_fanno_density_ratio` |
| `COMPRESSIBLE.FANNO_VELOCITY_RATIO` | gamma (1), mach (1) | `rm_comp_fanno_velocity_ratio` |
| `COMPRESSIBLE.FANNO_TOTAL_PRESSURE_RATIO` | gamma (1), mach (1) | `rm_comp_fanno_total_pressure_ratio` |
| `COMPRESSIBLE.FANNO_FRICTION_PARAMETER` | gamma (1), mach (1) | `rm_comp_fanno_friction_parameter` |
| `COMPRESSIBLE.RAYLEIGH_PRESSURE_RATIO` | gamma (1), mach (1) | `rm_comp_rayleigh_pressure_ratio` |
| `COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO` | gamma (1), mach (1) | `rm_comp_rayleigh_temperature_ratio` |
| `COMPRESSIBLE.RAYLEIGH_DENSITY_RATIO` | gamma (1), mach (1) | `rm_comp_rayleigh_density_ratio` |
| `COMPRESSIBLE.RAYLEIGH_VELOCITY_RATIO` | gamma (1), mach (1) | `rm_comp_rayleigh_velocity_ratio` |
| `COMPRESSIBLE.RAYLEIGH_TOTAL_TEMPERATURE_RATIO` | gamma (1), mach (1) | `rm_comp_rayleigh_total_temperature_ratio` |
| `COMPRESSIBLE.RAYLEIGH_TOTAL_PRESSURE_RATIO` | gamma (1), mach (1) | `rm_comp_rayleigh_total_pressure_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO` | gamma (1), ratio (1) | `rm_comp_normal_shock_mach_from_pressure_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO` | gamma (1), ratio (1) | `rm_comp_normal_shock_mach_from_density_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO` | gamma (1), ratio (1) | `rm_comp_normal_shock_mach_from_temperature_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO` | gamma (1), ratio (1) | `rm_comp_normal_shock_mach_from_total_pressure_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH` | gamma (1), mach2 (1) | `rm_comp_normal_shock_mach_from_downstream_mach` |
| `COMPRESSIBLE.FANNO_MACH_FROM_TEMPERATURE_RATIO` | gamma (1), ratio (1) | `rm_comp_fanno_mach_from_temperature_ratio` |
| `COMPRESSIBLE.FANNO_MACH_FROM_PRESSURE_RATIO` | gamma (1), ratio (1) | `rm_comp_fanno_mach_from_pressure_ratio` |
| `COMPRESSIBLE.RAYLEIGH_MACH_FROM_PRESSURE_RATIO` | gamma (1), ratio (1) | `rm_comp_rayleigh_mach_from_pressure_ratio` |
| `COMPRESSIBLE.FANNO_MACH_FROM_FRICTION_PARAMETER` | gamma (1), value (1), regime (1) | `rm_comp_fanno_mach_from_friction_parameter` |
| `COMPRESSIBLE.FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO` | gamma (1), ratio (1), regime (1) | `rm_comp_fanno_mach_from_total_pressure_ratio` |
| `COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO` | gamma (1), ratio (1), regime (1) | `rm_comp_rayleigh_mach_from_total_temperature_ratio` |
| `COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO` | gamma (1), ratio (1), regime (1) | `rm_comp_rayleigh_mach_from_total_pressure_ratio` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE` | gamma (1), mach (1), theta (rad), branch (1) | `rm_comp_oblique_shock_wave_angle` |
| `COMPRESSIBLE.CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL` | gamma (1), mach (1), beta (rad) | `rm_comp_conical_shock_flow_taylor_maccoll` |
| `COMPRESSIBLE.CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL` | gamma (1), mach (1) | `rm_comp_conical_shock_max_cone_angle_taylor_maccoll` |
| `COMPRESSIBLE.CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL` | gamma (1), mach (1), theta (rad), branch (1) | `rm_comp_conical_shock_wave_angle_taylor_maccoll` |
| `COMPRESSIBLE.SHOCK_POLAR_VELOCITY` | gamma (1), mach (1), beta (rad) | `rm_comp_shock_polar_velocity` |
| `COMPRESSIBLE.SHOCK_POLAR_PRESSURE` | gamma (1), mach (1), beta (rad) | `rm_comp_shock_polar_pressure` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_REGULAR_REFLECTION` | gamma (1), mach (1), beta (rad), branch (1) | `rm_comp_oblique_shock_regular_reflection` |
| `COMPRESSIBLE.END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO` | gamma (1), mach (1) | `rm_comp_end_wall_reflected_shock_pressure_ratio` |
| `COMPRESSIBLE.VIBRATIONAL_GAMMA` | gamma (1), theta_v (K), temperature (K) | `rm_comp_vibrational_gamma` |
| `COMPRESSIBLE.VIBRATIONAL_ISENTROPIC_MACH` | gamma (1), theta_v (K), total_temperature (K), temperature (K) | `rm_comp_vibrational_isentropic_mach` |
| `COMPRESSIBLE.VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO` | gamma (1), theta_v (K), total_temperature (K), temperature (K) | `rm_comp_vibrational_isentropic_pressure_ratio` |
| `COMPRESSIBLE.VIBRATIONAL_NORMAL_SHOCK` | gamma (1), theta_v (K), mach (1), temperature (K) | `rm_comp_vibrational_normal_shock` |
| `COMPRESSIBLE.NOZZLE_MASS_FLOW_PARAMETER` | mach (1), k (1) | `rm_comp_nozzle_mass_flow_parameter` |
| `COMPRESSIBLE.NOZZLE_CHOKED_FLOW_PARAMETER` | k (1) | `rm_comp_nozzle_choked_flow_parameter` |
| `COMPRESSIBLE.NOZZLE_MASS_FLOW` | area (m^2), mach (1), p0 (Pa), t0 (K), k (1), r (J/(kg K)) | `rm_comp_nozzle_mass_flow` |
| `COMPRESSIBLE.NOZZLE_CHOKED_MASS_FLOW` | throat_area (m^2), p0 (Pa), t0 (K), k (1), r (J/(kg K)) | `rm_comp_nozzle_choked_mass_flow` |
| `COMPRESSIBLE.NOZZLE_THROAT_AREA_FOR_MASS_FLOW` | mdot (kg/s), p0 (Pa), t0 (K), k (1), r (J/(kg K)) | `rm_comp_nozzle_throat_area_for_mass_flow` |
| `COMPRESSIBLE.NOZZLE_CRITICAL_PRESSURE_RATIO` | k (1) | `rm_comp_nozzle_critical_pressure_ratio` |
| `COMPRESSIBLE.NOZZLE_THRUST_COEFFICIENT` | area_ratio (1), ambient_pressure_ratio (1), k (1) | `rm_comp_nozzle_thrust_coefficient` |
| `COMPRESSIBLE.NOZZLE_THRUST` | throat_area (m^2), p0 (Pa), coefficient (1) | `rm_comp_nozzle_thrust` |
| `COMPRESSIBLE.NOZZLE_CHARACTERISTIC_VELOCITY` | t0 (K), k (1), r (J/(kg K)) | `rm_comp_nozzle_characteristic_velocity` |
| `COMPRESSIBLE.NOZZLE_SPECIFIC_IMPULSE` | thrust_coefficient (1), characteristic_velocity (m/s) | `rm_comp_nozzle_specific_impulse` |
| `COMPRESSIBLE.NOZZLE_DISCHARGE_MASS_FLOW` | area (m^2), p0 (Pa), t0 (K), back_pressure (Pa), k (1), r (J/(kg K)), discharge_coefficient (1) | `rm_comp_nozzle_discharge_mass_flow` |
| `COMPRESSIBLE.NOZZLE_PRESSURE_RATIOS` | area_ratio (1), k (1) | `rm_comp_nozzle_pressure_ratios` |
| `COMPRESSIBLE.NOZZLE_SHOCK_LOCATION` | area_ratio (1), back_pressure_ratio (1), k (1) | `rm_comp_nozzle_shock_location` |
| `COMPRESSIBLE.ISOTHERMAL_WORK_COMPRESSION` | p1 (Pa), p2 (Pa), t (K), z (1) | `rm_comp_isothermal_work_compression` |
| `COMPRESSIBLE.ISENTROPIC_WORK_COMPRESSION` | t1 (K), k (1), p1 (Pa), p2 (Pa), z (1), eta (1) | `rm_comp_isentropic_work_compression` |
| `COMPRESSIBLE.ISENTROPIC_T_RISE_COMPRESSION` | t1 (K), p1 (Pa), p2 (Pa), k (1), eta (1) | `rm_comp_isentropic_t_rise_compression` |
| `COMPRESSIBLE.POLYTROPIC_EXPONENT` | k (1), eta_p (1) | `rm_comp_polytropic_exponent` |
| `COMPRESSIBLE.POLYTROPIC_EFFICIENCY_FROM_EXPONENT` | k (1), n (1) | `rm_comp_polytropic_efficiency_from_exponent` |
| `COMPRESSIBLE.ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC` | pressure_ratio (1), k (1), eta_p (1) | `rm_comp_isentropic_efficiency_from_polytropic` |
| `COMPRESSIBLE.POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC` | pressure_ratio (1), k (1), eta_s (1) | `rm_comp_polytropic_efficiency_from_isentropic` |
| `COMPRESSIBLE.COMPRESSION_POWER` | work_per_mol (J/mol), molar_flow (mol/s) | `rm_comp_compression_power` |
| `COMPRESSIBLE.COMPRESSION_POWER_MASS` | work_per_mol (J/mol), molar_mass (kg/mol), mass_flow (kg/s) | `rm_comp_compression_power_mass` |
| `COMPRESSIBLE.NOZZLE_REGIME` | area_ratio (1), back_pressure_ratio (1), k (1) | `rm_comp_nozzle_regime` |
| `COMPRESSIBLE.PIPELINE_FLOW` | sg (1), t_avg (K), length (m), diameter (m), p1 (Pa), p2 (Pa), z_avg (1), efficiency (1), viscosity (Pa s), t_std (K), p_std (Pa), formula (1) | `rm_comp_pipeline_flow` |
| `COMPRESSIBLE.PIPELINE_FLOW_ALL` | sg (1), t_avg (K), length (m), diameter (m), p1 (Pa), p2 (Pa), z_avg (1), efficiency (1), viscosity (Pa s), t_std (K), p_std (Pa) | `rm_comp_pipeline_flow_all` |
| `COMPRESSIBLE.PIPELINE_INLET_PRESSURE` | sg (1), t_avg (K), length (m), diameter (m), p1 (Pa), p2 (Pa), z_avg (1), efficiency (1), viscosity (Pa s), t_std (K), p_std (Pa), q (m^3/s), formula (1) | `rm_comp_pipeline_inlet_pressure` |
| `COMPRESSIBLE.PIPELINE_OUTLET_PRESSURE` | sg (1), t_avg (K), length (m), diameter (m), p1 (Pa), p2 (Pa), z_avg (1), efficiency (1), viscosity (Pa s), t_std (K), p_std (Pa), q (m^3/s), formula (1) | `rm_comp_pipeline_outlet_pressure` |
| `COMPRESSIBLE.PIPELINE_LENGTH` | sg (1), t_avg (K), length (m), diameter (m), p1 (Pa), p2 (Pa), z_avg (1), efficiency (1), viscosity (Pa s), t_std (K), p_std (Pa), q (m^3/s), formula (1) | `rm_comp_pipeline_length` |
| `COMPRESSIBLE.PIPELINE_DIAMETER` | sg (1), t_avg (K), length (m), diameter (m), p1 (Pa), p2 (Pa), z_avg (1), efficiency (1), viscosity (Pa s), t_std (K), p_std (Pa), q (m^3/s), formula (1) | `rm_comp_pipeline_diameter` |
| `COMPRESSIBLE.ISOTHERMAL_CHOKE_PRESSURE_RATIO` | loss (1) | `rm_comp_isothermal_choke_pressure_ratio` |
| `COMPRESSIBLE.ISOTHERMAL_MASS_FLUX` | p1 (Pa), p2 (Pa), temperature (K), gas_constant (J/(kg K)), friction_factor (1), length (m), diameter (m) | `rm_comp_isothermal_mass_flux` |
| `COMPRESSIBLE.ISOTHERMAL_OUTLET_PRESSURE` | p1 (Pa), mass_flux (kg/(m^2 s)), temperature (K), gas_constant (J/(kg K)), friction_factor (1), length (m), diameter (m) | `rm_comp_isothermal_outlet_pressure` |
| `COMPRESSIBLE.ISOTHERMAL_INLET_PRESSURE` | p2 (Pa), mass_flux (kg/(m^2 s)), temperature (K), gas_constant (J/(kg K)), friction_factor (1), length (m), diameter (m) | `rm_comp_isothermal_inlet_pressure` |
| `COMPRESSIBLE.ADIABATIC_MASS_FLUX` | gamma (1), p1 (Pa), t1 (K), p2 (Pa), gas_constant (J/(kg K)), loss (1) | `rm_comp_adiabatic_mass_flux` |
| `COMPRESSIBLE.VOLUMETRIC_FLOW_AT_REFERENCE` | mass_flow (kg/s), gas_constant (J/(kg K)), reference_pressure (Pa), reference_temperature (K) | `rm_comp_volumetric_flow_at_reference` |
| `COMPRESSIBLE.ISENTROPIC_TEMPERATURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_isentropic_temperature_ratio_u` |
| `COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_isentropic_pressure_ratio_u` |
| `COMPRESSIBLE.ISENTROPIC_DENSITY_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_isentropic_density_ratio_u` |
| `COMPRESSIBLE.ISENTROPIC_AREA_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_isentropic_area_ratio_u` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev | `rm_comp_isentropic_mach_from_temperature_ratio_u` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev | `rm_comp_isentropic_mach_from_pressure_ratio_u` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_DENSITY_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev | `rm_comp_isentropic_mach_from_density_ratio_u` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_AREA_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev, regime (1) | `rm_comp_isentropic_mach_from_area_ratio_u` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_normal_shock_mach_u` |
| `COMPRESSIBLE.NORMAL_SHOCK_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_normal_shock_pressure_ratio_u` |
| `COMPRESSIBLE.NORMAL_SHOCK_DENSITY_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_normal_shock_density_ratio_u` |
| `COMPRESSIBLE.NORMAL_SHOCK_TEMPERATURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_normal_shock_temperature_ratio_u` |
| `COMPRESSIBLE.NORMAL_SHOCK_TOTAL_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_normal_shock_total_pressure_ratio_u` |
| `COMPRESSIBLE.NORMAL_SHOCK_PITOT_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_normal_shock_pitot_ratio_u` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_DEFLECTION_U` | gamma (1), gamma std_dev, mach (1), mach std_dev, beta (rad), beta std_dev | `rm_comp_oblique_shock_deflection_u` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_DOWNSTREAM_MACH_U` | gamma (1), gamma std_dev, mach (1), mach std_dev, beta (rad), beta std_dev | `rm_comp_oblique_shock_downstream_mach_u` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_oblique_shock_max_deflection_u` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_oblique_shock_max_deflection_wave_angle_u` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_WAVE_ANGLE_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_oblique_shock_sonic_wave_angle_u` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_DEFLECTION_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_oblique_shock_sonic_deflection_u` |
| `COMPRESSIBLE.PRANDTL_MEYER_ANGLE_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_prandtl_meyer_angle_u` |
| `COMPRESSIBLE.PRANDTL_MEYER_MAX_ANGLE_U` | gamma (1), gamma std_dev | `rm_comp_prandtl_meyer_max_angle_u` |
| `COMPRESSIBLE.PRANDTL_MEYER_MACH_U` | gamma (1), gamma std_dev, nu (rad), nu std_dev | `rm_comp_prandtl_meyer_mach_u` |
| `COMPRESSIBLE.EXPANSION_FAN_MACH_U` | gamma (1), gamma std_dev, mach (1), mach std_dev, turn (rad), turn std_dev | `rm_comp_expansion_fan_mach_u` |
| `COMPRESSIBLE.MACH_ANGLE_U` | mach (1), mach std_dev | `rm_comp_mach_angle_u` |
| `COMPRESSIBLE.FANNO_TEMPERATURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_fanno_temperature_ratio_u` |
| `COMPRESSIBLE.FANNO_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_fanno_pressure_ratio_u` |
| `COMPRESSIBLE.FANNO_DENSITY_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_fanno_density_ratio_u` |
| `COMPRESSIBLE.FANNO_VELOCITY_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_fanno_velocity_ratio_u` |
| `COMPRESSIBLE.FANNO_TOTAL_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_fanno_total_pressure_ratio_u` |
| `COMPRESSIBLE.FANNO_FRICTION_PARAMETER_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_fanno_friction_parameter_u` |
| `COMPRESSIBLE.RAYLEIGH_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_rayleigh_pressure_ratio_u` |
| `COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_rayleigh_temperature_ratio_u` |
| `COMPRESSIBLE.RAYLEIGH_DENSITY_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_rayleigh_density_ratio_u` |
| `COMPRESSIBLE.RAYLEIGH_VELOCITY_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_rayleigh_velocity_ratio_u` |
| `COMPRESSIBLE.RAYLEIGH_TOTAL_TEMPERATURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_rayleigh_total_temperature_ratio_u` |
| `COMPRESSIBLE.RAYLEIGH_TOTAL_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_rayleigh_total_pressure_ratio_u` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev | `rm_comp_normal_shock_mach_from_pressure_ratio_u` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev | `rm_comp_normal_shock_mach_from_density_ratio_u` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev | `rm_comp_normal_shock_mach_from_temperature_ratio_u` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev | `rm_comp_normal_shock_mach_from_total_pressure_ratio_u` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH_U` | gamma (1), gamma std_dev, mach2 (1), mach2 std_dev | `rm_comp_normal_shock_mach_from_downstream_mach_u` |
| `COMPRESSIBLE.FANNO_MACH_FROM_TEMPERATURE_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev | `rm_comp_fanno_mach_from_temperature_ratio_u` |
| `COMPRESSIBLE.FANNO_MACH_FROM_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev | `rm_comp_fanno_mach_from_pressure_ratio_u` |
| `COMPRESSIBLE.RAYLEIGH_MACH_FROM_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev | `rm_comp_rayleigh_mach_from_pressure_ratio_u` |
| `COMPRESSIBLE.FANNO_MACH_FROM_FRICTION_PARAMETER_U` | gamma (1), gamma std_dev, value (1), value std_dev, regime (1) | `rm_comp_fanno_mach_from_friction_parameter_u` |
| `COMPRESSIBLE.FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev, regime (1) | `rm_comp_fanno_mach_from_total_pressure_ratio_u` |
| `COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev, regime (1) | `rm_comp_rayleigh_mach_from_total_temperature_ratio_u` |
| `COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, ratio (1), ratio std_dev, regime (1) | `rm_comp_rayleigh_mach_from_total_pressure_ratio_u` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE_U` | gamma (1), gamma std_dev, mach (1), mach std_dev, theta (rad), theta std_dev, branch (1) | `rm_comp_oblique_shock_wave_angle_u` |
| `COMPRESSIBLE.CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL_U` | gamma (1), gamma std_dev, mach (1), mach std_dev, beta (rad), beta std_dev | `rm_comp_conical_shock_flow_taylor_maccoll_u` |
| `COMPRESSIBLE.CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_conical_shock_max_cone_angle_taylor_maccoll_u` |
| `COMPRESSIBLE.CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL_U` | gamma (1), gamma std_dev, mach (1), mach std_dev, theta (rad), theta std_dev, branch (1) | `rm_comp_conical_shock_wave_angle_taylor_maccoll_u` |
| `COMPRESSIBLE.SHOCK_POLAR_VELOCITY_U` | gamma (1), gamma std_dev, mach (1), mach std_dev, beta (rad), beta std_dev | `rm_comp_shock_polar_velocity_u` |
| `COMPRESSIBLE.SHOCK_POLAR_PRESSURE_U` | gamma (1), gamma std_dev, mach (1), mach std_dev, beta (rad), beta std_dev | `rm_comp_shock_polar_pressure_u` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_REGULAR_REFLECTION_U` | gamma (1), gamma std_dev, mach (1), mach std_dev, beta (rad), beta std_dev, branch (1) | `rm_comp_oblique_shock_regular_reflection_u` |
| `COMPRESSIBLE.END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, mach (1), mach std_dev | `rm_comp_end_wall_reflected_shock_pressure_ratio_u` |
| `COMPRESSIBLE.VIBRATIONAL_GAMMA_U` | gamma (1), gamma std_dev, theta_v (K), theta_v std_dev, temperature (K), temperature std_dev | `rm_comp_vibrational_gamma_u` |
| `COMPRESSIBLE.VIBRATIONAL_ISENTROPIC_MACH_U` | gamma (1), gamma std_dev, theta_v (K), theta_v std_dev, total_temperature (K), total_temperature std_dev, temperature (K), temperature std_dev | `rm_comp_vibrational_isentropic_mach_u` |
| `COMPRESSIBLE.VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO_U` | gamma (1), gamma std_dev, theta_v (K), theta_v std_dev, total_temperature (K), total_temperature std_dev, temperature (K), temperature std_dev | `rm_comp_vibrational_isentropic_pressure_ratio_u` |
| `COMPRESSIBLE.VIBRATIONAL_NORMAL_SHOCK_U` | gamma (1), gamma std_dev, theta_v (K), theta_v std_dev, mach (1), mach std_dev, temperature (K), temperature std_dev | `rm_comp_vibrational_normal_shock_u` |

## Record results and the uncertain form

A function with a name that ends in `_U` is the form for numbers with an uncertainty.
Give each number input, then its standard deviation (same unit, zero or more). A regime or
branch code has no standard deviation. The result is one row of cells: value, std_dev and note
for each result. The note is empty, or it has the text of the C library note
(for example that an input is near a limit). A negative, infinite or NaN standard deviation gives `#NUM!`.
The XLL does not give the C `_propagate` forms, because they need a correlation matrix and a gradient
output. It does not give the `_f32` forms.

A cell holds one number, so the plain name cannot take a standard deviation. Existing formulas do not change. The plain call and the uncertain call side by side:

```text
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2)
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO_U(1.4,0.002,2,0.02)
```

An empty standard deviation cell counts as 0. The Office add-in ([Excel](excel.md)) takes the standard deviations after all inputs; the XLL takes each one after its value.

A function with more than one result gives one row of numbers, in the order of the C library:

- `COMPRESSIBLE.CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL` gives a row of 3 numbers: cone angle (rad), surface Mach (1), p_cone/p1 (1).
- `COMPRESSIBLE.SHOCK_POLAR_VELOCITY` gives a row of 2 numbers: u/V1 (1), v/V1 (1).
- `COMPRESSIBLE.SHOCK_POLAR_PRESSURE` gives a row of 2 numbers: deflection (rad), p2/p1 (1).
- `COMPRESSIBLE.OBLIQUE_SHOCK_REGULAR_REFLECTION` gives a row of 6 numbers: deflection (rad), intermediate Mach (1), reflected wave angle (rad), wall angle (rad), downstream Mach (1), p3/p1 (1).
- `COMPRESSIBLE.VIBRATIONAL_NORMAL_SHOCK` gives a row of 3 numbers: p2/p1 (1), rho2/rho1 (1), T2/T1 (1).

Each of these functions has no callback argument, so each one is in the XLL.
The page [Excel](excel.md) names the same functions for Office.js.

## Errors

`#NUM!` means invalid input or no finite value for those inputs. This includes an
invalid regime or branch. `#VALUE!` means no convergence, a null output pointer,
a caught panic or an unknown C-library error. Excel can also reject or coerce a
cell value before calling the UDF. The XLL maps C status kinds; it does not return
the C error-detail text to cells. See [C status rules](c-api.md#status-and-output-rules).

## Build

From the repository root on a host with Rust's `x86_64-pc-windows-gnu` target,
mingw-w64 (`x86_64-w64-mingw32-gcc`) and Wine, run the declared project gate:

```sh
nice -n 10 tools/gate.sh
```

The final line must be `GATE GREEN`. Check that the XLL steps actually ran:
the gate reports `SKIPPED` if the compiler, target or Wine is absent. It builds
`target/xll/ricemath_fluidcompressible.xll` and `target/xll/harness.exe`.
The XLL steps use these commands (with the warning flags described below):

```sh
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_LIB="target/$XLL_TARGET/release/libricemath_fluid_compressible_capi.a"
cargo build --offline --locked -j 2 --release --target "$XLL_TARGET" -p ricemath-fluid-compressible-capi
NATIVE=$(cargo rustc --offline --locked -j 2 --release --target "$XLL_TARGET" -p ricemath-fluid-compressible-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
mkdir -p target/xll
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_fluidcompressible.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
```

Run standalone commands under `nice -n 10` as well. There is no signing step or
certificate placeholder in the build.

## Install and unblock (owner steps)

The owner performs these steps on Windows with 64-bit desktop Excel:

1. Copy `ricemath_fluidcompressible.xll` to a trusted folder that will keep it.
2. For a downloaded file, right-click the XLL, choose **Properties**, tick
   **Unblock**, then choose **Apply** and **OK**. If Unblock is absent, the file
   may not carry a download block.
3. In Excel, choose **File > Options > Add-ins**. Select **Excel Add-ins** in
   Manage, choose **Go**, then **Browse**, and select the unblocked XLL. Keep its
   entry checked. Unload the Office.js route first if it provides the same names.
4. Enter a formula from the example below in a cell (prepend `=`). Local Excel
   settings may use semicolons in place of commas as argument separators.

The add-in is **never code-signed** (owner decision D55). Windows SmartScreen or
Excel may warn about an unsigned add-in. Unblocking does not sign the file and
an organization policy may still prevent loading it; consult the owner or the
organization's administrator rather than disabling security controls globally.

## The declarations

[xll_abi.h](../excel-xll/src/xll_abi.h) contains this project's own minimal
interface declarations for the public Excel C interface. The declarations and
explanations are original project text, licensed under the repository's
`MIT OR Apache-2.0` terms. No Microsoft Excel SDK file is in the tree, fetched,
or copied. Windows platform headers come from the mingw-w64 toolchain.

Compile-time size checks pin the Win64 layout: `XLOPER12` is 32 bytes, `xltype`
is at byte offset 24, and `XCHAR` is a 2-byte UTF-16 code unit. The harness also
checks callback numbers, registration metadata, thread-safe registration and
lifecycle behavior. These checks cover the interface used here; the harness
emulates Excel callbacks under Wine and does not replace an owner test in Excel.

## Lint and tests

`tools/gate.sh` defines the build flags as follows; set this variable before the
standalone build commands above:

```sh
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror -Icapi/include -Iexcel-xll/src"
```

The gate runs clang-tidy with `excel-xll/.clang-tidy`, warnings as errors, the
`x86_64-w64-mingw32` target and the mingw include directory as a system include.
It runs cppcheck with `--platform=win64`, `--std=c11`,
`--enable=warning,style,performance,portability`, `--error-exitcode=1` and
`--inline-suppr`. Both analyze `src/xll.c` and `tests/harness.c` under
`excel-xll/`; the latter includes `replay.c` and `docs.c` so they are checked too.
An exception is written only as `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.

The gate generates reference results from the existing fixtures, then runs:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-compressible-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidcompressible.xll target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is `target/xll/wine`; the DLL overrides disable `mscoree` and
`mshtml`. Run from the repository root so fixture and document paths resolve.
The harness loads the built XLL, checks all 50 registrations, replays every f64
fixture result with equal bits, and tests invalid branch inputs. The core's f32
fixtures are not XLL inputs. The document check requires every registered ID
exactly once in the function table. It prints the example via exported UDFs and
compares it with the marked block below, reporting the first differing line.
Removing the guide, changing an example line, or dropping a table ID fails the
harness. Fixtures are generated by `tools/oracle`; do not edit them by hand.

## Example

Use each left-hand expression as an Excel formula with a leading `=`. The first
three results cover isentropic flow, a normal shock and Fanno flow. The fourth
uses invalid `gamma = 1`. Numbers are printed with 12 significant digits
(`%.12g`); trailing zeroes are omitted. This block contains only the harness's
example lines, not its replay summary.

<!-- expected output of the XLL harness example -->
```text
COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2) = 7.82444906687
COMPRESSIBLE.NORMAL_SHOCK_MACH(1.4,2) = 0.57735026919
COMPRESSIBLE.FANNO_FRICTION_PARAMETER(1.4,2) = 0.304996502581
COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1,2) = #NUM!
```
