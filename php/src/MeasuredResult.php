<?php
declare(strict_types=1);

namespace RiceMath\FluidCompressible;

/** A result with a standard deviation and a note. Note 0 means: nothing to report. */
final readonly class MeasuredResult
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
    ) {
    }
}
