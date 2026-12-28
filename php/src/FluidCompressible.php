<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h
// The function table of the page is made by the same tool.
declare(strict_types=1);

namespace RiceMath\FluidCompressible;

/** Static methods for every function of the C library. */
final class FluidCompressible
{
    /** Call `rm_comp_isentropic_temperature_ratio`. */
    public static function isentropicTemperatureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_temperature_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_temperature_ratio_f32`. */
    public static function isentropicTemperatureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_temperature_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_pressure_ratio`. */
    public static function isentropicPressureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_pressure_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_pressure_ratio_f32`. */
    public static function isentropicPressureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_pressure_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_density_ratio`. */
    public static function isentropicDensityRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_density_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_density_ratio_f32`. */
    public static function isentropicDensityRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_density_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_area_ratio`. */
    public static function isentropicAreaRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_area_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_area_ratio_f32`. */
    public static function isentropicAreaRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_area_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_mach_from_temperature_ratio`. */
    public static function isentropicMachFromTemperatureRatio(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_temperature_ratio($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_mach_from_temperature_ratio_f32`. */
    public static function isentropicMachFromTemperatureRatioF32(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_temperature_ratio_f32($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_mach_from_pressure_ratio`. */
    public static function isentropicMachFromPressureRatio(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_pressure_ratio($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_mach_from_pressure_ratio_f32`. */
    public static function isentropicMachFromPressureRatioF32(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_pressure_ratio_f32($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_mach_from_density_ratio`. */
    public static function isentropicMachFromDensityRatio(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_density_ratio($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_mach_from_density_ratio_f32`. */
    public static function isentropicMachFromDensityRatioF32(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_density_ratio_f32($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_mach_from_area_ratio`. */
    public static function isentropicMachFromAreaRatio(float $gamma, float $ratio, int $regime): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_area_ratio($gamma, $ratio, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_mach_from_area_ratio_f32`. */
    public static function isentropicMachFromAreaRatioF32(float $gamma, float $ratio, int $regime): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_area_ratio_f32($gamma, $ratio, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach`. */
    public static function normalShockMach(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach_f32`. */
    public static function normalShockMachF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_pressure_ratio`. */
    public static function normalShockPressureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pressure_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_pressure_ratio_f32`. */
    public static function normalShockPressureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pressure_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_density_ratio`. */
    public static function normalShockDensityRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_density_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_density_ratio_f32`. */
    public static function normalShockDensityRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_density_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_temperature_ratio`. */
    public static function normalShockTemperatureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_temperature_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_temperature_ratio_f32`. */
    public static function normalShockTemperatureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_temperature_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_total_pressure_ratio`. */
    public static function normalShockTotalPressureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_total_pressure_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_total_pressure_ratio_f32`. */
    public static function normalShockTotalPressureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_total_pressure_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_pitot_ratio`. */
    public static function normalShockPitotRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pitot_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_pitot_ratio_f32`. */
    public static function normalShockPitotRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pitot_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_deflection`. */
    public static function obliqueShockDeflection(float $gamma, float $mach, float $beta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_deflection($gamma, $mach, $beta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_deflection_f32`. */
    public static function obliqueShockDeflectionF32(float $gamma, float $mach, float $beta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_deflection_f32($gamma, $mach, $beta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_downstream_mach`. */
    public static function obliqueShockDownstreamMach(float $gamma, float $mach, float $beta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_downstream_mach($gamma, $mach, $beta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_downstream_mach_f32`. */
    public static function obliqueShockDownstreamMachF32(float $gamma, float $mach, float $beta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_downstream_mach_f32($gamma, $mach, $beta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_max_deflection`. */
    public static function obliqueShockMaxDeflection(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_max_deflection_f32`. */
    public static function obliqueShockMaxDeflectionF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_max_deflection_wave_angle`. */
    public static function obliqueShockMaxDeflectionWaveAngle(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection_wave_angle($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_max_deflection_wave_angle_f32`. */
    public static function obliqueShockMaxDeflectionWaveAngleF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection_wave_angle_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_sonic_wave_angle`. */
    public static function obliqueShockSonicWaveAngle(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_wave_angle($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_sonic_wave_angle_f32`. */
    public static function obliqueShockSonicWaveAngleF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_wave_angle_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_sonic_deflection`. */
    public static function obliqueShockSonicDeflection(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_deflection($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_sonic_deflection_f32`. */
    public static function obliqueShockSonicDeflectionF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_deflection_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_prandtl_meyer_angle`. */
    public static function prandtlMeyerAngle(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_angle($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_prandtl_meyer_angle_f32`. */
    public static function prandtlMeyerAngleF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_angle_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_prandtl_meyer_max_angle`. */
    public static function prandtlMeyerMaxAngle(float $gamma): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_max_angle($gamma, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_prandtl_meyer_max_angle_f32`. */
    public static function prandtlMeyerMaxAngleF32(float $gamma): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_max_angle_f32($gamma, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_prandtl_meyer_mach`. */
    public static function prandtlMeyerMach(float $gamma, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_mach($gamma, $nu, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_prandtl_meyer_mach_f32`. */
    public static function prandtlMeyerMachF32(float $gamma, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_mach_f32($gamma, $nu, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_expansion_fan_mach`. */
    public static function expansionFanMach(float $gamma, float $mach, float $turn): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_expansion_fan_mach($gamma, $mach, $turn, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_expansion_fan_mach_f32`. */
    public static function expansionFanMachF32(float $gamma, float $mach, float $turn): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_expansion_fan_mach_f32($gamma, $mach, $turn, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_mach_angle`. */
    public static function machAngle(float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_mach_angle($mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_mach_angle_f32`. */
    public static function machAngleF32(float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_mach_angle_f32($mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_temperature_ratio`. */
    public static function fannoTemperatureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_temperature_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_temperature_ratio_f32`. */
    public static function fannoTemperatureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_temperature_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_pressure_ratio`. */
    public static function fannoPressureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_pressure_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_pressure_ratio_f32`. */
    public static function fannoPressureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_pressure_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_density_ratio`. */
    public static function fannoDensityRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_density_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_density_ratio_f32`. */
    public static function fannoDensityRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_density_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_velocity_ratio`. */
    public static function fannoVelocityRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_velocity_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_velocity_ratio_f32`. */
    public static function fannoVelocityRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_velocity_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_total_pressure_ratio`. */
    public static function fannoTotalPressureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_total_pressure_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_total_pressure_ratio_f32`. */
    public static function fannoTotalPressureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_total_pressure_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_friction_parameter`. */
    public static function fannoFrictionParameter(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_friction_parameter($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_friction_parameter_f32`. */
    public static function fannoFrictionParameterF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_friction_parameter_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_pressure_ratio`. */
    public static function rayleighPressureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_pressure_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_pressure_ratio_f32`. */
    public static function rayleighPressureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_pressure_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_temperature_ratio`. */
    public static function rayleighTemperatureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_temperature_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_temperature_ratio_f32`. */
    public static function rayleighTemperatureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_temperature_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_density_ratio`. */
    public static function rayleighDensityRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_density_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_density_ratio_f32`. */
    public static function rayleighDensityRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_density_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_velocity_ratio`. */
    public static function rayleighVelocityRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_velocity_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_velocity_ratio_f32`. */
    public static function rayleighVelocityRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_velocity_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_total_temperature_ratio`. */
    public static function rayleighTotalTemperatureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_temperature_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_total_temperature_ratio_f32`. */
    public static function rayleighTotalTemperatureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_temperature_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_total_pressure_ratio`. */
    public static function rayleighTotalPressureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_pressure_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_total_pressure_ratio_f32`. */
    public static function rayleighTotalPressureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_pressure_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach_from_pressure_ratio`. */
    public static function normalShockMachFromPressureRatio(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_pressure_ratio($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach_from_pressure_ratio_f32`. */
    public static function normalShockMachFromPressureRatioF32(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_pressure_ratio_f32($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach_from_density_ratio`. */
    public static function normalShockMachFromDensityRatio(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_density_ratio($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach_from_density_ratio_f32`. */
    public static function normalShockMachFromDensityRatioF32(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_density_ratio_f32($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach_from_temperature_ratio`. */
    public static function normalShockMachFromTemperatureRatio(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_temperature_ratio($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach_from_temperature_ratio_f32`. */
    public static function normalShockMachFromTemperatureRatioF32(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_temperature_ratio_f32($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach_from_total_pressure_ratio`. */
    public static function normalShockMachFromTotalPressureRatio(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_total_pressure_ratio($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach_from_total_pressure_ratio_f32`. */
    public static function normalShockMachFromTotalPressureRatioF32(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_total_pressure_ratio_f32($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach_from_downstream_mach`. */
    public static function normalShockMachFromDownstreamMach(float $gamma, float $mach2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_downstream_mach($gamma, $mach2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_normal_shock_mach_from_downstream_mach_f32`. */
    public static function normalShockMachFromDownstreamMachF32(float $gamma, float $mach2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_downstream_mach_f32($gamma, $mach2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_mach_from_temperature_ratio`. */
    public static function fannoMachFromTemperatureRatio(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_temperature_ratio($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_mach_from_temperature_ratio_f32`. */
    public static function fannoMachFromTemperatureRatioF32(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_temperature_ratio_f32($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_mach_from_pressure_ratio`. */
    public static function fannoMachFromPressureRatio(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_pressure_ratio($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_mach_from_pressure_ratio_f32`. */
    public static function fannoMachFromPressureRatioF32(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_pressure_ratio_f32($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_mach_from_pressure_ratio`. */
    public static function rayleighMachFromPressureRatio(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_pressure_ratio($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_mach_from_pressure_ratio_f32`. */
    public static function rayleighMachFromPressureRatioF32(float $gamma, float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_pressure_ratio_f32($gamma, $ratio, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_mach_from_friction_parameter`. */
    public static function fannoMachFromFrictionParameter(float $gamma, float $value, int $regime): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_friction_parameter($gamma, $value, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_mach_from_friction_parameter_f32`. */
    public static function fannoMachFromFrictionParameterF32(float $gamma, float $value, int $regime): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_friction_parameter_f32($gamma, $value, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_mach_from_total_pressure_ratio`. */
    public static function fannoMachFromTotalPressureRatio(float $gamma, float $ratio, int $regime): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_total_pressure_ratio($gamma, $ratio, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_fanno_mach_from_total_pressure_ratio_f32`. */
    public static function fannoMachFromTotalPressureRatioF32(float $gamma, float $ratio, int $regime): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_total_pressure_ratio_f32($gamma, $ratio, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_mach_from_total_temperature_ratio`. */
    public static function rayleighMachFromTotalTemperatureRatio(float $gamma, float $ratio, int $regime): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_temperature_ratio($gamma, $ratio, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_mach_from_total_temperature_ratio_f32`. */
    public static function rayleighMachFromTotalTemperatureRatioF32(float $gamma, float $ratio, int $regime): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_temperature_ratio_f32($gamma, $ratio, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_mach_from_total_pressure_ratio`. */
    public static function rayleighMachFromTotalPressureRatio(float $gamma, float $ratio, int $regime): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_pressure_ratio($gamma, $ratio, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_rayleigh_mach_from_total_pressure_ratio_f32`. */
    public static function rayleighMachFromTotalPressureRatioF32(float $gamma, float $ratio, int $regime): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_pressure_ratio_f32($gamma, $ratio, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_wave_angle`. */
    public static function obliqueShockWaveAngle(float $gamma, float $mach, float $theta, int $branch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_wave_angle($gamma, $mach, $theta, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_oblique_shock_wave_angle_f32`. */
    public static function obliqueShockWaveAngleF32(float $gamma, float $mach, float $theta, int $branch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_wave_angle_f32($gamma, $mach, $theta, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_error_kind`. */
    public static function errorKind(int $code): ErrorKind
    {
        return ErrorKind::fromNumber(Native::ffi()->rm_comp_error_kind($code));
    }

    /** Call `rm_comp_error_kind_name`. */
    public static function errorKindName(int $code): string
    {
        return Native::ffi()->rm_comp_error_kind_name($code);
    }

    /** Call `rm_comp_status_name`. */
    public static function statusName(int $status): string
    {
        return Native::ffi()->rm_comp_status_name($status);
    }

    /** Call `rm_comp_version`. */
    public static function version(): string
    {
        return Native::ffi()->rm_comp_version();
    }

    /** Call `rm_comp_nozzle_mass_flow_parameter`. */
    public static function nozzleMassFlowParameter(float $mach, float $k): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_mass_flow_parameter($mach, $k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_mass_flow_parameter_f32`. */
    public static function nozzleMassFlowParameterF32(float $mach, float $k): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_mass_flow_parameter_f32($mach, $k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_choked_flow_parameter`. */
    public static function nozzleChokedFlowParameter(float $k): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_choked_flow_parameter($k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_choked_flow_parameter_f32`. */
    public static function nozzleChokedFlowParameterF32(float $k): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_choked_flow_parameter_f32($k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_mass_flow`. */
    public static function nozzleMassFlow(float $area, float $mach, float $p0, float $t0, float $k, float $r): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_mass_flow($area, $mach, $p0, $t0, $k, $r, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_mass_flow_f32`. */
    public static function nozzleMassFlowF32(float $area, float $mach, float $p0, float $t0, float $k, float $r): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_mass_flow_f32($area, $mach, $p0, $t0, $k, $r, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_choked_mass_flow`. */
    public static function nozzleChokedMassFlow(float $throatArea, float $p0, float $t0, float $k, float $r): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_choked_mass_flow($throatArea, $p0, $t0, $k, $r, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_choked_mass_flow_f32`. */
    public static function nozzleChokedMassFlowF32(float $throatArea, float $p0, float $t0, float $k, float $r): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_choked_mass_flow_f32($throatArea, $p0, $t0, $k, $r, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_throat_area_for_mass_flow`. */
    public static function nozzleThroatAreaForMassFlow(float $mdot, float $p0, float $t0, float $k, float $r): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_throat_area_for_mass_flow($mdot, $p0, $t0, $k, $r, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_throat_area_for_mass_flow_f32`. */
    public static function nozzleThroatAreaForMassFlowF32(float $mdot, float $p0, float $t0, float $k, float $r): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_throat_area_for_mass_flow_f32($mdot, $p0, $t0, $k, $r, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_critical_pressure_ratio`. */
    public static function nozzleCriticalPressureRatio(float $k): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_critical_pressure_ratio($k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_critical_pressure_ratio_f32`. */
    public static function nozzleCriticalPressureRatioF32(float $k): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_critical_pressure_ratio_f32($k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_thrust_coefficient`. */
    public static function nozzleThrustCoefficient(float $areaRatio, float $ambientPressureRatio, float $k): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_thrust_coefficient($areaRatio, $ambientPressureRatio, $k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_thrust_coefficient_f32`. */
    public static function nozzleThrustCoefficientF32(float $areaRatio, float $ambientPressureRatio, float $k): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_thrust_coefficient_f32($areaRatio, $ambientPressureRatio, $k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_thrust`. */
    public static function nozzleThrust(float $throatArea, float $p0, float $coefficient): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_thrust($throatArea, $p0, $coefficient, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_thrust_f32`. */
    public static function nozzleThrustF32(float $throatArea, float $p0, float $coefficient): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_thrust_f32($throatArea, $p0, $coefficient, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_characteristic_velocity`. */
    public static function nozzleCharacteristicVelocity(float $t0, float $k, float $r): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_characteristic_velocity($t0, $k, $r, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_characteristic_velocity_f32`. */
    public static function nozzleCharacteristicVelocityF32(float $t0, float $k, float $r): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_characteristic_velocity_f32($t0, $k, $r, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_specific_impulse`. */
    public static function nozzleSpecificImpulse(float $thrustCoefficient, float $characteristicVelocity): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_specific_impulse($thrustCoefficient, $characteristicVelocity, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_specific_impulse_f32`. */
    public static function nozzleSpecificImpulseF32(float $thrustCoefficient, float $characteristicVelocity): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_specific_impulse_f32($thrustCoefficient, $characteristicVelocity, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_discharge_mass_flow`. */
    public static function nozzleDischargeMassFlow(float $area, float $p0, float $t0, float $backPressure, float $k, float $r, float $dischargeCoefficient): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_discharge_mass_flow($area, $p0, $t0, $backPressure, $k, $r, $dischargeCoefficient, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 2);
    }

    /** Call `rm_comp_nozzle_discharge_mass_flow_f32`. */
    public static function nozzleDischargeMassFlowF32(float $area, float $p0, float $t0, float $backPressure, float $k, float $r, float $dischargeCoefficient): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_discharge_mass_flow_f32($area, $p0, $t0, $backPressure, $k, $r, $dischargeCoefficient, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 2);
    }

    /** Call `rm_comp_nozzle_pressure_ratios`. */
    public static function nozzlePressureRatios(float $areaRatio, float $k): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_pressure_ratios($areaRatio, $k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 3);
    }

    /** Call `rm_comp_nozzle_pressure_ratios_f32`. */
    public static function nozzlePressureRatiosF32(float $areaRatio, float $k): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_pressure_ratios_f32($areaRatio, $k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 3);
    }

    /** Call `rm_comp_nozzle_shock_location`. */
    public static function nozzleShockLocation(float $areaRatio, float $backPressureRatio, float $k): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[4]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_shock_location($areaRatio, $backPressureRatio, $k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 4);
    }

    /** Call `rm_comp_nozzle_shock_location_f32`. */
    public static function nozzleShockLocationF32(float $areaRatio, float $backPressureRatio, float $k): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[4]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_shock_location_f32($areaRatio, $backPressureRatio, $k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 4);
    }

    /** Call `rm_comp_isothermal_work_compression`. */
    public static function isothermalWorkCompression(float $p1, float $p2, float $t, float $z): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isothermal_work_compression($p1, $p2, $t, $z, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isothermal_work_compression_f32`. */
    public static function isothermalWorkCompressionF32(float $p1, float $p2, float $t, float $z): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isothermal_work_compression_f32($p1, $p2, $t, $z, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_work_compression`. */
    public static function isentropicWorkCompression(float $t1, float $k, float $p1, float $p2, float $z, float $eta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_work_compression($t1, $k, $p1, $p2, $z, $eta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_work_compression_f32`. */
    public static function isentropicWorkCompressionF32(float $t1, float $k, float $p1, float $p2, float $z, float $eta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_work_compression_f32($t1, $k, $p1, $p2, $z, $eta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_t_rise_compression`. */
    public static function isentropicTRiseCompression(float $t1, float $p1, float $p2, float $k, float $eta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_t_rise_compression($t1, $p1, $p2, $k, $eta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_t_rise_compression_f32`. */
    public static function isentropicTRiseCompressionF32(float $t1, float $p1, float $p2, float $k, float $eta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_t_rise_compression_f32($t1, $p1, $p2, $k, $eta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_polytropic_exponent`. */
    public static function polytropicExponent(float $k, float $etaP): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_polytropic_exponent($k, $etaP, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_polytropic_exponent_f32`. */
    public static function polytropicExponentF32(float $k, float $etaP): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_polytropic_exponent_f32($k, $etaP, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_polytropic_efficiency_from_exponent`. */
    public static function polytropicEfficiencyFromExponent(float $k, float $n): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_polytropic_efficiency_from_exponent($k, $n, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_polytropic_efficiency_from_exponent_f32`. */
    public static function polytropicEfficiencyFromExponentF32(float $k, float $n): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_polytropic_efficiency_from_exponent_f32($k, $n, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_efficiency_from_polytropic`. */
    public static function isentropicEfficiencyFromPolytropic(float $pressureRatio, float $k, float $etaP): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_efficiency_from_polytropic($pressureRatio, $k, $etaP, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isentropic_efficiency_from_polytropic_f32`. */
    public static function isentropicEfficiencyFromPolytropicF32(float $pressureRatio, float $k, float $etaP): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_efficiency_from_polytropic_f32($pressureRatio, $k, $etaP, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_polytropic_efficiency_from_isentropic`. */
    public static function polytropicEfficiencyFromIsentropic(float $pressureRatio, float $k, float $etaS): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_polytropic_efficiency_from_isentropic($pressureRatio, $k, $etaS, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_polytropic_efficiency_from_isentropic_f32`. */
    public static function polytropicEfficiencyFromIsentropicF32(float $pressureRatio, float $k, float $etaS): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_polytropic_efficiency_from_isentropic_f32($pressureRatio, $k, $etaS, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_compression_power`. */
    public static function compressionPower(float $workPerMol, float $molarFlow): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_compression_power($workPerMol, $molarFlow, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_compression_power_f32`. */
    public static function compressionPowerF32(float $workPerMol, float $molarFlow): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_compression_power_f32($workPerMol, $molarFlow, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_compression_power_mass`. */
    public static function compressionPowerMass(float $workPerMol, float $molarMass, float $massFlow): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_compression_power_mass($workPerMol, $molarMass, $massFlow, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_compression_power_mass_f32`. */
    public static function compressionPowerMassF32(float $workPerMol, float $molarMass, float $massFlow): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_compression_power_mass_f32($workPerMol, $molarMass, $massFlow, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_regime`. */
    public static function nozzleRegime(float $areaRatio, float $backPressureRatio, float $k): int
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_regime($areaRatio, $backPressureRatio, $k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_pipeline_flow`. */
    public static function pipelineFlow(int $formula, PipelineInput $input): float
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_flow($formula, $pi, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_pipeline_flow_all`. */
    public static function pipelineFlowAll(PipelineInput $input): array
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input');
        $out = $ffi->new('double[8]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_flow_all($pi, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 8);
    }

    /** Call `rm_comp_pipeline_inlet_pressure`. */
    public static function pipelineInletPressure(int $formula, PipelineInput $input, float $q): float
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_inlet_pressure($formula, $pi, $q, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_pipeline_outlet_pressure`. */
    public static function pipelineOutletPressure(int $formula, PipelineInput $input, float $q): float
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_outlet_pressure($formula, $pi, $q, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_pipeline_length`. */
    public static function pipelineLength(int $formula, PipelineInput $input, float $q): float
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_length($formula, $pi, $q, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_pipeline_diameter`. */
    public static function pipelineDiameter(int $formula, PipelineInput $input, float $q): float
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_diameter($formula, $pi, $q, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_nozzle_regime_f32`. */
    public static function nozzleRegimeF32(float $areaRatio, float $backPressureRatio, float $k): int
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_nozzle_regime_f32($areaRatio, $backPressureRatio, $k, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_pipeline_flow_f32`. */
    public static function pipelineFlowF32(int $formula, PipelineInput $input): float
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input_f32');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_flow_f32($formula, $pi, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_pipeline_flow_all_f32`. */
    public static function pipelineFlowAllF32(PipelineInput $input): array
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input_f32');
        $out = $ffi->new('float[8]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_flow_all_f32($pi, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 8);
    }

    /** Call `rm_comp_pipeline_inlet_pressure_f32`. */
    public static function pipelineInletPressureF32(int $formula, PipelineInput $input, float $q): float
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input_f32');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_inlet_pressure_f32($formula, $pi, $q, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_pipeline_outlet_pressure_f32`. */
    public static function pipelineOutletPressureF32(int $formula, PipelineInput $input, float $q): float
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input_f32');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_outlet_pressure_f32($formula, $pi, $q, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_pipeline_length_f32`. */
    public static function pipelineLengthF32(int $formula, PipelineInput $input, float $q): float
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input_f32');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_length_f32($formula, $pi, $q, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_pipeline_diameter_f32`. */
    public static function pipelineDiameterF32(int $formula, PipelineInput $input, float $q): float
    {
        $ffi = Native::ffi();
        $pi = Native::pipelineInput($input, 'rm_comp_pipeline_input_f32');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_pipeline_diameter_f32($formula, $pi, $q, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isothermal_choke_pressure_ratio`. */
    public static function isothermalChokePressureRatio(float $loss): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isothermal_choke_pressure_ratio($loss, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isothermal_mass_flux`. */
    public static function isothermalMassFlux(float $p1, float $p2, float $temperature, float $gasConstant, float $frictionFactor, float $length, float $diameter): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isothermal_mass_flux($p1, $p2, $temperature, $gasConstant, $frictionFactor, $length, $diameter, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 3);
    }

    /** Call `rm_comp_isothermal_outlet_pressure`. */
    public static function isothermalOutletPressure(float $p1, float $massFlux, float $temperature, float $gasConstant, float $frictionFactor, float $length, float $diameter): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isothermal_outlet_pressure($p1, $massFlux, $temperature, $gasConstant, $frictionFactor, $length, $diameter, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isothermal_inlet_pressure`. */
    public static function isothermalInletPressure(float $p2, float $massFlux, float $temperature, float $gasConstant, float $frictionFactor, float $length, float $diameter): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isothermal_inlet_pressure($p2, $massFlux, $temperature, $gasConstant, $frictionFactor, $length, $diameter, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_adiabatic_mass_flux`. */
    public static function adiabaticMassFlux(float $gamma, float $p1, float $t1, float $p2, float $gasConstant, float $loss): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[6]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_adiabatic_mass_flux($gamma, $p1, $t1, $p2, $gasConstant, $loss, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 6);
    }

    /** Call `rm_comp_volumetric_flow_at_reference`. */
    public static function volumetricFlowAtReference(float $massFlow, float $gasConstant, float $referencePressure, float $referenceTemperature): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_volumetric_flow_at_reference($massFlow, $gasConstant, $referencePressure, $referenceTemperature, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isothermal_choke_pressure_ratio_f32`. */
    public static function isothermalChokePressureRatioF32(float $loss): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isothermal_choke_pressure_ratio_f32($loss, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isothermal_mass_flux_f32`. */
    public static function isothermalMassFluxF32(float $p1, float $p2, float $temperature, float $gasConstant, float $frictionFactor, float $length, float $diameter): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isothermal_mass_flux_f32($p1, $p2, $temperature, $gasConstant, $frictionFactor, $length, $diameter, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 3);
    }

    /** Call `rm_comp_isothermal_outlet_pressure_f32`. */
    public static function isothermalOutletPressureF32(float $p1, float $massFlux, float $temperature, float $gasConstant, float $frictionFactor, float $length, float $diameter): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isothermal_outlet_pressure_f32($p1, $massFlux, $temperature, $gasConstant, $frictionFactor, $length, $diameter, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_isothermal_inlet_pressure_f32`. */
    public static function isothermalInletPressureF32(float $p2, float $massFlux, float $temperature, float $gasConstant, float $frictionFactor, float $length, float $diameter): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isothermal_inlet_pressure_f32($p2, $massFlux, $temperature, $gasConstant, $frictionFactor, $length, $diameter, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_adiabatic_mass_flux_f32`. */
    public static function adiabaticMassFluxF32(float $gamma, float $p1, float $t1, float $p2, float $gasConstant, float $loss): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[6]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_adiabatic_mass_flux_f32($gamma, $p1, $t1, $p2, $gasConstant, $loss, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 6);
    }

    /** Call `rm_comp_volumetric_flow_at_reference_f32`. */
    public static function volumetricFlowAtReferenceF32(float $massFlow, float $gasConstant, float $referencePressure, float $referenceTemperature): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_volumetric_flow_at_reference_f32($massFlow, $gasConstant, $referencePressure, $referenceTemperature, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_fluid_compressible_note_text`. */
    public static function noteText(int $note): string
    {
        return Native::ffi()->rm_fluid_compressible_note_text($note);
    }

    /** Call `rm_fluid_compressible_u_status_name`. */
    public static function uStatusName(int $status): string
    {
        return Native::ffi()->rm_fluid_compressible_u_status_name($status);
    }

    /** Call `rm_comp_isentropic_temperature_ratio_u`. */
    public static function isentropicTemperatureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_temperature_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_temperature_ratio_f32_u`. */
    public static function isentropicTemperatureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_temperature_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_temperature_ratio_propagate`. */
    public static function isentropicTemperatureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_temperature_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_temperature_ratio_f32_propagate`. */
    public static function isentropicTemperatureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_temperature_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_pressure_ratio_u`. */
    public static function isentropicPressureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_pressure_ratio_f32_u`. */
    public static function isentropicPressureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_pressure_ratio_propagate`. */
    public static function isentropicPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_pressure_ratio_f32_propagate`. */
    public static function isentropicPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_density_ratio_u`. */
    public static function isentropicDensityRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_density_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_density_ratio_f32_u`. */
    public static function isentropicDensityRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_density_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_density_ratio_propagate`. */
    public static function isentropicDensityRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_density_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_density_ratio_f32_propagate`. */
    public static function isentropicDensityRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_density_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_area_ratio_u`. */
    public static function isentropicAreaRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_area_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_area_ratio_f32_u`. */
    public static function isentropicAreaRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_area_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_area_ratio_propagate`. */
    public static function isentropicAreaRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_area_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_area_ratio_f32_propagate`. */
    public static function isentropicAreaRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_area_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_mach_from_temperature_ratio_u`. */
    public static function isentropicMachFromTemperatureRatioU(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_temperature_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_mach_from_temperature_ratio_f32_u`. */
    public static function isentropicMachFromTemperatureRatioF32U(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_temperature_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_mach_from_temperature_ratio_propagate`. */
    public static function isentropicMachFromTemperatureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_temperature_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_mach_from_temperature_ratio_f32_propagate`. */
    public static function isentropicMachFromTemperatureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_temperature_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_mach_from_pressure_ratio_u`. */
    public static function isentropicMachFromPressureRatioU(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_mach_from_pressure_ratio_f32_u`. */
    public static function isentropicMachFromPressureRatioF32U(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_mach_from_pressure_ratio_propagate`. */
    public static function isentropicMachFromPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_mach_from_pressure_ratio_f32_propagate`. */
    public static function isentropicMachFromPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_mach_from_density_ratio_u`. */
    public static function isentropicMachFromDensityRatioU(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_density_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_mach_from_density_ratio_f32_u`. */
    public static function isentropicMachFromDensityRatioF32U(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_density_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_mach_from_density_ratio_propagate`. */
    public static function isentropicMachFromDensityRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_density_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_mach_from_density_ratio_f32_propagate`. */
    public static function isentropicMachFromDensityRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_density_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_mach_from_area_ratio_u`. */
    public static function isentropicMachFromAreaRatioU(Measured $gamma, Measured $ratio, int $regime): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_area_ratio_u($m0, $m1, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_mach_from_area_ratio_f32_u`. */
    public static function isentropicMachFromAreaRatioF32U(Measured $gamma, Measured $ratio, int $regime): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_area_ratio_f32_u($m0, $m1, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_isentropic_mach_from_area_ratio_propagate`. */
    public static function isentropicMachFromAreaRatioPropagate(array $values, array $stdDevs, ?array $correlation, int $regime): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_area_ratio_propagate($cv, $cs, $cc, $regime, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_isentropic_mach_from_area_ratio_f32_propagate`. */
    public static function isentropicMachFromAreaRatioF32Propagate(array $values, array $stdDevs, ?array $correlation, int $regime): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_isentropic_mach_from_area_ratio_f32_propagate($cv, $cs, $cc, $regime, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_u`. */
    public static function normalShockMachU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_f32_u`. */
    public static function normalShockMachF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_propagate`. */
    public static function normalShockMachPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_f32_propagate`. */
    public static function normalShockMachF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_pressure_ratio_u`. */
    public static function normalShockPressureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_pressure_ratio_f32_u`. */
    public static function normalShockPressureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_pressure_ratio_propagate`. */
    public static function normalShockPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_pressure_ratio_f32_propagate`. */
    public static function normalShockPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_density_ratio_u`. */
    public static function normalShockDensityRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_density_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_density_ratio_f32_u`. */
    public static function normalShockDensityRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_density_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_density_ratio_propagate`. */
    public static function normalShockDensityRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_density_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_density_ratio_f32_propagate`. */
    public static function normalShockDensityRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_density_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_temperature_ratio_u`. */
    public static function normalShockTemperatureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_temperature_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_temperature_ratio_f32_u`. */
    public static function normalShockTemperatureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_temperature_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_temperature_ratio_propagate`. */
    public static function normalShockTemperatureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_temperature_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_temperature_ratio_f32_propagate`. */
    public static function normalShockTemperatureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_temperature_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_total_pressure_ratio_u`. */
    public static function normalShockTotalPressureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_total_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_total_pressure_ratio_f32_u`. */
    public static function normalShockTotalPressureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_total_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_total_pressure_ratio_propagate`. */
    public static function normalShockTotalPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_total_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_total_pressure_ratio_f32_propagate`. */
    public static function normalShockTotalPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_total_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_pitot_ratio_u`. */
    public static function normalShockPitotRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pitot_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_pitot_ratio_f32_u`. */
    public static function normalShockPitotRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pitot_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_pitot_ratio_propagate`. */
    public static function normalShockPitotRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pitot_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_pitot_ratio_f32_propagate`. */
    public static function normalShockPitotRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_pitot_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_deflection_u`. */
    public static function obliqueShockDeflectionU(Measured $gamma, Measured $mach, Measured $beta): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $m2 = Native::measured($beta, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_deflection_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_deflection_f32_u`. */
    public static function obliqueShockDeflectionF32U(Measured $gamma, Measured $mach, Measured $beta): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $m2 = Native::measured($beta, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_deflection_f32_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_deflection_propagate`. */
    public static function obliqueShockDeflectionPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 3, 'values');
        $cs = Native::vector('double', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_deflection_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_deflection_f32_propagate`. */
    public static function obliqueShockDeflectionF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 3, 'values');
        $cs = Native::vector('float', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_deflection_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_downstream_mach_u`. */
    public static function obliqueShockDownstreamMachU(Measured $gamma, Measured $mach, Measured $beta): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $m2 = Native::measured($beta, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_downstream_mach_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_downstream_mach_f32_u`. */
    public static function obliqueShockDownstreamMachF32U(Measured $gamma, Measured $mach, Measured $beta): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $m2 = Native::measured($beta, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_downstream_mach_f32_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_downstream_mach_propagate`. */
    public static function obliqueShockDownstreamMachPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 3, 'values');
        $cs = Native::vector('double', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_downstream_mach_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_downstream_mach_f32_propagate`. */
    public static function obliqueShockDownstreamMachF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 3, 'values');
        $cs = Native::vector('float', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_downstream_mach_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_max_deflection_u`. */
    public static function obliqueShockMaxDeflectionU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_max_deflection_f32_u`. */
    public static function obliqueShockMaxDeflectionF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_max_deflection_propagate`. */
    public static function obliqueShockMaxDeflectionPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_max_deflection_f32_propagate`. */
    public static function obliqueShockMaxDeflectionF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_max_deflection_wave_angle_u`. */
    public static function obliqueShockMaxDeflectionWaveAngleU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection_wave_angle_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_max_deflection_wave_angle_f32_u`. */
    public static function obliqueShockMaxDeflectionWaveAngleF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection_wave_angle_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_max_deflection_wave_angle_propagate`. */
    public static function obliqueShockMaxDeflectionWaveAnglePropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection_wave_angle_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_max_deflection_wave_angle_f32_propagate`. */
    public static function obliqueShockMaxDeflectionWaveAngleF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_max_deflection_wave_angle_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_sonic_wave_angle_u`. */
    public static function obliqueShockSonicWaveAngleU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_wave_angle_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_sonic_wave_angle_f32_u`. */
    public static function obliqueShockSonicWaveAngleF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_wave_angle_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_sonic_wave_angle_propagate`. */
    public static function obliqueShockSonicWaveAnglePropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_wave_angle_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_sonic_wave_angle_f32_propagate`. */
    public static function obliqueShockSonicWaveAngleF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_wave_angle_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_sonic_deflection_u`. */
    public static function obliqueShockSonicDeflectionU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_deflection_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_sonic_deflection_f32_u`. */
    public static function obliqueShockSonicDeflectionF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_deflection_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_sonic_deflection_propagate`. */
    public static function obliqueShockSonicDeflectionPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_deflection_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_sonic_deflection_f32_propagate`. */
    public static function obliqueShockSonicDeflectionF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_sonic_deflection_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_prandtl_meyer_angle_u`. */
    public static function prandtlMeyerAngleU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_angle_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_prandtl_meyer_angle_f32_u`. */
    public static function prandtlMeyerAngleF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_angle_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_prandtl_meyer_angle_propagate`. */
    public static function prandtlMeyerAnglePropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_angle_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_prandtl_meyer_angle_f32_propagate`. */
    public static function prandtlMeyerAngleF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_angle_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_prandtl_meyer_max_angle_u`. */
    public static function prandtlMeyerMaxAngleU(Measured $gamma): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_max_angle_u($m0, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_prandtl_meyer_max_angle_f32_u`. */
    public static function prandtlMeyerMaxAngleF32U(Measured $gamma): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_max_angle_f32_u($m0, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_prandtl_meyer_max_angle_propagate`. */
    public static function prandtlMeyerMaxAnglePropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 1, 'values');
        $cs = Native::vector('double', $stdDevs, 1, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 1, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_max_angle_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 1),
            null,
        );
    }

    /** Call `rm_comp_prandtl_meyer_max_angle_f32_propagate`. */
    public static function prandtlMeyerMaxAngleF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 1, 'values');
        $cs = Native::vector('float', $stdDevs, 1, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 1, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_max_angle_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 1),
            null,
        );
    }

    /** Call `rm_comp_prandtl_meyer_mach_u`. */
    public static function prandtlMeyerMachU(Measured $gamma, Measured $nu): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($nu, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_mach_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_prandtl_meyer_mach_f32_u`. */
    public static function prandtlMeyerMachF32U(Measured $gamma, Measured $nu): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($nu, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_mach_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_prandtl_meyer_mach_propagate`. */
    public static function prandtlMeyerMachPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_mach_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_prandtl_meyer_mach_f32_propagate`. */
    public static function prandtlMeyerMachF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_prandtl_meyer_mach_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_expansion_fan_mach_u`. */
    public static function expansionFanMachU(Measured $gamma, Measured $mach, Measured $turn): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $m2 = Native::measured($turn, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_expansion_fan_mach_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_expansion_fan_mach_f32_u`. */
    public static function expansionFanMachF32U(Measured $gamma, Measured $mach, Measured $turn): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $m2 = Native::measured($turn, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_expansion_fan_mach_f32_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_expansion_fan_mach_propagate`. */
    public static function expansionFanMachPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 3, 'values');
        $cs = Native::vector('double', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_expansion_fan_mach_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_expansion_fan_mach_f32_propagate`. */
    public static function expansionFanMachF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 3, 'values');
        $cs = Native::vector('float', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_expansion_fan_mach_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_mach_angle_u`. */
    public static function machAngleU(Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_mach_angle_u($m0, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_mach_angle_f32_u`. */
    public static function machAngleF32U(Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_mach_angle_f32_u($m0, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_mach_angle_propagate`. */
    public static function machAnglePropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 1, 'values');
        $cs = Native::vector('double', $stdDevs, 1, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 1, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_mach_angle_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 1),
            null,
        );
    }

    /** Call `rm_comp_mach_angle_f32_propagate`. */
    public static function machAngleF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 1, 'values');
        $cs = Native::vector('float', $stdDevs, 1, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 1, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_mach_angle_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 1),
            null,
        );
    }

    /** Call `rm_comp_fanno_temperature_ratio_u`. */
    public static function fannoTemperatureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_temperature_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_temperature_ratio_f32_u`. */
    public static function fannoTemperatureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_temperature_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_temperature_ratio_propagate`. */
    public static function fannoTemperatureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_temperature_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_temperature_ratio_f32_propagate`. */
    public static function fannoTemperatureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_temperature_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_pressure_ratio_u`. */
    public static function fannoPressureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_pressure_ratio_f32_u`. */
    public static function fannoPressureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_pressure_ratio_propagate`. */
    public static function fannoPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_pressure_ratio_f32_propagate`. */
    public static function fannoPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_density_ratio_u`. */
    public static function fannoDensityRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_density_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_density_ratio_f32_u`. */
    public static function fannoDensityRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_density_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_density_ratio_propagate`. */
    public static function fannoDensityRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_density_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_density_ratio_f32_propagate`. */
    public static function fannoDensityRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_density_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_velocity_ratio_u`. */
    public static function fannoVelocityRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_velocity_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_velocity_ratio_f32_u`. */
    public static function fannoVelocityRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_velocity_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_velocity_ratio_propagate`. */
    public static function fannoVelocityRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_velocity_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_velocity_ratio_f32_propagate`. */
    public static function fannoVelocityRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_velocity_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_total_pressure_ratio_u`. */
    public static function fannoTotalPressureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_total_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_total_pressure_ratio_f32_u`. */
    public static function fannoTotalPressureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_total_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_total_pressure_ratio_propagate`. */
    public static function fannoTotalPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_total_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_total_pressure_ratio_f32_propagate`. */
    public static function fannoTotalPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_total_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_friction_parameter_u`. */
    public static function fannoFrictionParameterU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_friction_parameter_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_friction_parameter_f32_u`. */
    public static function fannoFrictionParameterF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_friction_parameter_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_friction_parameter_propagate`. */
    public static function fannoFrictionParameterPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_friction_parameter_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_friction_parameter_f32_propagate`. */
    public static function fannoFrictionParameterF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_friction_parameter_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_pressure_ratio_u`. */
    public static function rayleighPressureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_pressure_ratio_f32_u`. */
    public static function rayleighPressureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_pressure_ratio_propagate`. */
    public static function rayleighPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_pressure_ratio_f32_propagate`. */
    public static function rayleighPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_temperature_ratio_u`. */
    public static function rayleighTemperatureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_temperature_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_temperature_ratio_f32_u`. */
    public static function rayleighTemperatureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_temperature_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_temperature_ratio_propagate`. */
    public static function rayleighTemperatureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_temperature_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_temperature_ratio_f32_propagate`. */
    public static function rayleighTemperatureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_temperature_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_density_ratio_u`. */
    public static function rayleighDensityRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_density_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_density_ratio_f32_u`. */
    public static function rayleighDensityRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_density_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_density_ratio_propagate`. */
    public static function rayleighDensityRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_density_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_density_ratio_f32_propagate`. */
    public static function rayleighDensityRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_density_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_velocity_ratio_u`. */
    public static function rayleighVelocityRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_velocity_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_velocity_ratio_f32_u`. */
    public static function rayleighVelocityRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_velocity_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_velocity_ratio_propagate`. */
    public static function rayleighVelocityRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_velocity_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_velocity_ratio_f32_propagate`. */
    public static function rayleighVelocityRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_velocity_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_total_temperature_ratio_u`. */
    public static function rayleighTotalTemperatureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_temperature_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_total_temperature_ratio_f32_u`. */
    public static function rayleighTotalTemperatureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_temperature_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_total_temperature_ratio_propagate`. */
    public static function rayleighTotalTemperatureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_temperature_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_total_temperature_ratio_f32_propagate`. */
    public static function rayleighTotalTemperatureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_temperature_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_total_pressure_ratio_u`. */
    public static function rayleighTotalPressureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_total_pressure_ratio_f32_u`. */
    public static function rayleighTotalPressureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_total_pressure_ratio_propagate`. */
    public static function rayleighTotalPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_total_pressure_ratio_f32_propagate`. */
    public static function rayleighTotalPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_total_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_from_pressure_ratio_u`. */
    public static function normalShockMachFromPressureRatioU(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_from_pressure_ratio_f32_u`. */
    public static function normalShockMachFromPressureRatioF32U(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_from_pressure_ratio_propagate`. */
    public static function normalShockMachFromPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_from_pressure_ratio_f32_propagate`. */
    public static function normalShockMachFromPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_from_density_ratio_u`. */
    public static function normalShockMachFromDensityRatioU(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_density_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_from_density_ratio_f32_u`. */
    public static function normalShockMachFromDensityRatioF32U(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_density_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_from_density_ratio_propagate`. */
    public static function normalShockMachFromDensityRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_density_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_from_density_ratio_f32_propagate`. */
    public static function normalShockMachFromDensityRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_density_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_from_temperature_ratio_u`. */
    public static function normalShockMachFromTemperatureRatioU(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_temperature_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_from_temperature_ratio_f32_u`. */
    public static function normalShockMachFromTemperatureRatioF32U(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_temperature_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_from_temperature_ratio_propagate`. */
    public static function normalShockMachFromTemperatureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_temperature_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_from_temperature_ratio_f32_propagate`. */
    public static function normalShockMachFromTemperatureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_temperature_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_from_total_pressure_ratio_u`. */
    public static function normalShockMachFromTotalPressureRatioU(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_total_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_from_total_pressure_ratio_f32_u`. */
    public static function normalShockMachFromTotalPressureRatioF32U(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_total_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate`. */
    public static function normalShockMachFromTotalPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_from_total_pressure_ratio_f32_propagate`. */
    public static function normalShockMachFromTotalPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_total_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_from_downstream_mach_u`. */
    public static function normalShockMachFromDownstreamMachU(Measured $gamma, Measured $mach2): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach2, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_downstream_mach_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_from_downstream_mach_f32_u`. */
    public static function normalShockMachFromDownstreamMachF32U(Measured $gamma, Measured $mach2): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach2, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_downstream_mach_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_normal_shock_mach_from_downstream_mach_propagate`. */
    public static function normalShockMachFromDownstreamMachPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_downstream_mach_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_normal_shock_mach_from_downstream_mach_f32_propagate`. */
    public static function normalShockMachFromDownstreamMachF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_normal_shock_mach_from_downstream_mach_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_mach_from_temperature_ratio_u`. */
    public static function fannoMachFromTemperatureRatioU(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_temperature_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_mach_from_temperature_ratio_f32_u`. */
    public static function fannoMachFromTemperatureRatioF32U(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_temperature_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_mach_from_temperature_ratio_propagate`. */
    public static function fannoMachFromTemperatureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_temperature_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_mach_from_temperature_ratio_f32_propagate`. */
    public static function fannoMachFromTemperatureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_temperature_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_mach_from_pressure_ratio_u`. */
    public static function fannoMachFromPressureRatioU(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_mach_from_pressure_ratio_f32_u`. */
    public static function fannoMachFromPressureRatioF32U(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_mach_from_pressure_ratio_propagate`. */
    public static function fannoMachFromPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_mach_from_pressure_ratio_f32_propagate`. */
    public static function fannoMachFromPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_mach_from_pressure_ratio_u`. */
    public static function rayleighMachFromPressureRatioU(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_mach_from_pressure_ratio_f32_u`. */
    public static function rayleighMachFromPressureRatioF32U(Measured $gamma, Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_mach_from_pressure_ratio_propagate`. */
    public static function rayleighMachFromPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_mach_from_pressure_ratio_f32_propagate`. */
    public static function rayleighMachFromPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_mach_from_friction_parameter_u`. */
    public static function fannoMachFromFrictionParameterU(Measured $gamma, Measured $value, int $regime): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($value, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_friction_parameter_u($m0, $m1, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_mach_from_friction_parameter_f32_u`. */
    public static function fannoMachFromFrictionParameterF32U(Measured $gamma, Measured $value, int $regime): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($value, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_friction_parameter_f32_u($m0, $m1, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_mach_from_friction_parameter_propagate`. */
    public static function fannoMachFromFrictionParameterPropagate(array $values, array $stdDevs, ?array $correlation, int $regime): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_friction_parameter_propagate($cv, $cs, $cc, $regime, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_mach_from_friction_parameter_f32_propagate`. */
    public static function fannoMachFromFrictionParameterF32Propagate(array $values, array $stdDevs, ?array $correlation, int $regime): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_friction_parameter_f32_propagate($cv, $cs, $cc, $regime, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_mach_from_total_pressure_ratio_u`. */
    public static function fannoMachFromTotalPressureRatioU(Measured $gamma, Measured $ratio, int $regime): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_total_pressure_ratio_u($m0, $m1, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_mach_from_total_pressure_ratio_f32_u`. */
    public static function fannoMachFromTotalPressureRatioF32U(Measured $gamma, Measured $ratio, int $regime): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_total_pressure_ratio_f32_u($m0, $m1, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_fanno_mach_from_total_pressure_ratio_propagate`. */
    public static function fannoMachFromTotalPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation, int $regime): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_total_pressure_ratio_propagate($cv, $cs, $cc, $regime, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_fanno_mach_from_total_pressure_ratio_f32_propagate`. */
    public static function fannoMachFromTotalPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation, int $regime): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_fanno_mach_from_total_pressure_ratio_f32_propagate($cv, $cs, $cc, $regime, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_mach_from_total_temperature_ratio_u`. */
    public static function rayleighMachFromTotalTemperatureRatioU(Measured $gamma, Measured $ratio, int $regime): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_temperature_ratio_u($m0, $m1, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_mach_from_total_temperature_ratio_f32_u`. */
    public static function rayleighMachFromTotalTemperatureRatioF32U(Measured $gamma, Measured $ratio, int $regime): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_temperature_ratio_f32_u($m0, $m1, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate`. */
    public static function rayleighMachFromTotalTemperatureRatioPropagate(array $values, array $stdDevs, ?array $correlation, int $regime): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate($cv, $cs, $cc, $regime, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_mach_from_total_temperature_ratio_f32_propagate`. */
    public static function rayleighMachFromTotalTemperatureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation, int $regime): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_temperature_ratio_f32_propagate($cv, $cs, $cc, $regime, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_mach_from_total_pressure_ratio_u`. */
    public static function rayleighMachFromTotalPressureRatioU(Measured $gamma, Measured $ratio, int $regime): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($ratio, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_pressure_ratio_u($m0, $m1, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_mach_from_total_pressure_ratio_f32_u`. */
    public static function rayleighMachFromTotalPressureRatioF32U(Measured $gamma, Measured $ratio, int $regime): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($ratio, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_pressure_ratio_f32_u($m0, $m1, $regime, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate`. */
    public static function rayleighMachFromTotalPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation, int $regime): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate($cv, $cs, $cc, $regime, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_rayleigh_mach_from_total_pressure_ratio_f32_propagate`. */
    public static function rayleighMachFromTotalPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation, int $regime): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_rayleigh_mach_from_total_pressure_ratio_f32_propagate($cv, $cs, $cc, $regime, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_wave_angle_u`. */
    public static function obliqueShockWaveAngleU(Measured $gamma, Measured $mach, Measured $theta, int $branch): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $m2 = Native::measured($theta, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_wave_angle_u($m0, $m1, $m2, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_wave_angle_f32_u`. */
    public static function obliqueShockWaveAngleF32U(Measured $gamma, Measured $mach, Measured $theta, int $branch): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $m2 = Native::measured($theta, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_wave_angle_f32_u($m0, $m1, $m2, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_oblique_shock_wave_angle_propagate`. */
    public static function obliqueShockWaveAnglePropagate(array $values, array $stdDevs, ?array $correlation, int $branch): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 3, 'values');
        $cs = Native::vector('double', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_wave_angle_propagate($cv, $cs, $cc, $branch, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_oblique_shock_wave_angle_f32_propagate`. */
    public static function obliqueShockWaveAngleF32Propagate(array $values, array $stdDevs, ?array $correlation, int $branch): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 3, 'values');
        $cs = Native::vector('float', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_wave_angle_f32_propagate($cv, $cs, $cc, $branch, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_conical_shock_flow_taylor_maccoll_u`. */
    public static function conicalShockFlowTaylorMaccollU(Measured $gamma, Measured $mach, Measured $beta): array
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $m2 = Native::measured($beta, 'rm_measured');
        $out = $ffi->new('rm_measured_out[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_flow_taylor_maccoll_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredList($out, 3);
    }

    /** Call `rm_comp_conical_shock_flow_taylor_maccoll_f32_u`. */
    public static function conicalShockFlowTaylorMaccollF32U(Measured $gamma, Measured $mach, Measured $beta): array
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $m2 = Native::measured($beta, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_flow_taylor_maccoll_f32_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredList($out, 3);
    }

    /** Call `rm_comp_conical_shock_flow_taylor_maccoll_propagate`. */
    public static function conicalShockFlowTaylorMaccollPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 3, 'values');
        $cs = Native::vector('double', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out[3]');
        $grad = $ffi->new('double[9]');
        $cov = $ffi->new('double[9]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_flow_taylor_maccoll_propagate($cv, $cs, $cc, $out, $grad, $cov, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 3),
            Native::floats($grad, 9),
            Native::floats($cov, 9),
        );
    }

    /** Call `rm_comp_conical_shock_flow_taylor_maccoll_f32_propagate`. */
    public static function conicalShockFlowTaylorMaccollF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 3, 'values');
        $cs = Native::vector('float', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[3]');
        $grad = $ffi->new('float[9]');
        $cov = $ffi->new('float[9]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_flow_taylor_maccoll_f32_propagate($cv, $cs, $cc, $out, $grad, $cov, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 3),
            Native::floats($grad, 9),
            Native::floats($cov, 9),
        );
    }

    /** Call `rm_comp_conical_shock_max_cone_angle_taylor_maccoll_u`. */
    public static function conicalShockMaxConeAngleTaylorMaccollU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_max_cone_angle_taylor_maccoll_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32_u`. */
    public static function conicalShockMaxConeAngleTaylorMaccollF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_conical_shock_max_cone_angle_taylor_maccoll_propagate`. */
    public static function conicalShockMaxConeAngleTaylorMaccollPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_max_cone_angle_taylor_maccoll_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32_propagate`. */
    public static function conicalShockMaxConeAngleTaylorMaccollF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_conical_shock_wave_angle_taylor_maccoll_u`. */
    public static function conicalShockWaveAngleTaylorMaccollU(Measured $gamma, Measured $mach, Measured $theta, int $branch): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $m2 = Native::measured($theta, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_wave_angle_taylor_maccoll_u($m0, $m1, $m2, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_conical_shock_wave_angle_taylor_maccoll_f32_u`. */
    public static function conicalShockWaveAngleTaylorMaccollF32U(Measured $gamma, Measured $mach, Measured $theta, int $branch): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $m2 = Native::measured($theta, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_wave_angle_taylor_maccoll_f32_u($m0, $m1, $m2, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_conical_shock_wave_angle_taylor_maccoll_propagate`. */
    public static function conicalShockWaveAngleTaylorMaccollPropagate(array $values, array $stdDevs, ?array $correlation, int $branch): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 3, 'values');
        $cs = Native::vector('double', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_wave_angle_taylor_maccoll_propagate($cv, $cs, $cc, $branch, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_conical_shock_wave_angle_taylor_maccoll_f32_propagate`. */
    public static function conicalShockWaveAngleTaylorMaccollF32Propagate(array $values, array $stdDevs, ?array $correlation, int $branch): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 3, 'values');
        $cs = Native::vector('float', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_wave_angle_taylor_maccoll_f32_propagate($cv, $cs, $cc, $branch, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_shock_polar_velocity_u`. */
    public static function shockPolarVelocityU(Measured $gamma, Measured $mach, Measured $beta): array
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $m2 = Native::measured($beta, 'rm_measured');
        $out = $ffi->new('rm_measured_out[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_velocity_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredList($out, 2);
    }

    /** Call `rm_comp_shock_polar_velocity_f32_u`. */
    public static function shockPolarVelocityF32U(Measured $gamma, Measured $mach, Measured $beta): array
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $m2 = Native::measured($beta, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_velocity_f32_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredList($out, 2);
    }

    /** Call `rm_comp_shock_polar_velocity_propagate`. */
    public static function shockPolarVelocityPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 3, 'values');
        $cs = Native::vector('double', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out[2]');
        $grad = $ffi->new('double[6]');
        $cov = $ffi->new('double[4]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_velocity_propagate($cv, $cs, $cc, $out, $grad, $cov, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 2),
            Native::floats($grad, 6),
            Native::floats($cov, 4),
        );
    }

    /** Call `rm_comp_shock_polar_velocity_f32_propagate`. */
    public static function shockPolarVelocityF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 3, 'values');
        $cs = Native::vector('float', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[2]');
        $grad = $ffi->new('float[6]');
        $cov = $ffi->new('float[4]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_velocity_f32_propagate($cv, $cs, $cc, $out, $grad, $cov, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 2),
            Native::floats($grad, 6),
            Native::floats($cov, 4),
        );
    }

    /** Call `rm_comp_shock_polar_pressure_u`. */
    public static function shockPolarPressureU(Measured $gamma, Measured $mach, Measured $beta): array
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $m2 = Native::measured($beta, 'rm_measured');
        $out = $ffi->new('rm_measured_out[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_pressure_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredList($out, 2);
    }

    /** Call `rm_comp_shock_polar_pressure_f32_u`. */
    public static function shockPolarPressureF32U(Measured $gamma, Measured $mach, Measured $beta): array
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $m2 = Native::measured($beta, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_pressure_f32_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredList($out, 2);
    }

    /** Call `rm_comp_shock_polar_pressure_propagate`. */
    public static function shockPolarPressurePropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 3, 'values');
        $cs = Native::vector('double', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out[2]');
        $grad = $ffi->new('double[6]');
        $cov = $ffi->new('double[4]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_pressure_propagate($cv, $cs, $cc, $out, $grad, $cov, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 2),
            Native::floats($grad, 6),
            Native::floats($cov, 4),
        );
    }

    /** Call `rm_comp_shock_polar_pressure_f32_propagate`. */
    public static function shockPolarPressureF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 3, 'values');
        $cs = Native::vector('float', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[2]');
        $grad = $ffi->new('float[6]');
        $cov = $ffi->new('float[4]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_pressure_f32_propagate($cv, $cs, $cc, $out, $grad, $cov, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 2),
            Native::floats($grad, 6),
            Native::floats($cov, 4),
        );
    }

    /** Call `rm_comp_oblique_shock_regular_reflection_u`. */
    public static function obliqueShockRegularReflectionU(Measured $gamma, Measured $mach, Measured $beta, int $branch): array
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $m2 = Native::measured($beta, 'rm_measured');
        $out = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_regular_reflection_u($m0, $m1, $m2, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredList($out, 6);
    }

    /** Call `rm_comp_oblique_shock_regular_reflection_f32_u`. */
    public static function obliqueShockRegularReflectionF32U(Measured $gamma, Measured $mach, Measured $beta, int $branch): array
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $m2 = Native::measured($beta, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_regular_reflection_f32_u($m0, $m1, $m2, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredList($out, 6);
    }

    /** Call `rm_comp_oblique_shock_regular_reflection_propagate`. */
    public static function obliqueShockRegularReflectionPropagate(array $values, array $stdDevs, ?array $correlation, int $branch): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 3, 'values');
        $cs = Native::vector('double', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out[6]');
        $grad = $ffi->new('double[18]');
        $cov = $ffi->new('double[36]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_regular_reflection_propagate($cv, $cs, $cc, $branch, $out, $grad, $cov, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 6),
            Native::floats($grad, 18),
            Native::floats($cov, 36),
        );
    }

    /** Call `rm_comp_oblique_shock_regular_reflection_f32_propagate`. */
    public static function obliqueShockRegularReflectionF32Propagate(array $values, array $stdDevs, ?array $correlation, int $branch): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 3, 'values');
        $cs = Native::vector('float', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[6]');
        $grad = $ffi->new('float[18]');
        $cov = $ffi->new('float[36]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_regular_reflection_f32_propagate($cv, $cs, $cc, $branch, $out, $grad, $cov, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 6),
            Native::floats($grad, 18),
            Native::floats($cov, 36),
        );
    }

    /** Call `rm_comp_end_wall_reflected_shock_pressure_ratio_u`. */
    public static function endWallReflectedShockPressureRatioU(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($mach, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_end_wall_reflected_shock_pressure_ratio_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_end_wall_reflected_shock_pressure_ratio_f32_u`. */
    public static function endWallReflectedShockPressureRatioF32U(Measured $gamma, Measured $mach): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($mach, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_end_wall_reflected_shock_pressure_ratio_f32_u($m0, $m1, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_end_wall_reflected_shock_pressure_ratio_propagate`. */
    public static function endWallReflectedShockPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 2, 'values');
        $cs = Native::vector('double', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_end_wall_reflected_shock_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_end_wall_reflected_shock_pressure_ratio_f32_propagate`. */
    public static function endWallReflectedShockPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 2, 'values');
        $cs = Native::vector('float', $stdDevs, 2, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 4, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_end_wall_reflected_shock_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 2),
            null,
        );
    }

    /** Call `rm_comp_vibrational_gamma_u`. */
    public static function vibrationalGammaU(Measured $gamma, Measured $thetaV, Measured $temperature): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($thetaV, 'rm_measured');
        $m2 = Native::measured($temperature, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_gamma_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_vibrational_gamma_f32_u`. */
    public static function vibrationalGammaF32U(Measured $gamma, Measured $thetaV, Measured $temperature): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($thetaV, 'rm_measured_f32');
        $m2 = Native::measured($temperature, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_gamma_f32_u($m0, $m1, $m2, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_vibrational_gamma_propagate`. */
    public static function vibrationalGammaPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 3, 'values');
        $cs = Native::vector('double', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_gamma_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_vibrational_gamma_f32_propagate`. */
    public static function vibrationalGammaF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 3, 'values');
        $cs = Native::vector('float', $stdDevs, 3, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 9, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_gamma_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 3),
            null,
        );
    }

    /** Call `rm_comp_vibrational_isentropic_mach_u`. */
    public static function vibrationalIsentropicMachU(Measured $gamma, Measured $thetaV, Measured $totalTemperature, Measured $temperature): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($thetaV, 'rm_measured');
        $m2 = Native::measured($totalTemperature, 'rm_measured');
        $m3 = Native::measured($temperature, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_mach_u($m0, $m1, $m2, $m3, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_vibrational_isentropic_mach_f32_u`. */
    public static function vibrationalIsentropicMachF32U(Measured $gamma, Measured $thetaV, Measured $totalTemperature, Measured $temperature): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($thetaV, 'rm_measured_f32');
        $m2 = Native::measured($totalTemperature, 'rm_measured_f32');
        $m3 = Native::measured($temperature, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_mach_f32_u($m0, $m1, $m2, $m3, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_vibrational_isentropic_mach_propagate`. */
    public static function vibrationalIsentropicMachPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 4, 'values');
        $cs = Native::vector('double', $stdDevs, 4, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 16, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_mach_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 4),
            null,
        );
    }

    /** Call `rm_comp_vibrational_isentropic_mach_f32_propagate`. */
    public static function vibrationalIsentropicMachF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 4, 'values');
        $cs = Native::vector('float', $stdDevs, 4, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 16, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[4]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_mach_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 4),
            null,
        );
    }

    /** Call `rm_comp_vibrational_isentropic_pressure_ratio_u`. */
    public static function vibrationalIsentropicPressureRatioU(Measured $gamma, Measured $thetaV, Measured $totalTemperature, Measured $temperature): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($thetaV, 'rm_measured');
        $m2 = Native::measured($totalTemperature, 'rm_measured');
        $m3 = Native::measured($temperature, 'rm_measured');
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_pressure_ratio_u($m0, $m1, $m2, $m3, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_vibrational_isentropic_pressure_ratio_f32_u`. */
    public static function vibrationalIsentropicPressureRatioF32U(Measured $gamma, Measured $thetaV, Measured $totalTemperature, Measured $temperature): MeasuredResult
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($thetaV, 'rm_measured_f32');
        $m2 = Native::measured($totalTemperature, 'rm_measured_f32');
        $m3 = Native::measured($temperature, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_pressure_ratio_f32_u($m0, $m1, $m2, $m3, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredResult($out[0]);
    }

    /** Call `rm_comp_vibrational_isentropic_pressure_ratio_propagate`. */
    public static function vibrationalIsentropicPressureRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 4, 'values');
        $cs = Native::vector('double', $stdDevs, 4, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 16, 'correlation');
        $out = $ffi->new('rm_measured_out[1]');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_pressure_ratio_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 4),
            null,
        );
    }

    /** Call `rm_comp_vibrational_isentropic_pressure_ratio_f32_propagate`. */
    public static function vibrationalIsentropicPressureRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 4, 'values');
        $cs = Native::vector('float', $stdDevs, 4, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 16, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $grad = $ffi->new('float[4]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_pressure_ratio_f32_propagate($cv, $cs, $cc, $out, $grad, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 1),
            Native::floats($grad, 4),
            null,
        );
    }

    /** Call `rm_comp_vibrational_normal_shock_u`. */
    public static function vibrationalNormalShockU(Measured $gamma, Measured $thetaV, Measured $mach, Measured $temperature): array
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured');
        $m1 = Native::measured($thetaV, 'rm_measured');
        $m2 = Native::measured($mach, 'rm_measured');
        $m3 = Native::measured($temperature, 'rm_measured');
        $out = $ffi->new('rm_measured_out[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_normal_shock_u($m0, $m1, $m2, $m3, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredList($out, 3);
    }

    /** Call `rm_comp_vibrational_normal_shock_f32_u`. */
    public static function vibrationalNormalShockF32U(Measured $gamma, Measured $thetaV, Measured $mach, Measured $temperature): array
    {
        $ffi = Native::ffi();
        $m0 = Native::measured($gamma, 'rm_measured_f32');
        $m1 = Native::measured($thetaV, 'rm_measured_f32');
        $m2 = Native::measured($mach, 'rm_measured_f32');
        $m3 = Native::measured($temperature, 'rm_measured_f32');
        $out = $ffi->new('rm_measured_out_f32[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_normal_shock_f32_u($m0, $m1, $m2, $m3, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::measuredList($out, 3);
    }

    /** Call `rm_comp_vibrational_normal_shock_propagate`. */
    public static function vibrationalNormalShockPropagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('double', $values, 4, 'values');
        $cs = Native::vector('double', $stdDevs, 4, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('double', $correlation, 16, 'correlation');
        $out = $ffi->new('rm_measured_out[3]');
        $grad = $ffi->new('double[12]');
        $cov = $ffi->new('double[9]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_normal_shock_propagate($cv, $cs, $cc, $out, $grad, $cov, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 3),
            Native::floats($grad, 12),
            Native::floats($cov, 9),
        );
    }

    /** Call `rm_comp_vibrational_normal_shock_f32_propagate`. */
    public static function vibrationalNormalShockF32Propagate(array $values, array $stdDevs, ?array $correlation = null): PropagateResult
    {
        $ffi = Native::ffi();
        $cv = Native::vector('float', $values, 4, 'values');
        $cs = Native::vector('float', $stdDevs, 4, 'std_devs');
        $cc = $correlation === null ? null : Native::vector('float', $correlation, 16, 'correlation');
        $out = $ffi->new('rm_measured_out_f32[3]');
        $grad = $ffi->new('float[12]');
        $cov = $ffi->new('float[9]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_normal_shock_f32_propagate($cv, $cs, $cc, $out, $grad, $cov, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return new PropagateResult(
            Native::measuredList($out, 3),
            Native::floats($grad, 12),
            Native::floats($cov, 9),
        );
    }

    /** Call `rm_comp_conical_shock_flow_taylor_maccoll`. */
    public static function conicalShockFlowTaylorMaccoll(float $gamma, float $mach, float $beta): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_flow_taylor_maccoll($gamma, $mach, $beta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 3);
    }

    /** Call `rm_comp_conical_shock_flow_taylor_maccoll_f32`. */
    public static function conicalShockFlowTaylorMaccollF32(float $gamma, float $mach, float $beta): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_flow_taylor_maccoll_f32($gamma, $mach, $beta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 3);
    }

    /** Call `rm_comp_conical_shock_max_cone_angle_taylor_maccoll`. */
    public static function conicalShockMaxConeAngleTaylorMaccoll(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_max_cone_angle_taylor_maccoll($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32`. */
    public static function conicalShockMaxConeAngleTaylorMaccollF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_conical_shock_wave_angle_taylor_maccoll`. */
    public static function conicalShockWaveAngleTaylorMaccoll(float $gamma, float $mach, float $theta, int $branch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_wave_angle_taylor_maccoll($gamma, $mach, $theta, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_conical_shock_wave_angle_taylor_maccoll_f32`. */
    public static function conicalShockWaveAngleTaylorMaccollF32(float $gamma, float $mach, float $theta, int $branch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_conical_shock_wave_angle_taylor_maccoll_f32($gamma, $mach, $theta, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_shock_polar_velocity`. */
    public static function shockPolarVelocity(float $gamma, float $mach, float $beta): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_velocity($gamma, $mach, $beta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 2);
    }

    /** Call `rm_comp_shock_polar_velocity_f32`. */
    public static function shockPolarVelocityF32(float $gamma, float $mach, float $beta): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_velocity_f32($gamma, $mach, $beta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 2);
    }

    /** Call `rm_comp_shock_polar_pressure`. */
    public static function shockPolarPressure(float $gamma, float $mach, float $beta): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_pressure($gamma, $mach, $beta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 2);
    }

    /** Call `rm_comp_shock_polar_pressure_f32`. */
    public static function shockPolarPressureF32(float $gamma, float $mach, float $beta): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[2]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_shock_polar_pressure_f32($gamma, $mach, $beta, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 2);
    }

    /** Call `rm_comp_oblique_shock_regular_reflection`. */
    public static function obliqueShockRegularReflection(float $gamma, float $mach, float $beta, int $branch): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[6]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_regular_reflection($gamma, $mach, $beta, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 6);
    }

    /** Call `rm_comp_oblique_shock_regular_reflection_f32`. */
    public static function obliqueShockRegularReflectionF32(float $gamma, float $mach, float $beta, int $branch): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[6]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_oblique_shock_regular_reflection_f32($gamma, $mach, $beta, $branch, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 6);
    }

    /** Call `rm_comp_end_wall_reflected_shock_pressure_ratio`. */
    public static function endWallReflectedShockPressureRatio(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_end_wall_reflected_shock_pressure_ratio($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_end_wall_reflected_shock_pressure_ratio_f32`. */
    public static function endWallReflectedShockPressureRatioF32(float $gamma, float $mach): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_end_wall_reflected_shock_pressure_ratio_f32($gamma, $mach, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_vibrational_gamma`. */
    public static function vibrationalGamma(float $gamma, float $thetaV, float $temperature): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_gamma($gamma, $thetaV, $temperature, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_vibrational_gamma_f32`. */
    public static function vibrationalGammaF32(float $gamma, float $thetaV, float $temperature): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_gamma_f32($gamma, $thetaV, $temperature, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_vibrational_isentropic_mach`. */
    public static function vibrationalIsentropicMach(float $gamma, float $thetaV, float $totalTemperature, float $temperature): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_mach($gamma, $thetaV, $totalTemperature, $temperature, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_vibrational_isentropic_mach_f32`. */
    public static function vibrationalIsentropicMachF32(float $gamma, float $thetaV, float $totalTemperature, float $temperature): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_mach_f32($gamma, $thetaV, $totalTemperature, $temperature, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_vibrational_isentropic_pressure_ratio`. */
    public static function vibrationalIsentropicPressureRatio(float $gamma, float $thetaV, float $totalTemperature, float $temperature): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_pressure_ratio($gamma, $thetaV, $totalTemperature, $temperature, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_vibrational_isentropic_pressure_ratio_f32`. */
    public static function vibrationalIsentropicPressureRatioF32(float $gamma, float $thetaV, float $totalTemperature, float $temperature): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_isentropic_pressure_ratio_f32($gamma, $thetaV, $totalTemperature, $temperature, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return $out[0];
    }

    /** Call `rm_comp_vibrational_normal_shock`. */
    public static function vibrationalNormalShock(float $gamma, float $thetaV, float $mach, float $temperature): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_normal_shock($gamma, $thetaV, $mach, $temperature, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 3);
    }

    /** Call `rm_comp_vibrational_normal_shock_f32`. */
    public static function vibrationalNormalShockF32(float $gamma, float $thetaV, float $mach, float $temperature): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_comp_error_detail[1]');
        $code = $ffi->rm_comp_vibrational_normal_shock_f32($gamma, $thetaV, $mach, $temperature, $out, $detail);
        if ($code !== 0) {
            throw Native::error($code, $detail[0]);
        }
        return Native::floats($out, 3);
    }
}
