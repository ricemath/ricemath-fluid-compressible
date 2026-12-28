<?php
declare(strict_types=1);

namespace RiceMath\FluidCompressible;

/** The input of a pipeline formula, in SI units, in the order of the C struct. */
final readonly class PipelineInput
{
    public function __construct(
        public float $sg,
        public float $tAvg,
        public float $length,
        public float $diameter,
        public float $p1,
        public float $p2,
        public float $zAvg,
        public float $efficiency,
        public float $viscosity,
        public float $tStd,
        public float $pStd,
    ) {
    }
}
