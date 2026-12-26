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

## Nozzle, compression and pipeline functions

### nozzle_mass_flow_parameter

**In plain words:** Gives the dimensionless mass flow of the gas at a Mach number. Multiply it by the area and the stagnation pressure and divide by the square root of R times T0 to get kg/s.

- **Call:** `=COMPRESSIBLE.NOZZLE_MASS_FLOW_PARAMETER(...)` with the inputs in the order of the table above
- **Inputs:** - `mach` (no unit): finite and at least 0. - `k` (no unit): ratio of specific heats, finite and greater than 1.

  | Name | Unit |
  | --- | --- |
  | `mach` | no unit |
  | `k` | no unit |

- **Result:** The dimensionless mass flow (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_MASS_FLOW_PARAMETER(2,1.4)
= 0.405766788964
```

### nozzle_choked_flow_parameter

**In plain words:** Gives the dimensionless mass flow of a throat at Mach 1.

- **Call:** `=COMPRESSIBLE.NOZZLE_CHOKED_FLOW_PARAMETER(...)` with the inputs in the order of the table above
- **Inputs:** - `k` (no unit): finite and greater than 1.

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |

- **Result:** The dimensionless choked mass flow (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_CHOKED_FLOW_PARAMETER(1.4)
= 0.684731456377
```

### nozzle_mass_flow

**In plain words:** Gives the mass flow through an area at a Mach number.

- **Call:** `=COMPRESSIBLE.NOZZLE_MASS_FLOW(...)` with the inputs in the order of the table above
- **Inputs:** - `area` (m^2), `p0` (Pa), `t0` (K): greater than 0. - `mach` (no unit): at least 0. - `k` (no unit): greater than 1; `r` (J/(kg K)): greater than 0.

  | Name | Unit |
  | --- | --- |
  | `area` | m^2 |
  | `mach` | no unit |
  | `p0` | Pa |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The mass flow in kg/s.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_MASS_FLOW(0.001,1,1000000,300,1.4,287.05)
= 2.33335531551
```

### nozzle_choked_mass_flow

**In plain words:** Gives the mass flow of a choked throat: the largest flow that the stagnation state and the throat area allow.

- **Call:** `=COMPRESSIBLE.NOZZLE_CHOKED_MASS_FLOW(...)` with the inputs in the order of the table above
- **Inputs:** - `throat_area` (m^2), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `throat_area` | m^2 |
  | `p0` | Pa |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The mass flow in kg/s.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_CHOKED_MASS_FLOW(0.001,1000000,300,1.4,287.05)
= 2.33335531551
```

### nozzle_throat_area_for_mass_flow

**In plain words:** Gives the throat area that passes a wanted choked mass flow.

- **Call:** `=COMPRESSIBLE.NOZZLE_THROAT_AREA_FOR_MASS_FLOW(...)` with the inputs in the order of the table above
- **Inputs:** - `mdot` (kg/s), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `mdot` | kg/s |
  | `p0` | Pa |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The throat area in m^2.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_THROAT_AREA_FOR_MASS_FLOW(2,1000000,300,1.4,287.05)
= 0.000857134782133
```

### nozzle_critical_pressure_ratio

**In plain words:** Gives the pressure ratio p/p0 at which a nozzle chokes.

- **Call:** `=COMPRESSIBLE.NOZZLE_CRITICAL_PRESSURE_RATIO(...)` with the inputs in the order of the table above
- **Inputs:** - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |

- **Result:** The critical ratio p*/p0 (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_CRITICAL_PRESSURE_RATIO(1.4)
= 0.528281787717
```

### nozzle_thrust_coefficient

**In plain words:** Gives the thrust coefficient F/(p0 A*) of a nozzle with the supersonic design solution.

- **Call:** `=COMPRESSIBLE.NOZZLE_THRUST_COEFFICIENT(...)` with the inputs in the order of the table above
- **Inputs:** - `area_ratio` (no unit): at least 1. - `ambient_pressure_ratio` (no unit): pa/p0, at least 0 (0 is vacuum). - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `ambient_pressure_ratio` | no unit |
  | `k` | no unit |

- **Result:** The thrust coefficient (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_THRUST_COEFFICIENT(2,0.05,1.4)
= 1.35760009695
```

### nozzle_thrust

**In plain words:** Gives the thrust from the thrust coefficient.

- **Call:** `=COMPRESSIBLE.NOZZLE_THRUST(...)` with the inputs in the order of the table above
- **Inputs:** - `throat_area` (m^2) and `p0` (Pa): greater than 0. - `coefficient` (no unit): finite.

  | Name | Unit |
  | --- | --- |
  | `throat_area` | m^2 |
  | `p0` | Pa |
  | `coefficient` | 1 |

- **Result:** The thrust in N.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_THRUST(0.001,1000000,1.5)
= 1500
```

### nozzle_characteristic_velocity

**In plain words:** Gives the characteristic velocity c* of the gas in the chamber.

- **Call:** `=COMPRESSIBLE.NOZZLE_CHARACTERISTIC_VELOCITY(...)` with the inputs in the order of the table above
- **Inputs:** - `t0` (K), `r` (J/(kg K)): greater than 0. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The characteristic velocity in m/s.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_CHARACTERISTIC_VELOCITY(3000,1.2,400)
= 1689.11713807
```

### nozzle_specific_impulse

**In plain words:** Gives the specific impulse in seconds from the thrust coefficient and the characteristic velocity.

- **Call:** `=COMPRESSIBLE.NOZZLE_SPECIFIC_IMPULSE(...)` with the inputs in the order of the table above
- **Inputs:** - `thrust_coefficient` (no unit): finite. - `characteristic_velocity` (m/s): greater than 0.

  | Name | Unit |
  | --- | --- |
  | `thrust_coefficient` | 1 |
  | `characteristic_velocity` | m/s |

- **Result:** The specific impulse in seconds.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_SPECIFIC_IMPULSE(1.5,1689)
= 258.345102558
```

### nozzle_discharge_mass_flow

**In plain words:** Gives the mass flow of a convergent nozzle or an orifice from the back pressure, and tells whether it is choked.

- **Call:** `=COMPRESSIBLE.NOZZLE_DISCHARGE_MASS_FLOW(...)` with the inputs in the order of the table above
- **Inputs:** - `area` (m^2), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0. - `back_pressure` (Pa): greater than 0 and at most `p0`. - `k` (no unit): greater than 1; `discharge_coefficient`: greater than 0 (1 for the ideal nozzle).

  | Name | Unit |
  | --- | --- |
  | `area` | m^2 |
  | `p0` | Pa |
  | `t0` | K |
  | `back_pressure` | Pa |
  | `k` | no unit |
  | `r` | J/(kg K) |
  | `discharge_coefficient` | no unit |

- **Result:** The pair (mass flow in kg/s, choked). `out` holds 2 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_DISCHARGE_MASS_FLOW(0.001,1000000,300,800000,1.4,287.05,0.9)
(row of 2 numbers) = 1.7195051015, 0
```

### nozzle_pressure_ratios

**In plain words:** Gives the three exit pressure ratios p/p0 that mark the regimes of a convergent-divergent nozzle.

- **Call:** `=COMPRESSIBLE.NOZZLE_PRESSURE_RATIOS(...)` with the inputs in the order of the table above
- **Inputs:** - `area_ratio` (no unit): exit area over throat area, at least 1. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `k` | no unit |

- **Result:** The triple (r1, r2, r3) (no unit). `out` holds 3 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_PRESSURE_RATIOS(2,1.4)
(row of 3 numbers) = 0.937162502432, 0.513400727996, 0.0939326457328
```

### nozzle_shock_location

**In plain words:** Finds the normal shock inside the divergent part of a choked nozzle.

- **Call:** `=COMPRESSIBLE.NOZZLE_SHOCK_LOCATION(...)` with the inputs in the order of the table above
- **Inputs:** - `area_ratio` (no unit): at least 1. - `back_pressure_ratio` (no unit): greater than 0 and at most 1; the regime must be `ShockInside`. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `back_pressure_ratio` | no unit |
  | `k` | no unit |

- **Result:** The tuple (shock Mach number, shock area ratio A/A*, exit Mach number, total pressure ratio across the shock). `out` holds 4 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_SHOCK_LOCATION(2,0.6,1.4)
(row of 4 numbers) = 2.0471572961, 1.75574926198, 0.471861371556, 0.69883617976
```

### isothermal_work_compression

**In plain words:** Gives the work to compress a gas at constant temperature.

- **Call:** `=COMPRESSIBLE.ISOTHERMAL_WORK_COMPRESSION(...)` with the inputs in the order of the table above
- **Inputs:** `p1`, `p2` (Pa), `t` (K), `z`, all above 0.

  | Name | Unit |
  | --- | --- |
  | `p1` | Pa |
  | `p2` | Pa |
  | `t` | K |
  | `z` | no unit |

- **Result:** Work in J/mol.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.ISOTHERMAL_WORK_COMPRESSION(100000,1000000,300,1)
= 5743.42730424
```

### isentropic_work_compression

**In plain words:** Gives the work to compress a gas along an isentrope, with the compressor efficiency.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_WORK_COMPRESSION(...)` with the inputs in the order of the table above
- **Inputs:** `t1` (K), `k` above 1, `p1`, `p2` (Pa), `z`, `eta` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `t1` | K |
  | `k` | no unit |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z` | no unit |
  | `eta` | no unit |

- **Result:** Work in J/mol.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.ISENTROPIC_WORK_COMPRESSION(300,1.4,100000,1000000,1,0.78)
= 10416.8769864
```

### isentropic_t_rise_compression

**In plain words:** Gives the outlet temperature of a compressor.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_T_RISE_COMPRESSION(...)` with the inputs in the order of the table above
- **Inputs:** `t1` (K), `p1`, `p2` (Pa), `k` above 1, `eta` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `t1` | K |
  | `p1` | Pa |
  | `p2` | Pa |
  | `k` | no unit |
  | `eta` | no unit |

- **Result:** Outlet temperature in K.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.ISENTROPIC_T_RISE_COMPRESSION(286.8,54050,432400,1.4,0.78)
= 585.162940797
```

### polytropic_exponent

**In plain words:** Gives the polytropic exponent from the polytropic efficiency.

- **Call:** `=COMPRESSIBLE.POLYTROPIC_EXPONENT(...)` with the inputs in the order of the table above
- **Inputs:** `k` above 1, `eta_p` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |
  | `eta_p` | no unit |

- **Result:** The exponent `n`.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.POLYTROPIC_EXPONENT(1.4,0.78)
= 1.57803468208
```

### polytropic_efficiency_from_exponent

**In plain words:** Gives the polytropic efficiency from the exponent (inverse of `polytropic_exponent`).

- **Call:** `=COMPRESSIBLE.POLYTROPIC_EFFICIENCY_FROM_EXPONENT(...)` with the inputs in the order of the table above
- **Inputs:** `k` above 1, `n` above 1.

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |
  | `n` | no unit |

- **Result:** `eta_p` in (0, 1].
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.POLYTROPIC_EFFICIENCY_FROM_EXPONENT(1.4,1.5)
= 0.857142857143
```

### isentropic_efficiency_from_polytropic

**In plain words:** Gives the isentropic efficiency of a compressor from its polytropic efficiency.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC(...)` with the inputs in the order of the table above
- **Inputs:** `pressure_ratio` above 1, `k` above 1, `eta_p` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `pressure_ratio` | no unit |
  | `k` | no unit |
  | `eta_p` | no unit |

- **Result:** `eta_s`.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC(10,1.4,0.78)
= 0.702761419126
```

### polytropic_efficiency_from_isentropic

**In plain words:** Gives the polytropic efficiency from the isentropic efficiency.

- **Call:** `=COMPRESSIBLE.POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC(...)` with the inputs in the order of the table above
- **Inputs:** `pressure_ratio` above 1, `k` above 1, `eta_s` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `pressure_ratio` | no unit |
  | `k` | no unit |
  | `eta_s` | no unit |

- **Result:** `eta_p`.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC(10,1.4,0.7)
= 0.777929219406
```

### compression_power

**In plain words:** Gives the compressor power from the work per mole and the molar flow.

- **Call:** `=COMPRESSIBLE.COMPRESSION_POWER(...)` with the inputs in the order of the table above
- **Inputs:** `work_per_mol` (J/mol), `molar_flow` (mol/s), both above 0.

  | Name | Unit |
  | --- | --- |
  | `work_per_mol` | J/mol |
  | `molar_flow` | mol/s |

- **Result:** Power in W.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.COMPRESSION_POWER(5000,3)
= 15000
```

### compression_power_mass

**In plain words:** Gives the compressor power from the work per mole, the molar mass and the mass flow.

- **Call:** `=COMPRESSIBLE.COMPRESSION_POWER_MASS(...)` with the inputs in the order of the table above
- **Inputs:** `work_per_mol` (J/mol), `molar_mass` (kg/mol), `mass_flow` (kg/s), all above 0.

  | Name | Unit |
  | --- | --- |
  | `work_per_mol` | J/mol |
  | `molar_mass` | kg/mol |
  | `mass_flow` | kg/s |

- **Result:** Power in W.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.COMPRESSION_POWER_MASS(5000,0.016,2)
= 625000
```

### nozzle_regime

**In plain words:** Tells how a convergent-divergent nozzle runs at a given back pressure: subsonic, shock inside, overexpanded, design or underexpanded.

- **Call:** `=COMPRESSIBLE.NOZZLE_REGIME(...)` with the inputs in the order of the table above
- **Inputs:** - `area_ratio` (no unit): at least 1. - `back_pressure_ratio` (no unit): greater than 0 and at most 1. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `back_pressure_ratio` | no unit |
  | `k` | no unit |

- **Result:** A `NozzleRegime` value. The result is an integer code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.NOZZLE_REGIME(2,0.6,1.4)
= 1
```

### pipeline_flow

**In plain words:** Gives the gas flow in a long pipeline from the named formula (Weymouth, Panhandle A and B, Spitzglass high pressure, Oliphant, Fritzsche, Muller or IGT).

- **Call:** `=COMPRESSIBLE.PIPELINE_FLOW(...)` with the 11 numbers of the pipeline input, then the formula code
- **Inputs:** `formula`, and a `PipelineInput` (`PipelineInput::new` sets `t_std` = 288.7 K, `p_std` = 101325 Pa, `z_avg` = 1, `efficiency` = 1, `viscosity` = 1e-5 Pa s): `sg`, `t_avg` (K), `length` (m), `diameter` (m), `p1`, `p2` (Pa, absolute).

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The volume flow in m^3/s at the standard state.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.PIPELINE_FLOW(0.693,277.15,160000,0.34,9000000,2000000,1,1,1e-05,288.7,101325,0)
= 34.8666199205
```

### pipeline_flow_all

**In plain words:** Gives the flow of all eight formulas at once, in the order of the enum, so you see how far they differ.

- **Call:** `=COMPRESSIBLE.PIPELINE_FLOW_ALL(...)` with the 11 numbers of the pipeline input, and no formula code
- **Inputs:** A `PipelineInput` and `out: &mut [T; 8]`.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |

- **Result:** `out` holds the eight flows in m^3/s. `out` holds 8 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.PIPELINE_FLOW_ALL(0.693,277.15,160000,0.34,9000000,2000000,1,1,1e-05,288.7,101325)
(row of 8 numbers) = 34.8666199205, 46.2617605856, 46.0365878585, 29.4267024628, 28.8515145314, 39.421493844, 60.4575872166, 48.9234691619
```

### pipeline_inlet_pressure

**In plain words:** Gives the inlet pressure that carries a given flow with a given outlet pressure.

- **Call:** `=COMPRESSIBLE.PIPELINE_INLET_PRESSURE(...)` with the 11 numbers of the pipeline input, then the flow q, then the formula code
- **Inputs:** `formula`, a `PipelineInput` (the field `p1` is not used) and the flow `q` in m^3/s at the standard state.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The inlet pressure in Pa.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.PIPELINE_INLET_PRESSURE(0.693,277.15,160000,0.34,9000000,2000000,1,1,1e-05,288.7,101325,34.8666199205,0)
= 9000000
```

### pipeline_outlet_pressure

**In plain words:** Gives the outlet pressure that results from a given flow and inlet pressure.

- **Call:** `=COMPRESSIBLE.PIPELINE_OUTLET_PRESSURE(...)` with the 11 numbers of the pipeline input, then the flow q, then the formula code
- **Inputs:** `formula`, a `PipelineInput` (the field `p2` is not used) and `q` in m^3/s.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The outlet pressure in Pa.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.PIPELINE_OUTLET_PRESSURE(0.693,277.15,160000,0.34,9000000,2000000,1,1,1e-05,288.7,101325,34.8666199205,0)
= 2000000
```

### pipeline_length

**In plain words:** Gives the pipe length that carries a given flow between two pressures.

- **Call:** `=COMPRESSIBLE.PIPELINE_LENGTH(...)` with the 11 numbers of the pipeline input, then the flow q, then the formula code
- **Inputs:** `formula`, a `PipelineInput` (the field `length` is not used) and `q`.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The length in m.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.PIPELINE_LENGTH(0.693,277.15,160000,0.34,9000000,2000000,1,1,1e-05,288.7,101325,34.8666199205,0)
= 160000
```

### pipeline_diameter

**In plain words:** Gives the inner diameter that carries a given flow between two pressures.

- **Call:** `=COMPRESSIBLE.PIPELINE_DIAMETER(...)` with the 11 numbers of the pipeline input, then the flow q, then the formula code
- **Inputs:** `formula`, a `PipelineInput` (the field `diameter` is not used) and `q`.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The diameter in m.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.PIPELINE_DIAMETER(0.693,277.15,160000,0.34,9000000,2000000,1,1,1e-05,288.7,101325,34.8666199205,0)
= 0.34
```

### isothermal_choke_pressure_ratio

**In plain words:** Tells you how far the pressure can fall along a long pipe at constant temperature before the flow reaches its maximum.

- **Call:** `=COMPRESSIBLE.ISOTHERMAL_CHOKE_PRESSURE_RATIO(...)` with the inputs in the order of the table above
- **Inputs:** - `loss` (no unit): `f L / D`, finite and at least 0.

  | Name | Unit |
  | --- | --- |
  | `loss` | 1 |

- **Result:** The ratio `p1 / p2*` (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.ISOTHERMAL_CHOKE_PRESSURE_RATIO(40)
= 6.69344892804
```

### isothermal_mass_flux

**In plain words:** Tells you how much gas per area flows through a long pipe at constant temperature when you know the pressure at both ends.

- **Call:** `=COMPRESSIBLE.ISOTHERMAL_MASS_FLUX(...)` with the inputs in the order of the table above
- **Inputs:** - `p1`, `p2` (Pa): inlet and outlet pressure, `0 < p2 <= p1`. - `temperature` (K): the gas temperature. `gas_constant` (J/(kg K)): the gas constant of the gas. - `friction_factor` (no unit): the Darcy factor. `length`, `diameter` (m): the pipe length and inner diameter.

  | Name | Unit |
  | --- | --- |
  | `p1` | Pa |
  | `p2` | Pa |
  | `temperature` | K |
  | `gas_constant` | J/(kg K) |
  | `friction_factor` | 1 |
  | `length` | m |
  | `diameter` | m |

- **Result:** `IsothermalFlow` with `mass_flux` (kg/(m^2 s)), `outlet_pressure` (Pa) and `choked`. `out` holds 3 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.ISOTHERMAL_MASS_FLUX(500000,450000,300,287.05,0.02,100,0.05)
(row of 3 numbers) = 117.121458382, 450000, 0
```

### isothermal_outlet_pressure

**In plain words:** Tells you the pressure at the end of a long pipe at constant temperature when you know the inlet pressure and the mass flux.

- **Call:** `=COMPRESSIBLE.ISOTHERMAL_OUTLET_PRESSURE(...)` with the inputs in the order of the table above
- **Inputs:** as [isothermal_mass_flux](#isothermal_mass_flux), with `p1` and `mass_flux` (kg/(m^2 s), at least 0) in place of `p1` and `p2`.

  | Name | Unit |
  | --- | --- |
  | `p1` | Pa |
  | `mass_flux` | kg/(m^2 s) |
  | `temperature` | K |
  | `gas_constant` | J/(kg K) |
  | `friction_factor` | 1 |
  | `length` | m |
  | `diameter` | m |

- **Result:** The outlet pressure `p2` (Pa).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.ISOTHERMAL_OUTLET_PRESSURE(500000,117.12,300,287.05,0.02,100,0.05)
= 450001.322066
```

### isothermal_inlet_pressure

**In plain words:** Tells you the pressure at the start of a long pipe at constant temperature when you know the outlet pressure and the mass flux.

- **Call:** `=COMPRESSIBLE.ISOTHERMAL_INLET_PRESSURE(...)` with the inputs in the order of the table above
- **Inputs:** as [isothermal_mass_flux](#isothermal_mass_flux), with `p2` and `mass_flux` (kg/(m^2 s), at least 0) in place of `p1` and `p2`.

  | Name | Unit |
  | --- | --- |
  | `p2` | Pa |
  | `mass_flux` | kg/(m^2 s) |
  | `temperature` | K |
  | `gas_constant` | J/(kg K) |
  | `friction_factor` | 1 |
  | `length` | m |
  | `diameter` | m |

- **Result:** The inlet pressure `p1` (Pa).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.ISOTHERMAL_INLET_PRESSURE(450000,117.12,300,287.05,0.02,100,0.05)
= 499998.811462
```

### adiabatic_mass_flux

**In plain words:** Tells you how much gas per area flows through a long insulated pipe when you know the pressure at both ends and the gas state at the start. It also gives the Mach numbers at both ends. Only the subsonic branch is solved.

- **Call:** `=COMPRESSIBLE.ADIABATIC_MASS_FLUX(...)` with the inputs in the order of the table above
- **Inputs:** - `gamma` (no unit): the heat capacity ratio `k`, greater than 1. - `p1`, `p2` (Pa), `t1` (K): the inlet static pressure, the outlet pressure and the inlet static temperature. - `gas_constant` (J/(kg K)), `loss` (no unit): `f L / D` with the Darcy factor `f`; add the loss coefficient `K` of fittings to it.

  | Name | Unit |
  | --- | --- |
  | `gamma` | 1 |
  | `p1` | Pa |
  | `t1` | K |
  | `p2` | Pa |
  | `gas_constant` | J/(kg K) |
  | `loss` | 1 |

- **Result:** `AdiabaticFlow` with `mass_flux`, `mach1`, `mach2`, `temperature2` (K), `outlet_pressure` and `choked`. `out` holds 6 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.ADIABATIC_MASS_FLUX(1.4,300000,300,250000,287.05,0.5)
(row of 6 numbers) = 625.641514037, 0.517225214918, 0.614298490441, 293.872049189, 250000, 0
```

### volumetric_flow_at_reference

**In plain words:** Turns a mass flow of gas into the volume flow at a pressure and temperature that you choose.

- **Call:** `=COMPRESSIBLE.VOLUMETRIC_FLOW_AT_REFERENCE(...)` with the inputs in the order of the table above
- **Inputs:** - `mass_flow` (kg/s, at least 0), `gas_constant` (J/(kg K)), `reference_pressure` (Pa), `reference_temperature` (K).

  | Name | Unit |
  | --- | --- |
  | `mass_flow` | kg/s |
  | `gas_constant` | J/(kg K) |
  | `reference_pressure` | Pa |
  | `reference_temperature` | K |

- **Result:** The volume flow in m^3/s.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```text
=COMPRESSIBLE.VOLUMETRIC_FLOW_AT_REFERENCE(1,287.05,101325,273.15)
= 0.773823908216
```

