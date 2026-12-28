<?php
declare(strict_types=1);

namespace RiceMath\FluidCompressible;

/** The one exception of the package. It has the fields of the C error detail. */
final class FluidCompressibleException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $status,
        public readonly int $position,
        public readonly string $field,
        public readonly string $reason,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($kind->name . ': ' . $field . ': ' . $reason);
    }

    /** Make the exception for a wrong argument that the C library never saw. */
    public static function argument(string $field, string $reason): self
    {
        return new self(ErrorKind::INVALID_INPUT, 0, -1, $field, $reason);
    }

    /** Make the exception for a library that cannot be loaded. */
    public static function load(string $reason): self
    {
        return new self(ErrorKind::UNKNOWN_ERROR, 0, -1, 'library', $reason);
    }
}
