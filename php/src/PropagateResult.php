<?php
declare(strict_types=1);

namespace RiceMath\FluidCompressible;

/** The result of a call with a correlation matrix. */
final readonly class PropagateResult
{
    /**
     * @param list<MeasuredResult> $outputs one entry for each result value
     * @param list<float> $gradient row-major: output by input
     * @param list<float>|null $covariance row-major: output by output, or null
     */
    public function __construct(
        public array $outputs,
        public array $gradient,
        public ?array $covariance,
    ) {
    }
}
