<?php
declare(strict_types=1);

namespace RiceMath\FluidCompressible;

/** The kind of an error: the low 8 bits of a status code of the C library. */
enum ErrorKind: int
{
    case OK = 0;
    case INVALID_INPUT = 1;
    case NO_VALUE = 2;
    case NO_CONVERGENCE = 3;
    case NULL_POINTER = 4;
    case PANIC = 5;
    case UNKNOWN_ERROR = 6;
    case BAD_STD_DEV = 7;
    case BAD_CORRELATION = 8;
    case UNAVAILABLE = 9;

    /** Return the kind of a number; an unknown number is UNKNOWN_ERROR. */
    public static function fromNumber(int $number): self
    {
        return self::tryFrom($number) ?? self::UNKNOWN_ERROR;
    }
}
