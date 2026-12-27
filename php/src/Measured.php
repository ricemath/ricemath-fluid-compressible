<?php
declare(strict_types=1);

namespace RiceMath\FluidCompressible;

/** A number with a standard deviation. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }
}
