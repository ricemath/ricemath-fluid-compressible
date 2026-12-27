<?php
declare(strict_types=1);

namespace RiceMath\FluidCompressible;

use FFI;
use FFI\CData;

/** Load the C library and convert values between PHP and C. */
final class Native
{
    public const ENV = 'RICEMATH_FLUID_COMPRESSIBLE_LIB';

    private static ?FFI $ffi = null;

    /** Return the file name of the library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_fluid_compressible_capi.dylib',
            'Windows' => 'ricemath_fluid_compressible_capi.dll',
            default => 'libricemath_fluid_compressible_capi.so',
        };
    }

    /**
     * Return the places that the loader tries, in order.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv(self::ENV);
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** Return the FFI object of the library; load it at the first call. */
    public static function ffi(): FFI
    {
        if (self::$ffi === null) {
            self::$ffi = self::load();
        }
        return self::$ffi;
    }

    private static function load(): FFI
    {
        if (!extension_loaded('ffi')) {
            throw FluidCompressibleException::load('the PHP extension ffi is not loaded');
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw FluidCompressibleException::load('cannot read declarations.h');
        }
        $tried = [];
        foreach (self::candidates() as $place) {
            $path = str_contains($place, '/') || str_contains($place, '\\');
            if ($path && !is_file($place)) {
                $tried[] = $place . ' (no such file)';
                continue;
            }
            try {
                return FFI::cdef($declarations, $place);
            } catch (FFI\Exception $error) {
                $tried[] = $place . ' (' . $error->getMessage() . ')';
            }
        }
        throw FluidCompressibleException::load(
            'cannot load the C library; tried: ' . implode('; ', $tried)
            . '. Set ' . self::ENV . ' to the full path of the library.',
        );
    }

    /** Make the exception of a failed C call from the error detail. */
    public static function error(int $status, CData $detail): FluidCompressibleException
    {
        $kind = ErrorKind::fromNumber($status & 0xFF);
        return new FluidCompressibleException(
            $kind,
            $status,
            ($status >> 8) - 1,
            FFI::string($detail->field),
            FFI::string($detail->reason),
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
        );
    }

    /**
     * Copy a list of numbers to a C array of an exact length.
     *
     * @param array<array-key, float|int> $values
     */
    public static function vector(string $ctype, array $values, int $length, string $name): CData
    {
        if (count($values) !== $length) {
            throw FluidCompressibleException::argument(
                $name,
                'expected ' . $length . ' numbers, found ' . count($values),
            );
        }
        $buffer = self::ffi()->new($ctype . '[' . $length . ']');
        $i = 0;
        foreach ($values as $value) {
            $buffer[$i++] = (float) $value;
        }
        return $buffer;
    }

    /** Make a C measured struct (by value) from a Measured object. */
    public static function measured(Measured $m, string $ctype): CData
    {
        $c = self::ffi()->new($ctype);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    /** Make a C pipeline input struct from a PipelineInput object. */
    public static function pipelineInput(PipelineInput $in, string $ctype): CData
    {
        $ffi = self::ffi();
        $c = $ffi->new($ctype . '[1]');
        $c[0]->sg = $in->sg;
        $c[0]->t_avg = $in->tAvg;
        $c[0]->length = $in->length;
        $c[0]->diameter = $in->diameter;
        $c[0]->p1 = $in->p1;
        $c[0]->p2 = $in->p2;
        $c[0]->z_avg = $in->zAvg;
        $c[0]->efficiency = $in->efficiency;
        $c[0]->viscosity = $in->viscosity;
        $c[0]->t_std = $in->tStd;
        $c[0]->p_std = $in->pStd;
        return $c;
    }

    /** Read one measured result of the C library. */
    public static function measuredResult(CData $m): MeasuredResult
    {
        $note = (int) $m->note;
        $text = FFI::string(self::ffi()->rm_fluid_compressible_note_text($note));
        return new MeasuredResult((float) $m->value, (float) $m->std_dev, $note, $text);
    }

    /**
     * Read a number of measured results.
     *
     * @return list<MeasuredResult>
     */
    public static function measuredList(CData $out, int $count): array
    {
        $list = [];
        for ($i = 0; $i < $count; $i++) {
            $list[] = self::measuredResult($out[$i]);
        }
        return $list;
    }

    /**
     * Read a number of values as a PHP list.
     *
     * @return list<float|int>
     */
    public static function floats(CData $out, int $count): array
    {
        $list = [];
        for ($i = 0; $i < $count; $i++) {
            $list[] = $out[$i];
        }
        return $list;
    }
}
